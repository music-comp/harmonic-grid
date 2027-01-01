//! Sample-causal hosted performance and bounded prepared ownership.
use crate::factory::{self, Ports, Ready, Request, ResetSpec, Retired, Thread, Worker};
use harmonic_grid_engine::{
    BlockTime, ClockTick, Destination, Engine, EventLog, HarmonyConfig, NoteEvent, NoteRenderer,
    Register, RenderConfig, RenderSnapshot, RenderStatus, Snapshot, SourceConfig, SourceId,
    VoiceSnapshot, Voicing, VoicingMode, VoicingTable, default_sources, schedule_block,
};
use music_comp_mt::harmony::HarmonicCatalogue;

#[derive(Debug, Clone, Copy)]
pub struct HostTime {
    pub playing: bool,
    pub beat: Option<f64>,
    pub seconds: Option<f64>,
    pub bpm: Option<f64>,
    pub frames: usize,
}
#[derive(Debug, Clone, Copy)]
pub struct Controls {
    pub arm: bool,
    pub bypass: bool,
    pub routes: [u8; 6],
    pub harmony: HarmonyConfig,
    pub restart: bool,
    pub reset_sources: bool,
    pub sources: [SourceConfig; 6],
    pub mode: VoicingMode,
    pub window: u8,
    pub render: RenderConfig,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            arm: false,
            bypass: false,
            routes: [1, 2, 3, 0, 0, 0],
            harmony: HarmonyConfig::default(),
            restart: false,
            reset_sources: false,
            sources: default_sources(),
            mode: VoicingMode::Close,
            window: 3,
            render: RenderConfig::default(),
        }
    }
}
impl Controls {
    pub fn valid(self) -> bool {
        self.harmony.validate().is_ok()
            && self.sources.into_iter().all(|s| s.validate().is_ok())
            && self.render.validate().is_ok()
            && self.window < 7
            && self.routes.into_iter().all(|r| r <= 6)
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Fault {
    InvalidControls,
    Preparation,
    Render,
    Scheduler,
}
#[derive(Debug, Clone, Copy)]
pub struct State {
    pub remaining: usize,
    pub preparing: bool,
    pub blocked: bool,
    pub running: bool,
    pub sample: u64,
    pub subdivision: u64,
    pub active_seed: u64,
    pub pending_seed: u64,
    pub source_revisions: [u64; 6],
    pub applied_revisions: [u64; 6],
    pub retired_backlog: usize,
    pub refill_pending: bool,
    pub host: Option<HostTime>,
    pub sample_rate: f64,
    pub tempo: f64,
    pub fault: Option<Fault>,
}
/// Actual bounded inspection data. All fields are fixed-size values.
#[derive(Debug, Clone)]
pub struct Inspection {
    pub state: State,
    pub controls: Controls,
    pub harmony: Option<Snapshot>,
    pub history: [Option<harmonic_grid_engine::HarmonyEvent>; 8],
    pub sources: [SourceConfig; 6],
    pub routes: [u8; 6],
    pub source_outputs: [Option<harmonic_grid_engine::StepOutputs>; 6],
    pub classes: [[u8; 4]; 7],
    pub voices: VoiceSnapshot,
    pub render: RenderSnapshot,
    pub events: [Option<NoteEvent>; 8],
    pub event_total: u64,
    pub event_dropped: u64,
}
struct Cold {
    spec: ResetSpec,
    engine: Box<Engine>,
}

pub struct Controller {
    ports: Ports,
    _thread: Option<Thread>,
    held: Option<Retired>,
    cold: [Option<Cold>; 64],
    active: Option<Box<Engine>>,
    voices: Vec<Voicing>,
    voice_index: usize,
    classes: [[u8; 4]; 7],
    renderer: NoteRenderer,
    events: EventLog,
    rate: f64,
    controls: Controls,
    spec: ResetSpec,
    revisions: [u64; 6],
    applied: [u64; 6],
    source_jobs: [bool; 6],
    refill: Option<ResetSpec>,
    running: bool,
    blocked: bool,
    fault: Option<Fault>,
    host: Option<HostTime>,
    preparing: bool,
    reset: bool,
    cursor: u64,
    next_sub: u64,
    phase_origin: f64,
    host_origin: f64,
    seconds_origin: Option<f64>,
    segment_samples: u64,
    bpm: f64,
}
fn voice_index(mode: VoicingMode, window: u8) -> Option<usize> {
    let m = match mode {
        VoicingMode::RootPosition => 0,
        VoicingMode::Close => 1,
        VoicingMode::Open => 2,
    };
    (window < 7).then_some(m * 7 + usize::from(window))
}
impl Controller {
    pub fn prepare(rate: f64) -> Option<Self> {
        Self::prepare_with(rate, Controls::default(), true).map(|(c, _)| c)
    }
    /// Preparation and worker creation occur outside processing.
    pub fn prepare_with(
        rate: f64,
        controls: Controls,
        threaded: bool,
    ) -> Option<(Self, Option<Worker>)> {
        let render = RenderConfig {
            sample_rate: rate,
            ..controls.render
        };
        render.validate().ok()?;
        let vi = voice_index(controls.mode, controls.window)?;
        let spec = ResetSpec {
            seed: controls.harmony.seed,
            start: controls.harmony.start,
            relation: match controls.harmony.relation {
                music_comp_mt::harmony::DiatonicRelation::OneClassApart => 0,
                music_comp_mt::harmony::DiatonicRelation::Semitone => 1,
                music_comp_mt::harmony::DiatonicRelation::RootFifth => 2,
            },
            source_seeds: controls.sources.map(|s| s.seed),
        };
        let first = spec.prepare()?;
        let classes = std::array::from_fn(|i| {
            let pcs = first.space().members()[i]
                .chord
                .pitch_classes_in_chord_order();
            let mut a = [0; 4];
            for (j, p) in pcs.into_iter().enumerate() {
                a[j] = p;
            }
            a
        });
        let mut voices = Vec::with_capacity(21);
        for mode in [
            VoicingMode::RootPosition,
            VoicingMode::Close,
            VoicingMode::Open,
        ] {
            for w in 0..7 {
                let table =
                    VoicingTable::prepare(first.space(), mode, Register::new(12 + 12 * w).ok()?)
                        .ok()?;
                voices.push(Voicing::new(table, spec.start).ok()?);
            }
        }
        let mut cold: [Option<Cold>; 64] = std::array::from_fn(|_| None);
        cold[0] = Some(Cold {
            spec,
            engine: first,
        });
        for slot in &mut cold[1..] {
            *slot = Some(Cold {
                spec,
                engine: spec.prepare()?,
            });
        }
        let (ports, worker) = factory::channels();
        let (thread, worker) = if threaded {
            (Some(Thread::start(worker).ok()?), None)
        } else {
            (None, Some(worker))
        };
        Some((
            Self {
                ports,
                _thread: thread,
                held: None,
                cold,
                active: None,
                voices,
                voice_index: vi,
                classes,
                renderer: NoteRenderer::new(render).ok()?,
                events: EventLog::default(),
                rate,
                controls,
                spec,
                revisions: [0; 6],
                applied: [0; 6],
                source_jobs: [false; 6],
                refill: None,
                running: false,
                blocked: false,
                fault: None,
                host: None,
                preparing: false,
                reset: false,
                cursor: 0,
                next_sub: 0,
                phase_origin: 0.,
                host_origin: 0.,
                seconds_origin: None,
                segment_samples: 0,
                bpm: 60.,
            },
            worker,
        ))
    }
    pub fn state(&self) -> State {
        State {
            remaining: self
                .cold
                .iter()
                .flatten()
                .filter(|c| c.spec == self.spec)
                .count(),
            preparing: self.preparing,
            blocked: self.blocked,
            running: self.running,
            sample: self.cursor,
            subdivision: self.next_sub,
            active_seed: self.spec.seed,
            pending_seed: self.controls.harmony.seed,
            source_revisions: self.revisions,
            applied_revisions: self.applied,
            retired_backlog: 128 - self.ports.retired.slots(),
            refill_pending: self.refill.is_some(),
            host: self.host,
            sample_rate: self.rate,
            tempo: self.bpm,
            fault: self.fault,
        }
    }
    pub fn inspect(&self) -> Inspection {
        let engine = self.active.as_deref();
        let harmony = engine.map(Engine::snapshot);
        let history = std::array::from_fn(|i| {
            let e = engine?;
            let s = harmony.as_ref()?;
            let count = s.decisions.min(harmonic_grid_engine::HISTORY as u64) as usize;
            let index = count.checked_sub(1 + i)?;
            e.event(index).cloned()
        });
        Inspection {
            state: self.state(),
            controls: self.controls,
            harmony,
            history,
            classes: self.classes,
            sources: std::array::from_fn(|i| {
                engine.map_or(self.controls.sources[i], |e| {
                    e.source(SourceId::new(i).unwrap())
                })
            }),
            routes: self.controls.routes,
            source_outputs: std::array::from_fn(|i| {
                engine.and_then(|e| e.source_output(SourceId::new(i).unwrap()).cloned())
            }),
            voices: self.voices[self.voice_index].snapshot(),
            render: self.renderer.snapshot(),
            events: std::array::from_fn(|i| {
                let n = self.events.total().min(64) as usize;
                n.checked_sub(i + 1).and_then(|j| self.events.get(j))
            }),
            event_total: self.events.total(),
            event_dropped: self.events.dropped(),
        }
    }
    pub fn reset(&mut self) {
        self.reset = true;
    }
    fn fail(&mut self, fault: Fault) {
        self.blocked = true;
        self.fault = Some(fault);
    }
    /// Stop and join the preparation worker outside the audio callback.
    /// The renderer remains owned here for acknowledged cleanup on reactivation.
    pub fn deactivate(&mut self) {
        self._thread.take();
    }
    pub fn inherit_output(&mut self, previous: &mut Self) {
        std::mem::swap(&mut self.renderer, &mut previous.renderer);
        self.reset = true;
        self.cursor = self.renderer.snapshot().cursor.unwrap_or(0);
    }
    fn can_retire(&self) -> bool {
        self.held.is_none() && self.ports.retired.slots() > 0
    }
    fn retire(&mut self, old: Retired) {
        if let Err(rtrb::PushError::Full(old)) = self.ports.retired.push(old) {
            self.held = Some(old);
        }
    }
    fn service(&mut self) {
        if let Some(old) = self.held.take()
            && let Err(rtrb::PushError::Full(old)) = self.ports.retired.push(old)
        {
            self.held = Some(old);
            return;
        }
        // Free stale cold entries in bounded batches before accepting new batches.
        let mut n = 0;
        for i in 0..64 {
            if n == 8 || !self.can_retire() {
                break;
            }
            if self.cold[i].as_ref().is_some_and(|c| c.spec != self.spec) {
                let c = self.cold[i].take().unwrap();
                self.retire(Retired::Engine(c.engine));
                n += 1;
            }
        }
        for _ in 0..16 {
            if !self.can_retire() {
                break;
            }
            let Ok(ready) = self.ports.ready.pop() else {
                break;
            };
            match ready {
                Ready::Failed(request) => match request {
                    Request::Batch(spec) => {
                        self.refill = None;
                        if spec == self.spec {
                            self.fail(Fault::Preparation);
                        }
                    }
                    Request::Source { slot, revision, .. } => {
                        self.source_jobs[slot] = false;
                        if revision == self.revisions[slot] {
                            self.fail(Fault::Preparation);
                        }
                    }
                },
                Ready::Batch(spec, engines) => {
                    self.refill = None;
                    if spec == self.spec
                        && self.cold.iter().filter(|c| c.is_none()).count() >= factory::BATCH
                    {
                        let mut it = engines.into_iter();
                        for slot in self
                            .cold
                            .iter_mut()
                            .filter(|c| c.is_none())
                            .take(factory::BATCH)
                        {
                            *slot = it.next().map(|engine| Cold { spec, engine });
                        }
                    } else {
                        self.retire(Retired::Batch(engines));
                    }
                }
                Ready::Source {
                    slot,
                    revision,
                    source,
                } => {
                    self.source_jobs[slot] = false;
                    if revision == self.revisions[slot]
                        && self.applied[slot] != revision
                        && self.active.is_some()
                    {
                        let id = SourceId::new(slot).unwrap();
                        let e = self.active.as_mut().unwrap();
                        let old = e.exchange_source(id, source);
                        let s = self.controls.sources[slot];
                        let _ = e.set_source_live(id, s.kind, s.length, s.q);
                        self.applied[slot] = revision;
                        self.retire(Retired::Source(old));
                    } else {
                        self.retire(Retired::Source(source));
                    }
                }
            }
        }
        let remaining = self
            .cold
            .iter()
            .flatten()
            .filter(|c| c.spec == self.spec)
            .count();
        if self.blocked {
            return;
        }
        if remaining <= factory::LOW
            && self.refill.is_none()
            && self.cold.iter().filter(|c| c.is_none()).count() >= factory::BATCH
            && self.ports.requests.push(Request::Batch(self.spec)).is_ok()
        {
            self.refill = Some(self.spec);
        }
        for i in 0..6 {
            if self.active.is_some()
                && self.revisions[i] != self.applied[i]
                && !self.source_jobs[i]
                && self
                    .ports
                    .requests
                    .push(Request::Source {
                        slot: i,
                        revision: self.revisions[i],
                        config: self.controls.sources[i],
                    })
                    .is_ok()
            {
                self.source_jobs[i] = true;
            }
        }
    }
    fn cleanup<E>(&mut self, sink: &mut impl FnMut(u32, NoteEvent) -> Result<(), E>) -> bool {
        let t = self.renderer.snapshot().cursor.unwrap_or(self.cursor);
        let ok = self
            .renderer
            .stop(t, &mut |e| {
                sink(0, e)?;
                let _ = self.events.record(e);
                Ok::<_, E>(())
            })
            .is_ok();
        self.running = false;
        if ok && self.renderer.snapshot().status == RenderStatus::Fault {
            return self.renderer.recover().is_ok();
        }
        ok
    }
    fn begin(&mut self, host: HostTime, bpm: f64, beat: f64) -> bool {
        if !self.can_retire() && self.active.is_some() {
            self.preparing = true;
            return false;
        }
        let Some(index) = self
            .cold
            .iter()
            .position(|c| c.as_ref().is_some_and(|c| c.spec == self.spec))
        else {
            self.preparing = true;
            return false;
        };
        if let Some(old) = self.active.take() {
            self.retire(Retired::Engine(old));
        }
        self.active = self.cold[index].take().map(|c| c.engine);
        let Some(e) = self.active.as_mut() else {
            return false;
        };
        for (i, s) in self.controls.sources.into_iter().enumerate() {
            if e.set_source_live(SourceId::new(i).unwrap(), s.kind, s.length, s.q)
                .is_err()
            {
                return false;
            }
        }
        self.applied = self.revisions;
        let Some(index) = voice_index(self.controls.mode, self.controls.window) else {
            return false;
        };
        self.voice_index = index;
        if self.voices[self.voice_index]
            .reset(self.spec.start)
            .is_err()
            || self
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
            ..self.controls.render
        };
        if self
            .renderer
            .configure(
                0,
                config,
                &self.voices[self.voice_index].snapshot(),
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
        self.preparing = false;
        true
    }
    fn update_controls(&mut self, next: Controls) -> bool {
        let restart = next.restart != self.controls.restart;
        let reset_sources = next.reset_sources != self.controls.reset_sources;
        let mut spec = self.spec;
        if restart {
            spec.seed = next.harmony.seed;
        }
        spec.start = next.harmony.start;
        spec.relation = match next.harmony.relation {
            music_comp_mt::harmony::DiatonicRelation::OneClassApart => 0,
            music_comp_mt::harmony::DiatonicRelation::Semitone => 1,
            music_comp_mt::harmony::DiatonicRelation::RootFifth => 2,
        };
        let epoch = spec.seed != self.spec.seed
            || spec.start != self.spec.start
            || spec.relation != self.spec.relation
            || next.mode != self.controls.mode
            || next.window != self.controls.window
            || restart;
        for i in 0..6 {
            if next.sources[i].seed != self.spec.source_seeds[i] || reset_sources {
                self.revisions[i] = self.revisions[i].saturating_add(1);
            }
            spec.source_seeds[i] = next.sources[i].seed;
        }
        self.spec = spec;
        self.controls = next;
        epoch
    }
    pub fn process<E>(
        &mut self,
        host: HostTime,
        controls: Controls,
        sink: &mut impl FnMut(u32, NoteEvent) -> Result<(), E>,
    ) {
        self.host = Some(host);
        if !controls.valid() {
            if self.running || self.renderer.snapshot().status != RenderStatus::Stopped {
                let _ = self.cleanup(sink);
            }
            self.fail(Fault::InvalidControls);
            return;
        }
        let epoch = self.update_controls(controls);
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
                    && controls.window < 7
            });
        self.service();
        if !controls.arm || controls.bypass || !host.playing || valid.is_none() {
            if self.running || self.blocked || self.reset || epoch {
                if self.cleanup(sink) {
                    if !controls.arm || self.reset {
                        self.blocked = false;
                        self.fault = None;
                    }
                    self.reset = false;
                } else {
                    self.fail(Fault::Render);
                }
            }
            self.preparing = false;
            return;
        }
        let (beat, bpm) = valid.unwrap();
        let elapsed = self.segment_samples as f64 / self.rate;
        let tolerance = 2. * self.bpm / (60. * self.rate) + 2e-9;
        let jump = self.running
            && ((self.host_origin + elapsed * self.bpm / 60. - beat).abs() > tolerance
                || self
                    .seconds_origin
                    .zip(host.seconds)
                    .is_some_and(|(a, b)| (a + elapsed - b).abs() > 2. / self.rate + 2e-9));
        if self.blocked && !self.reset {
            let _ = self.cleanup(sink);
            return;
        }
        if self.reset || jump || epoch {
            if !self.cleanup(sink) {
                self.fail(Fault::Render);
                return;
            }
            self.reset = false;
            self.blocked = false;
            self.fault = None;
        }
        if self.blocked {
            let _ = self.cleanup(sink);
            return;
        }
        if !self.running && !self.begin(host, bpm, beat) {
            return;
        }
        let e = self.active.as_mut().unwrap();
        let h = self.controls.harmony;
        if e.set_parameters(h.length, h.q, h.locked, h.lfo).is_err() {
            self.fail(Fault::InvalidControls);
            return;
        }
        for (i, s) in self.controls.sources.into_iter().enumerate() {
            // A pending seed retains its old machine until its prepared handoff.
            if e.set_source_live(SourceId::new(i).unwrap(), s.kind, s.length, s.q)
                .is_err()
            {
                self.fail(Fault::InvalidControls);
                return;
            }
        }
        for (i, d) in Destination::ALL.into_iter().enumerate() {
            let route = controls.routes[i];
            let src = if route == 0 {
                None
            } else {
                SourceId::new(usize::from(route - 1)).ok()
            };
            if e.connect(d, src).is_err() {
                self.fail(Fault::InvalidControls);
                return;
            }
        }
        let config = RenderConfig {
            sample_rate: self.rate,
            ..controls.render
        };
        if config != self.renderer.config()
            && self
                .renderer
                .configure(
                    self.cursor,
                    config,
                    &self.voices[self.voice_index].snapshot(),
                    &mut |n| {
                        sink(0, n)?;
                        let _ = self.events.record(n);
                        Ok::<_, E>(())
                    },
                )
                .is_err()
        {
            self.fail(Fault::Render);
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
            self.fail(Fault::Scheduler);
            return;
        };
        let base = self.cursor;
        let Some(end) = base.checked_add(host.frames as u64) else {
            self.fail(Fault::Scheduler);
            return;
        };
        let events = &mut self.events;
        let mut emit = |n: NoteEvent| {
            let offset = n
                .sample
                .checked_sub(base)
                .filter(|x| *x < host.frames as u64)
                .ok_or(())?;
            sink(offset as u32, n).map_err(|_| ())?;
            let _ = events.record(n);
            Ok::<_, ()>(())
        };
        let mut failed = false;
        for tick in &ticks[..n] {
            if tick.subdivision < self.next_sub {
                continue;
            }
            if tick.subdivision > self.next_sub {
                failed = true;
                break;
            }
            let frame = e.tick_next();
            let voices = &mut self.voices[self.voice_index];
            if voices.consume(&frame).is_err() {
                failed = true;
                break;
            }
            let v = voices.snapshot();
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
        if !failed && self.renderer.flush_before(end, &mut emit).is_err() {
            failed = true;
        }
        self.cursor = end;
        self.segment_samples = self.segment_samples.saturating_add(host.frames as u64);
        if failed {
            self.fail(Fault::Render);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmonic_grid_engine::{NoteKind, PreparedSource, PulseKind};
    fn host() -> HostTime {
        HostTime {
            playing: true,
            beat: Some(0.),
            seconds: Some(0.),
            bpm: Some(60.),
            frames: 1,
        }
    }
    fn run(c: &mut Controller, controls: Controls) -> Vec<NoteEvent> {
        let mut out = Vec::new();
        let mut h = host();
        if c.running {
            let elapsed = c.segment_samples as f64 / c.rate;
            h.beat = Some(c.host_origin + elapsed * c.bpm / 60.);
            h.seconds = c.seconds_origin.map(|s| s + elapsed);
        }
        c.process(h, controls, &mut |_, e| {
            out.push(e);
            Ok::<_, ()>(())
        });
        out
    }
    #[test]
    fn paused_factory_budget_refill_and_retirement_backpressure() {
        let (mut c, worker) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let mut worker = worker.unwrap();
        let controls = Controls {
            arm: true,
            ..Controls::default()
        };
        for i in 0..64 {
            if i != 0 {
                c.reset();
            }
            let out = run(&mut c, controls);
            assert_eq!(out.len(), if i == 0 { 4 } else { 8 });
            assert_eq!(c.state().remaining, 63 - i);
        }
        c.reset();
        let out = run(&mut c, controls);
        assert_eq!(out.len(), 4);
        assert!(out.iter().all(|e| e.kind == NoteKind::Off));
        assert!(c.state().preparing && !c.state().running);
        assert!(worker.run_once());
        let out = run(&mut c, controls);
        assert_eq!(out.len(), 4, "state {:?}", c.state());
        assert!(c.state().running);

        // Saturate retirement with real owning objects. A failed push is
        // retained in the fixed held slot until the worker drains it.
        while c.ports.retired.slots() > 0 {
            let s = PreparedSource::prepare(default_sources()[0]).unwrap();
            assert!(c.ports.retired.push(Retired::Source(s)).is_ok());
        }
        let s = PreparedSource::prepare(default_sources()[1]).unwrap();
        c.retire(Retired::Source(s));
        assert!(c.held.is_some());
        c.service();
        assert!(c.held.is_some());
        assert!(worker.run_once());
        c.service();
        assert!(c.held.is_none());
    }
    #[test]
    fn source_revisions_coalesce_without_resetting_other_streams() {
        let (mut c, worker) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let mut worker = worker.unwrap();
        let mut controls = Controls {
            arm: true,
            ..Controls::default()
        };
        run(&mut c, controls);
        controls.sources[5].seed = 99;
        run(&mut c, controls);
        controls.sources[5].seed = 100;
        controls.sources[5].kind = PulseKind::Turing { stage: 4 };
        controls.sources[5].q = 0.;
        run(&mut c, controls);
        assert_eq!(c.state().source_revisions[5], 2);
        assert_eq!(c.state().applied_revisions[5], 0);
        while worker.run_once() {}
        run(&mut c, controls); // stale 99 is retired, 100 requested
        while worker.run_once() {}
        run(&mut c, controls);
        let s = c.inspect();
        assert_eq!(s.sources[5].seed, 100);
        assert_eq!(s.sources[5].kind, PulseKind::Turing { stage: 4 });
        assert_eq!(s.sources[5].q, 0.);
        assert_eq!(s.state.applied_revisions[5], 2);
        assert_eq!(s.state.subdivision, 1);
        assert_eq!(s.state.active_seed, 42);
        assert!(s.state.running);
        controls.restart = true;
        controls.harmony.seed = 99;
        let out = run(&mut c, controls);
        assert!(out.iter().all(|e| e.kind == NoteKind::Off));
        assert!(c.state().preparing);
        let mut resumed = Vec::new();
        for _ in 0..20 {
            while worker.run_once() {}
            resumed.extend(run(&mut c, controls));
            if c.state().running {
                break;
            }
        }
        assert_eq!(resumed.len(), 4, "state {:?}", c.state());
        assert_eq!(c.state().active_seed, 99);
        assert_eq!(c.state().applied_revisions[5], 2);
    }
    #[test]
    fn rejected_output_latches_until_explicit_recovery_and_cleanup() {
        let (mut c, _) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let mut controls = Controls {
            arm: true,
            ..Controls::default()
        };
        let mut accepted = Vec::new();
        c.process(host(), controls, &mut |_, e| {
            if accepted.len() == 2 {
                return Err(());
            }
            accepted.push(e);
            Ok(())
        });
        assert_eq!(accepted.len(), 2);
        assert!(c.state().blocked);
        let mut cleanup = Vec::new();
        controls.window = 4; // An unrelated epoch edit cannot clear a fault.
        c.process(host(), controls, &mut |_, e| {
            cleanup.push(e);
            Ok::<_, ()>(())
        });
        assert!(c.state().blocked && !c.state().running);
        assert_eq!(cleanup.len(), 2);
        assert!(cleanup.iter().all(|e| e.kind == NoteKind::Off));
        let mut stopped = host();
        stopped.playing = false;
        c.process(stopped, controls, &mut |_, _| Ok::<_, ()>(()));
        assert!(c.state().blocked);
        assert!(run(&mut c, controls).is_empty());
        c.reset();
        let resumed = run(&mut c, controls);
        assert_eq!(resumed.len(), 4);
        assert!(!c.state().blocked);
    }
    #[test]
    fn invalid_controls_retry_acknowledged_cleanup() {
        let (mut c, _) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let controls = Controls {
            arm: true,
            ..Controls::default()
        };
        assert_eq!(run(&mut c, controls).len(), 4);
        let invalid = Controls {
            window: 7,
            ..controls
        };
        let mut offs = Vec::new();
        c.process(host(), invalid, &mut |_, e| {
            if offs.len() == 1 {
                return Err(());
            }
            offs.push(e);
            Ok(())
        });
        assert_eq!(offs.len(), 1);
        c.process(host(), invalid, &mut |_, e| {
            offs.push(e);
            Ok::<_, ()>(())
        });
        assert_eq!(offs.len(), 4);
        assert!(offs.iter().all(|e| e.kind == NoteKind::Off));
        assert!(c.state().blocked);
        assert!(run(&mut c, controls).is_empty());
    }
    #[test]
    fn failed_factory_result_is_reported_and_never_installed() {
        let (mut c, worker) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let mut worker = worker.unwrap();
        let controls = Controls {
            arm: true,
            ..Controls::default()
        };
        run(&mut c, controls);
        c.revisions[0] = 1;
        c.source_jobs[0] = true;
        let invalid = SourceConfig {
            q: f32::NAN,
            ..controls.sources[0]
        };
        assert!(
            c.ports
                .requests
                .push(Request::Source {
                    slot: 0,
                    revision: 1,
                    config: invalid
                })
                .is_ok()
        );
        assert!(worker.run_once());
        let out = run(&mut c, controls);
        assert!(out.iter().all(|e| e.kind == NoteKind::Off));
        assert!(c.state().blocked);
        assert!(!c.source_jobs[0]);
        assert_eq!(c.inspect().sources[0], controls.sources[0]);
    }
    #[test]
    fn long_performance_and_snapshot_backpressure_do_not_stop_music() {
        let (mut c, _) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let controls = Controls {
            arm: true,
            ..Controls::default()
        };
        let (mut publisher, reader) = crate::bridge::channel();
        let watermark = reader.open();
        let mut notes = 0u64;
        let mut pos = 0u64;
        for _ in 0..6010 {
            let h = HostTime {
                playing: true,
                beat: Some(pos as f64 / 12000.),
                seconds: Some(pos as f64 / 48000.),
                bpm: Some(240.),
                frames: 8192,
            };
            c.process(h, controls, &mut |_, _| {
                notes += 1;
                Ok::<_, ()>(())
            });
            publisher.publish(c.inspect());
            pos += 8192;
        }
        let s = c.inspect();
        assert!(s.state.running && !s.state.blocked);
        assert!(s.harmony.unwrap().decisions > 4096);
        assert!(notes > 4096);
        assert!(reader.dropped() >= 6002);
        let reopened = reader.open();
        assert!(reader.latest(reopened).is_none());
        assert!(reader.latest(watermark).is_none());
        publisher.publish(c.inspect());
        let fresh = reader.latest(reopened).unwrap();
        assert!(fresh.sequence > reopened && fresh.dropped > 0);
    }
    #[test]
    fn routes_and_live_fields_preserve_independent_streams() {
        let (mut a, _) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let (mut b, _) = Controller::prepare_with(48000., Controls::default(), false).unwrap();
        let mut x = Controls {
            arm: true,
            ..Controls::default()
        };
        for s in &mut x.sources {
            s.kind = PulseKind::Turing { stage: 0 };
        }
        let mut y = x;
        let mut pos = 0u64;
        let mut changed = [false; 6];
        for step in 0..100 {
            // Each socket is independently rerouted for its own interval.
            let slot = step / 15;
            if slot < 6 {
                y.routes[slot] = 6;
            }
            if step == 30 {
                y.harmony.q = 0.25;
                y.harmony.locked = true;
                x.harmony.q = 0.25;
                x.harmony.locked = true;
                y.sources[4].q = 0.75;
                x.sources[4].q = 0.75;
            }
            let h = HostTime {
                playing: true,
                beat: Some(pos as f64 / 12000.),
                seconds: Some(pos as f64 / 48000.),
                bpm: Some(240.),
                frames: 3000,
            };
            a.process(h, x, &mut |_, _| Ok::<_, ()>(()));
            b.process(h, y, &mut |_, _| Ok::<_, ()>(()));
            let sa = a.inspect();
            let sb = b.inspect();
            assert!(sa.state.running && sb.state.running);
            assert_eq!(sa.source_outputs, sb.source_outputs);
            for i in 0..6 {
                changed[i] |= sa.routes[i] != sb.routes[i];
            }
            pos += 3000;
        }
        assert!(changed.into_iter().all(|v| v));
        // Pending harmonic seed survives an unrelated start edit.
        x.harmony.seed = 99;
        x.harmony.start = 2;
        run(&mut a, x);
        assert_eq!((a.state().active_seed, a.state().pending_seed), (42, 99));
        x.restart = true;
        run(&mut a, x);
        assert_eq!((a.state().active_seed, a.state().pending_seed), (99, 99));
    }
}
