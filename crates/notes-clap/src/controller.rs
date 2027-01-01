//! Prepared, bounded native Notes performance controller.
use harmonic_grid_engine::{
    BlockTime, ClockTick, Destination, Engine, HarmonyConfig, NoteEvent, NoteRenderer, Register,
    RenderConfig, RenderStatus, SourceId, Voicing, VoicingMode, VoicingTable, schedule_block,
};

const RESERVE: usize = 64;

/// Transport information at the start of a processing chunk.
#[derive(Debug, Clone, Copy)]
pub struct HostTime {
    pub playing: bool,
    pub beat: Option<f64>,
    pub seconds: Option<f64>,
    pub bpm: Option<f64>,
    pub frames: usize,
}

/// The eight early host controls. Routes use zero for the default and 1–6 for sources.
#[derive(Debug, Clone, Copy)]
pub struct Controls {
    pub arm: bool,
    pub bypass: bool,
    pub routes: [u8; 6],
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            arm: false,
            bypass: false,
            routes: [1, 2, 3, 0, 0, 0],
        }
    }
}

/// Fixed-size observation of preparation and output state.
#[derive(Debug, Clone, Copy)]
pub struct State {
    pub remaining: usize,
    pub exhausted: bool,
    pub blocked: bool,
    pub running: bool,
    pub sample: u64,
    pub subdivision: u64,
}

/// Owns all heap engines until non-realtime destruction. Processing only moves boxes.
pub struct Controller {
    cold: [Option<Box<Engine>>; RESERVE],
    retired: [Option<Box<Engine>>; RESERVE],
    active: Option<Box<Engine>>,
    remaining: usize,
    retired_count: usize,
    voices: Voicing,
    renderer: NoteRenderer,
    rate: f64,
    running: bool,
    blocked: bool,
    exhausted: bool,
    reset: bool,
    cursor: u64,
    next_sub: u64,
    phase_origin: f64,
    host_origin: f64,
    seconds_origin: Option<f64>,
    segment_samples: u64,
    bpm: f64,
}
impl Controller {
    /// Prepare all seeded streams outside the audio callback.
    pub fn prepare(rate: f64) -> Option<Self> {
        RenderConfig {
            sample_rate: rate,
            ..RenderConfig::default()
        }
        .validate()
        .ok()?;
        let first = Engine::prepare(HarmonyConfig::default()).ok()?;
        let table =
            VoicingTable::prepare(first.space(), VoicingMode::Close, Register::default()).ok()?;
        let voices = Voicing::new(table, 1).ok()?;
        let mut cold = std::array::from_fn(|_| None);
        cold[0] = Some(Box::new(first));
        for slot in &mut cold[1..] {
            *slot = Some(Box::new(Engine::prepare(HarmonyConfig::default()).ok()?));
        }
        Some(Self {
            cold,
            retired: std::array::from_fn(|_| None),
            active: None,
            remaining: RESERVE,
            retired_count: 0,
            voices,
            renderer: NoteRenderer::new(RenderConfig {
                sample_rate: rate,
                ..RenderConfig::default()
            })
            .ok()?,
            rate,
            running: false,
            blocked: false,
            exhausted: false,
            reset: false,
            cursor: 0,
            next_sub: 0,
            phase_origin: 0.,
            host_origin: 0.,
            seconds_origin: None,
            segment_samples: 0,
            bpm: 60.,
        })
    }
    pub fn state(&self) -> State {
        State {
            remaining: self.remaining,
            exhausted: self.exhausted,
            blocked: self.blocked,
            running: self.running,
            sample: self.cursor,
            subdivision: self.next_sub,
        }
    }
    /// The host can call reset on its audio thread. Defer cleanup to a process context.
    pub fn reset(&mut self) {
        self.reset = true;
    }
    /// Transfer accepted output ownership during non-realtime activation.
    pub fn inherit_output(&mut self, previous: &mut Self) {
        std::mem::swap(&mut self.renderer, &mut previous.renderer);
        self.reset = true;
        self.cursor = self.renderer.snapshot().cursor.unwrap_or(0);
    }

