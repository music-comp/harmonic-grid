//! Editor controls for the shared performance engine.
use harmonic_grid_engine::{
    Engine, EventLog, HarmonyConfig, NoteRenderer, PreviewClock, Register, RenderConfig,
    RenderError, RenderStatus, VisualClock, Voicing, VoicingMode, VoicingTable,
};
pub(crate) use harmonic_grid_engine::{LENGTHS, Reason};
use music_comp_mt::harmony::DiatonicRelation;

pub(crate) const LABELS: [&str; 7] = ["Cmaj7", "Dm7", "Em7", "Fmaj7", "G7", "Am7", "Bm7b5"];
pub(crate) const RELATIONS: [DiatonicRelation; 3] = [
    DiatonicRelation::OneClassApart,
    DiatonicRelation::Semitone,
    DiatonicRelation::RootFifth,
];

#[derive(Debug)]
pub(crate) struct WalkPatch {
    pub seed: u64,
    pub active_seed: u64,
    pub start: usize,
    pub relation: DiatonicRelation,
    pub length: usize,
    pub q: f32,
    pub locked: bool,
    pub lfo: bool,
    pub bpm: f64,
    pub running: bool,
    pub engine: Engine,
    pub voices: Voicing,
    pub renderer: NoteRenderer,
    pub events: EventLog,
    pub render_error: Option<RenderError>,
    virtual_clock: PreviewClock,
    clock: VisualClock,
}
impl Default for WalkPatch {
    fn default() -> Self {
        let engine = Engine::prepare(HarmonyConfig::default()).expect("valid defaults");
        let table = VoicingTable::prepare(engine.space(), VoicingMode::Close, Register::default())
            .expect("valid default catalogue");
        let voices = Voicing::new(table, 1).expect("valid start");
        Self {
            seed: 42,
            active_seed: 42,
            start: 1,
            relation: RELATIONS[0],
            length: 16,
            q: 0.5,
            locked: false,
            lfo: false,
            bpm: 120.,
            running: false,
            engine,
            voices,
            renderer: NoteRenderer::default(),
            events: EventLog::default(),
            render_error: None,
            virtual_clock: PreviewClock::default(),
            clock: VisualClock::default(),
        }
    }
}
impl WalkPatch {
    fn reset(&mut self, seed: u64) {
        self.stop();
        let log = &mut self.events;
        self.renderer
            .reset_epoch(self.virtual_clock.last().unwrap_or(0), &mut |e| {
                log.record(e)
            })
            .expect("preview cleanup");
        self.virtual_clock.reset();
        self.events = EventLog::default();
        self.render_error = None;
        let config = HarmonyConfig {
            start: self.start,
            relation: self.relation,
            seed,
            length: self.length,
            q: self.q,
            locked: self.locked,
            lfo: self.lfo,
        };
        self.engine
            .restart(config)
            .expect("validated editor controls");
        self.voices.reset(self.start).expect("validated start");
        self.active_seed = seed;
    }
    pub fn restart(&mut self) {
        self.reset(self.seed);
    }
    pub fn configure_voices(&mut self, mode: VoicingMode, register: Register) {
        let current = self.voices.snapshot();
        if current.mode == mode && current.register == register {
            return;
        }
        let table = VoicingTable::prepare(self.engine.space(), mode, register)
            .expect("validated catalogue and register");
        self.voices = Voicing::new(table, self.start).expect("validated start");
        self.reset(self.active_seed);
    }
    pub fn select(&mut self, start: usize, relation: DiatonicRelation) {
        if self.start != start || self.relation != relation {
            self.start = start;
            self.relation = relation;
            self.reset(self.active_seed);
        }
    }
    #[cfg(test)]
    pub fn effective_q(&self) -> f32 {
        self.engine.effective_q()
    }
    fn tick(&mut self) {
        let time = self
            .virtual_clock
            .next_subdivision(self.bpm)
            .expect("validated preview tempo");
        self.engine
            .set_parameters(self.length, self.q, self.locked, self.lfo)
            .expect("validated editor controls");
        let frame = self.engine.tick_next();
        self.voices.consume(&frame).expect("matching engine frame");
        let voices = self.voices.snapshot();
        let log = &mut self.events;
        let result = if self.renderer.snapshot().status == RenderStatus::Stopped {
            self.renderer.start(time, &voices, &mut |e| log.record(e))
        } else {
            self.renderer.process(time, &voices, &mut |e| log.record(e))
        };
        if let Err(error) = result {
            self.render_error = Some(error);
            self.running = false;
            self.clock.stop();
        }
    }
    pub fn initialize(&mut self) {
        if self.engine.snapshot().next_subdivision == 0 {
            self.tick();
        } else if self.renderer.snapshot().status == RenderStatus::Stopped {
            let log = &mut self.events;
            if let Err(error) = self.renderer.start(
                self.virtual_clock.last().unwrap_or(0),
                &self.voices.snapshot(),
                &mut |e| log.record(e),
            ) {
                self.render_error = Some(error);
            }
        }
    }
    pub fn stop(&mut self) {
        self.running = false;
        self.clock.stop();
        let log = &mut self.events;
        if let Err(error) = self
            .renderer
            .stop(self.virtual_clock.last().unwrap_or(0), &mut |e| {
                log.record(e)
            })
        {
            self.render_error = Some(error);
        }
    }
    pub fn configure_renderer(&mut self, config: RenderConfig) {
        let log = &mut self.events;
        self.render_error = self
            .renderer
            .configure(
                self.virtual_clock.last().unwrap_or(0),
                config,
                &self.voices.snapshot(),
                &mut |e| log.record(e),
            )
            .err();
    }
    pub fn panic(&mut self) {
        self.stop();
    }
    pub fn recover_renderer(&mut self) {
        if self.renderer.snapshot().status == RenderStatus::Fault {
            self.render_error = self.renderer.recover().err();
        }
    }
    pub fn preview_time(&self) -> Option<u64> {
        self.virtual_clock.last()
    }
    pub fn start(&mut self, now: f64) {
        self.initialize();
        self.clock.start(now, self.bpm);
        self.running = self.clock.running();
    }
    pub fn reanchor(&mut self, now: f64) {
        self.clock.reanchor(now, self.bpm);
    }
    pub fn update(&mut self, now: f64) -> bool {
        self.engine
            .set_parameters(self.length, self.q, self.locked, self.lfo)
            .expect("validated editor controls");
        if self.clock.due(now, self.bpm) {
            self.tick();
            true
        } else {
            false
        }
    }
    pub fn step(&mut self, now: f64) {
        self.initialize();
        for _ in 0..4 {
            self.tick();
        }
        self.reanchor(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxurack_mod_turingmachine::TuringMachine;

    #[test]
    fn selection_keeps_active_seed_until_restart() {
        let mut patch = WalkPatch::default();
        patch.start(0.);
        patch.step(0.);
        patch.seed = 99;
        patch.select(1, DiatonicRelation::RootFifth);
        assert_eq!((patch.seed, patch.active_seed), (99, 42));
        assert!(!patch.running && patch.engine.snapshot().decisions == 0);
        patch.step(0.);
        let mut original = TuringMachine::with_seed(42);
        assert_eq!(patch.engine.event(0).unwrap().outputs, original.tick());
        patch.restart();
        assert_eq!((patch.seed, patch.active_seed), (99, 99));
        patch.step(0.);
        let mut pending = TuringMachine::with_seed(99);
        assert_eq!(patch.engine.event(0).unwrap().outputs, pending.tick());
    }

    #[test]
    fn visual_pause_manual_reanchor_gap_and_tempo() {
        let mut auto = WalkPatch::default();
        let mut manual = WalkPatch::default();
        auto.start(0.);
        assert!(!auto.update(0.12));
        for t in [0.125, 0.25, 0.375, 0.5] {
            assert!(auto.update(t));
        }
        manual.step(0.);
        assert_eq!(auto.engine.event(0), manual.engine.event(0));
        auto.step(0.6);
        manual.step(0.);
        assert_eq!(auto.engine.event(1), manual.engine.event(1));
        assert!(!auto.update(0.7));
        assert!(auto.update(0.725));
        let before_gap = auto.engine.snapshot();
        assert!(!auto.update(2.));
        assert_eq!(auto.engine.snapshot(), before_gap);
        assert!(auto.update(2.125));
        let before_backward = auto.engine.snapshot();
        assert!(!auto.update(1.));
        assert_eq!(auto.engine.snapshot(), before_backward);
        auto.stop();
        assert!(!auto.update(3.));
        auto.bpm = 240.;
        auto.start(4.);
        assert!(!auto.update(4.06));
        assert!(auto.update(4.0625));
        auto.restart();
        assert!(!auto.running && auto.engine.snapshot().decisions == 0);
        assert!(!auto.update(5.));
    }
}
