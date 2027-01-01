//! Shared editor commands and observations. The host adapter only publishes
//! parameter changes; the local adapter owns the visual clock and engines.
use crate::walk::WalkPatch;
use harmonic_grid_engine::*;
use music_comp_mt::harmony::HarmonicCatalogue;

#[derive(Clone, Copy)]
// Commands stay fixed-size and carry the exact edit's before/after values.
#[allow(clippy::large_enum_variant)]
pub enum Command {
    Set(Controls, Controls),
    SourceFields(usize, [usize; 4], [usize; 4]),
    Start,
    Stop,
    Step,
    Restart,
    Panic,
    Recover,
    ResetSources,
}

pub trait PerformanceModel {
    fn controls(&self) -> Controls;
    fn inspect(&self) -> Option<Inspection>;
    fn command(&mut self, command: Command, now: f64);
    fn hosted(&self) -> bool;
    fn advance(&mut self, now: f64);
    fn tempo(&self) -> Option<f64>;
    /// Sequence and lost copies from the observational bridge, if hosted.
    fn observation(&self) -> Option<(Option<u64>, u64)> {
        None
    }
    /// Requested span, phase, hits and bit before host wrapping/clamping.
    fn source_request(&self, slot: usize) -> [usize; 4] {
        match self.controls().sources[slot].kind {
            PulseKind::Division { period, phase } => [period, phase, 0, 0],
            PulseKind::Euclidean {
                steps,
                rotation,
                pulses,
            } => [steps, rotation, pulses, 0],
            PulseKind::Turing { stage } => [16, 0, 0, stage],
        }
    }
    fn set_tempo(&mut self, _tempo: f64, _now: f64) {}
}

impl PerformanceModel for WalkPatch {
    fn controls(&self) -> Controls {
        let voice = self.voices.snapshot();
        let mut c = Controls {
            arm: self.running,
            harmony: HarmonyConfig {
                seed: self.seed,
                start: self.start,
                relation: self.relation,
                length: self.length,
                q: self.q,
                locked: self.locked,
                lfo: self.lfo,
            },
            mode: voice.mode,
            window: (voice.register.low() - 12) / 12,
            render: self.renderer.config(),
            ..Controls::default()
        };
        if let Duration::Millis(ms) = c.render.duration {
            c.duration_ms = ms;
        }
        for (i, d) in Destination::ALL.into_iter().enumerate() {
            c.routes[i] = self
                .engine
                .route(d)
                .ok()
                .flatten()
                .map_or(0, |s| s.index() as u8 + 1);
            c.sources[i] = self.engine.source(SourceId::new(i).unwrap());
        }
        c
    }
    fn inspect(&self) -> Option<Inspection> {
        let c = self.controls();
        let harmony = self.engine.snapshot();
        let mut choices = [0; 7];
        let current = self.engine.choices();
        choices[..current.len()].copy_from_slice(current);
        let classes = std::array::from_fn(|i| {
            let pcs = self.engine.space().members()[i]
                .chord
                .pitch_classes_in_chord_order();
            let mut a = [0; 4];
            for (j, p) in pcs.into_iter().enumerate() {
                a[j] = p;
            }
            a
        });
        let n = harmony.decisions.min(HISTORY as u64) as usize;
        let total = self.events.total().min(64) as usize;
        Some(Inspection {
            state: State {
                remaining: 0,
                preparing: false,
                blocked: self.render_error.is_some(),
                running: self.running,
                sample: self.preview_time().unwrap_or(0),
                subdivision: harmony.next_subdivision,
                active_seed: self.active_seed,
                pending_seed: self.seed,
                source_revisions: [0; 6],
                applied_revisions: [0; 6],
                retired_backlog: 0,
                refill_pending: false,
                host: None,
                sample_rate: c.render.sample_rate,
                tempo: self.bpm,
                fault: None,
            },
            controls: c,
            choices,
            choice_count: current.len(),
            harmony: Some(harmony),
            history: std::array::from_fn(|i| {
                n.checked_sub(i + 1)
                    .and_then(|j| self.engine.event(j).cloned())
            }),
            sources: c.sources,
            routes: c.routes,
            source_outputs: std::array::from_fn(|i| {
                self.engine
                    .source_output(SourceId::new(i).unwrap())
                    .cloned()
            }),
            classes,
            voices: self.voices.snapshot(),
            render: self.renderer.snapshot(),
            events: std::array::from_fn(|i| {
                total.checked_sub(i + 1).and_then(|j| self.events.get(j))
            }),
            event_total: self.events.total(),
            event_dropped: self.events.dropped(),
        })
    }
    fn command(&mut self, command: Command, now: f64) {
        match command {
            Command::Start => self.start(now),
            Command::Stop => self.stop(),
            Command::Panic => self.panic(),
            Command::Step => self.step(now),
            Command::Restart => self.restart(),
            Command::Recover => self.recover_renderer(),
            Command::ResetSources => {
                for (i, s) in default_sources().into_iter().enumerate() {
                    let _ = self.engine.configure_source(SourceId::new(i).unwrap(), s);
                }
            }
            Command::SourceFields(slot, _, fields) => {
                let id = SourceId::new(slot).unwrap();
                let source = self.engine.source(id);
                let span = fields[0].clamp(1, 64);
                let phase = fields[1] % span;
                let kind = match source.kind {
                    PulseKind::Division { .. } => PulseKind::Division {
                        period: span,
                        phase,
                    },
                    PulseKind::Euclidean { .. } => PulseKind::Euclidean {
                        steps: span,
                        rotation: phase,
                        pulses: fields[2].min(span),
                    },
                    PulseKind::Turing { .. } => PulseKind::Turing {
                        stage: fields[3].min(6),
                    },
                };
                let _ = self
                    .engine
                    .set_source_live(id, kind, source.length, source.q);
            }
            Command::Set(_, c) if c.valid() => {
                self.seed = c.harmony.seed;
                self.length = c.harmony.length;
                self.q = c.harmony.q;
                self.locked = c.harmony.locked;
                self.lfo = c.harmony.lfo;
                self.select(c.harmony.start, c.harmony.relation);
                let register = Register::new(12 + 12 * c.window).unwrap();
                self.configure_voices(c.mode, register);
                if c.render != self.renderer.config() {
                    self.configure_renderer(c.render);
                }
                for i in 0..6 {
                    let id = SourceId::new(i).unwrap();
                    let old = self.engine.source(id);
                    let s = c.sources[i];
                    if s.seed != old.seed {
                        if let Ok(prepared) = PreparedSource::prepare(s) {
                            drop(self.engine.exchange_source(id, prepared));
                        }
                    } else {
                        let _ = self.engine.set_source_live(id, s.kind, s.length, s.q);
                    }
                    let route = c.routes[i]
                        .checked_sub(1)
                        .and_then(|n| SourceId::new(n as usize).ok());
                    let _ = self.engine.connect(Destination::ALL[i], route);
                }
            }
            Command::Set(_, _) => {}
        }
    }
    fn hosted(&self) -> bool {
        false
    }
    fn advance(&mut self, now: f64) {
        self.update(now);
    }
    fn tempo(&self) -> Option<f64> {
        Some(self.bpm)
    }
    fn set_tempo(&mut self, tempo: f64, now: f64) {
        self.bpm = tempo;
        self.reanchor(now);
    }
}