    fn cleanup<E>(&mut self, sink: &mut impl FnMut(u32, NoteEvent) -> Result<(), E>) -> bool {
        let t = self.renderer.snapshot().cursor.unwrap_or(self.cursor);
        let ok = self.renderer.stop(t, &mut |e| sink(0, e)).is_ok();
        self.running = false;
        if ok && self.renderer.snapshot().status == RenderStatus::Fault {
            return self.renderer.recover().is_ok();
        }
        ok
    }
    fn begin(&mut self, host: HostTime, bpm: f64, beat: f64) -> bool {
        if self.remaining == 0 {
            self.exhausted = true;
            self.blocked = true;
            return false;
        }
        if let Some(old) = self.active.take() {
            self.retired[self.retired_count] = Some(old);
            self.retired_count += 1;
        }
        self.remaining -= 1;
        self.active = self.cold[self.remaining].take();
        if self.active.is_none() || self.voices.reset(1).is_err() {
            return false;
        }
        if self
            .renderer
            .reset_epoch(self.renderer.snapshot().cursor.unwrap_or(0), &mut |_| {
                Err::<(), _>(())
            })
            .is_err()
        {
            return false;
        }
        let config = RenderConfig {
            sample_rate: self.rate,
            ..self.renderer.config()
        };
        if self
            .renderer
            .configure(
                0,
                config,
                &self.voices.snapshot(),
                &mut |_| Err::<(), _>(()),
            )
            .is_err()
        {
            return false;
        }
        self.cursor = 0;
        self.next_sub = 0;
        self.phase_origin = 0.;
        self.host_origin = beat;
        self.seconds_origin = host.seconds;
        self.segment_samples = 0;
        self.bpm = bpm;
        self.running = true;
        true
    }
    /// Process a half-open host chunk. The sink receives a checked chunk-local offset.
    pub fn process<E>(
        &mut self,
        host: HostTime,
        controls: Controls,
        sink: &mut impl FnMut(u32, NoteEvent) -> Result<(), E>,
    ) {
        let valid = host
            .beat
            .filter(|v| v.is_finite() && (0. ..=1e9).contains(v))
            .zip(
                host.bpm
                    .filter(|v| v.is_finite() && (30. ..=240.).contains(v)),
            )
            .filter(|_| {
                (1..=8192).contains(&host.frames)
                    && host.seconds.is_none_or(|s| s.is_finite())
                    && controls.routes.iter().all(|r| *r <= 6)
            });
        let enabled = controls.arm && !controls.bypass && host.playing && valid.is_some();
        if !enabled {
            if self.running || self.blocked || self.reset {
                if self.cleanup(sink) {
                    self.blocked = self.exhausted;
                    self.reset = false;
                } else {
                    self.blocked = true;
                }
            }
            return;
        }
        let (beat, bpm) = valid.unwrap();
        let elapsed = self.segment_samples as f64 / self.rate;
        let expected = self.host_origin + elapsed * self.bpm / 60.;
        let tolerance = 2. * self.bpm / (60. * self.rate) + 2e-9;
        let seconds_jump = self
            .seconds_origin
            .zip(host.seconds)
            .is_some_and(|(a, b)| (a + elapsed - b).abs() > 2. / self.rate + 2e-9);
        let jump = self.running && ((expected - beat).abs() > tolerance || seconds_jump);
        if self.reset || jump {
            if !self.cleanup(sink) {
                self.blocked = true;
                return;
            }
            self.reset = false;
            self.blocked = false;
        }
        if self.blocked {
            if !self.cleanup(sink) {
                return;
            }
            return;
        }
        if !self.running && !self.begin(host, bpm, beat) {
            self.blocked = true;
            return;
        }
        if bpm != self.bpm {
            self.phase_origin += self.segment_samples as f64 * self.bpm / (60. * self.rate);
            self.host_origin = beat;
            self.seconds_origin = host.seconds;
            self.segment_samples = 0;
            self.bpm = bpm;
        }
        let phase = self.phase_origin + self.segment_samples as f64 * self.bpm / (60. * self.rate);
        let mut ticks = [ClockTick::default(); 32];
        let Ok(n) = schedule_block(
            BlockTime {
                start_quarter: phase,
                bpm,
                sample_rate: self.rate,
                frames: host.frames,
            },
            &mut ticks,
        ) else {
            self.blocked = true;
            return;
        };
        let base = self.cursor;
        let Some(end) = base.checked_add(host.frames as u64) else {
            self.blocked = true;
            return;
        };
        let mut emit = |e: NoteEvent| {
            let offset = e
                .sample
                .checked_sub(base)
                .filter(|x| *x < host.frames as u64)
                .ok_or(())?;
            sink(offset as u32, e).map_err(|_| ())
        };
        let mut failed = false;
        if let Some(engine) = self.active.as_mut() {
            for tick in &ticks[..n] {
                if tick.subdivision != self.next_sub {
                    continue;
                }
                for (i, dest) in Destination::ALL.into_iter().enumerate() {
                    let route = controls.routes[i];
                    let src = if route == 0 {
                        None
                    } else {
                        SourceId::new(usize::from(route - 1)).ok()
                    };
                    if engine.connect(dest, src).is_err() {
                        failed = true;
                        break;
                    }
                }
                if failed {
                    break;
                }
                let frame = engine.tick_next();
                if self.voices.consume(&frame).is_err() {
                    failed = true;
                    break;
                }
                let v = self.voices.snapshot();
                let t = base + tick.frame as u64;
                let result = if self.renderer.snapshot().status == RenderStatus::Stopped {
                    self.renderer.start(t, &v, &mut emit)
                } else {
                    self.renderer.process(t, &v, &mut emit)
                };
                if result.is_err() {
                    failed = true;
                    break;
                }
                self.next_sub += 1;
            }
        } else {
            failed = true;
        }
        if !failed && self.renderer.flush_before(end, &mut emit).is_err() {
            failed = true;
        }
        self.cursor = end;
        self.segment_samples = self.segment_samples.saturating_add(host.frames as u64);
        if failed {
            self.blocked = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cold_reserve_is_consumed_only_by_fresh_starts() {
        let mut c = Controller::prepare(48000.).unwrap();
        let host = HostTime {
            playing: true,
            beat: Some(0.),
            seconds: Some(0.),
            bpm: Some(60.),
            frames: 1,
        };
        let controls = Controls {
            arm: true,
            ..Controls::default()
        };
        for i in 0..64 {
            if i != 0 {
                c.reset();
            }
            let mut events = Vec::new();
            c.process(host, controls, &mut |offset, e| {
                events.push((offset, e));
                Ok::<_, ()>(())
            });
            assert_eq!(c.state().remaining, 63 - i);
            assert!(c.state().running);
            assert_eq!(events.len(), if i == 0 { 4 } else { 8 });
        }
        c.reset();
        let mut events = Vec::new();
        c.process(host, controls, &mut |offset, e| {
            events.push((offset, e));
            Ok::<_, ()>(())
        });
        assert!(c.state().exhausted && c.state().blocked && !c.state().running);
        assert_eq!(events.len(), 4);
        assert!(
            events
                .iter()
                .all(|(_, e)| e.kind == harmonic_grid_engine::NoteKind::Off)
        );
    }
}
