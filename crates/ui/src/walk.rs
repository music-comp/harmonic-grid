//! Editor-owned visual clock, Turing Machine and harmonic walk.
use music_comp_mt::harmony::{CommonPracticeSpace, DiatonicRelation, HarmonicWalk};
use music_comp_mt::scale::Mode;
use oxurack_mod_turingmachine::{StepOutputs, TuringMachine};
use std::f64::consts::TAU;

pub(crate) const LABELS: [&str; 7] = ["Cmaj7", "Dm7", "Em7", "Fmaj7", "G7", "Am7", "Bm7b5"];
pub(crate) const LENGTHS: [usize; 8] = [2, 3, 4, 5, 6, 8, 12, 16];
pub(crate) const RELATIONS: [DiatonicRelation; 3] = [
    DiatonicRelation::OneClassApart,
    DiatonicRelation::Semitone,
    DiatonicRelation::RootFifth,
];
const SESSION_LIMIT: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    Move,
    GateHold,
    NoChoices,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Trace {
    pub pulse: usize,
    pub from: usize,
    pub to: usize,
    pub choices: Vec<usize>,
    pub outputs: StepOutputs,
    pub reason: Reason,
}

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
    pub error: Option<String>,
    pub walk: HarmonicWalk<CommonPracticeSpace>,
    pub trace: Vec<Trace>,
    tm: TuringMachine,
    deadline: Option<f64>,
    last_update: Option<f64>,
}

impl Default for WalkPatch {
    fn default() -> Self {
        let relation = RELATIONS[0];
        let space = CommonPracticeSpace::sevenths(
            "C".parse().expect("C is a pitch"),
            Mode::Ionian,
            relation,
        )
        .expect("Ionian is diatonic");
        Self {
            seed: 42,
            active_seed: 42,
            start: 1,
            relation,
            length: 16,
            q: 0.5,
            locked: false,
            lfo: false,
            bpm: 120.,
            running: false,
            error: None,
            walk: HarmonicWalk::new(space, 1).expect("seven matching degrees"),
            trace: Vec::new(),
            tm: TuringMachine::with_seed(42),
            deadline: None,
            last_update: None,
        }
    }
}

impl WalkPatch {
    pub fn restart(&mut self) {
        self.reset_with_seed(self.seed);
    }

    fn reset_with_seed(&mut self, seed: u64) {
        let space = CommonPracticeSpace::sevenths(
            "C".parse().expect("C is a pitch"),
            Mode::Ionian,
            self.relation,
        )
        .expect("Ionian is diatonic");
        match HarmonicWalk::new(space, self.start) {
            Ok(walk) => self.walk = walk,
            Err(error) => {
                self.error = Some(error.to_string());
                self.stop();
                return;
            }
        }
        self.tm = TuringMachine::with_seed(seed);
        self.active_seed = seed;
        self.trace.clear();
        self.error = None;
        self.stop();
        self.last_update = None;
    }

    pub fn select(&mut self, start: usize, relation: DiatonicRelation) {
        if self.start != start || self.relation != relation {
            self.start = start;
            self.relation = relation;
            self.reset_with_seed(self.active_seed);
        }
    }

    pub fn full(&self) -> bool {
        self.trace.len() >= SESSION_LIMIT
    }

    pub fn effective_q(&self) -> f32 {
        if self.locked {
            return 0.;
        }
        let phase = TAU * (self.trace.len() % 32) as f64 / 32.;
        (self.q as f64 + if self.lfo { 0.125 * phase.sin() } else { 0. }).clamp(0., 1.) as f32
    }

    pub fn stop(&mut self) {
        self.running = false;
        self.deadline = None;
    }

    pub fn start(&mut self, now: f64) {
        if !self.full() && self.error.is_none() {
            self.running = true;
            self.deadline = Some(now + 15. / self.bpm);
            self.last_update = Some(now);
        }
    }

    pub fn reanchor(&mut self, now: f64) {
        self.deadline = self.running.then_some(now + 15. / self.bpm);
        self.last_update = Some(now);
    }

    pub fn update(&mut self, now: f64) -> bool {
        let gap = self
            .last_update
            .is_some_and(|last| now - last > 1. || now < last);
        self.last_update = Some(now);
        if !self.running {
            return false;
        }
        if gap {
            self.reanchor(now);
            return false;
        }
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            let changed = self.pulse();
            if self.running {
                self.reanchor(now);
            }
            return changed;
        }
        false
    }

    pub fn step(&mut self, now: f64) {
        self.pulse();
        self.reanchor(now);
    }

    fn pulse(&mut self) -> bool {
        if self.full() || self.error.is_some() {
            self.stop();
            return false;
        }
        let q = self.effective_q();
        self.tm.set_inversion_probability(q);
        if let Err(error) = self.tm.try_set_physical_length(self.length) {
            self.error = Some(error.to_string());
            self.stop();
            return false;
        }
        let outputs = self.tm.tick();
        let from = self.walk.current_index();
        let choices = self.walk.choices().to_vec();
        let reason = if !outputs.gate {
            Reason::GateHold
        } else if choices.is_empty() {
            Reason::NoChoices
        } else {
            Reason::Move
        };
        let to = if reason == Reason::Move {
            if self.relation == DiatonicRelation::OneClassApart {
                if outputs.dac_byte < 128 {
                    (from + 2) % 7
                } else {
                    (from + 5) % 7
                }
            } else {
                choices[usize::from(outputs.dac_byte) * choices.len() / 256]
            }
        } else {
            from
        };
        if reason == Reason::Move {
            if let Err(error) = self.walk.advance_to(to) {
                self.error = Some(error.to_string());
                self.stop();
                return false;
            }
        } else {
            self.walk.hold();
        }
        self.trace.push(Trace {
            pulse: self.trace.len() + 1,
            from,
            to,
            choices,
            outputs,
            reason,
        });
        if self.full() {
            self.stop();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pulses(m: &mut WalkPatch, count: usize) {
        for _ in 0..count {
            m.step(0.);
        }
    }

    #[test]
    fn default_fixture_and_restart_replay_real_outputs() {
        let mut m = WalkPatch::default();
        pulses(&mut m, 4);
        assert_eq!(
            m.trace
                .iter()
                .map(|t| t.outputs.dac_byte)
                .collect::<Vec<_>>(),
            [63, 127, 255, 254]
        );
        assert_eq!(
            m.trace.iter().map(|t| t.outputs.gate).collect::<Vec<_>>(),
            [true, true, true, false]
        );
        assert_eq!(m.walk.indices(), [1, 3, 5, 3, 3]);
        assert_eq!(m.trace[3].reason, Reason::GateHold);
        let mut pitches = m.walk.current().chord.pitch_classes_in_chord_order();
        pitches.sort();
        assert_eq!(pitches, [0, 4, 5, 9]);
        let trace = m.trace.clone();
        m.restart();
        assert_eq!(m.walk.indices(), [1]);
        pulses(&mut m, 4);
        assert_eq!(m.trace, trace);
    }

    #[test]
    fn relations_use_their_real_choices_and_distinguish_holds() {
        let mut m = WalkPatch::default();
        m.select(0, DiatonicRelation::Semitone);
        assert!(m.walk.choices().is_empty());
        m.step(0.);
        assert!(m.trace[0].outputs.gate);
        assert_eq!(m.trace[0].reason, Reason::NoChoices);
        assert_eq!(m.walk.indices(), [0, 0]);
        m.select(1, DiatonicRelation::RootFifth);
        m.step(0.);
        assert_eq!(m.trace[0].outputs.dac_byte, 63);
        assert_eq!(m.walk.indices(), [1, 4]);
        assert_eq!(m.trace[0].choices[0], 4);
    }

    #[test]
    fn seeds_and_locked_pattern() {
        let mut a = WalkPatch::default();
        let mut b = WalkPatch {
            seed: 99,
            ..WalkPatch::default()
        };
        b.restart();
        pulses(&mut a, 32);
        pulses(&mut b, 32);
        assert_ne!(a.trace, b.trace);
        a.length = 8;
        a.locked = true;
        a.restart();
        pulses(&mut a, 8);
        assert_eq!(
            a.trace
                .iter()
                .map(|t| t.outputs.dac_byte)
                .collect::<Vec<_>>(),
            [0x3f, 0x7e, 0xfc, 0xf9, 0xf3, 0xe7, 0xcf, 0x9f]
        );
        assert_eq!(&a.walk.indices()[1..], [3, 3, 3, 1, 6, 4, 2, 0]);
        assert_eq!(
            a.trace.iter().filter(|t| t.reason == Reason::Move).count(),
            6
        );
    }

    #[test]
    fn selection_preserves_active_seed_until_explicit_restart() {
        let mut m = WalkPatch::default();
        m.start(0.);
        m.step(0.);
        m.seed = 99;
        m.select(2, DiatonicRelation::Semitone);
        assert_eq!((m.seed, m.active_seed), (99, 42));
        assert!(!m.running && m.trace.is_empty());
        assert_eq!(m.walk.indices(), [2]);
        assert_eq!(m.walk.space().relation(), DiatonicRelation::Semitone);
        let mut original = TuringMachine::with_seed(42);
        m.step(0.);
        assert_eq!(m.trace[0].outputs, original.tick());

        m.restart();
        assert_eq!((m.seed, m.active_seed), (99, 99));
        assert!(m.trace.is_empty() && !m.running);
        assert_eq!(m.walk.indices(), [2]);
        let mut pending = TuringMachine::with_seed(99);
        m.step(0.);
        assert_eq!(m.trace[0].outputs, pending.tick());
    }

    #[test]
    fn lfo_and_parameter_edits_do_not_consume_ticks() {
        let mut m = WalkPatch::default();
        let mut engine = TuringMachine::with_seed(42);
        m.lfo = true;
        for (pulse, q) in [(0, 0.5), (8, 0.625), (16, 0.5), (24, 0.375)] {
            while m.trace.len() < pulse {
                m.step(0.);
            }
            assert!((m.effective_q() - q).abs() < 1e-6);
        }
        m.restart();
        m.locked = true;
        m.length = 8;
        m.q = 0.8;
        assert_eq!(m.effective_q(), 0.);
        engine.set_inversion_probability(0.);
        engine.try_set_physical_length(8).unwrap();
        m.step(0.);
        assert_eq!(m.trace[0].outputs, engine.tick());
        m.locked = false;
        m.lfo = false;
        engine.set_inversion_probability(0.8);
        m.step(0.);
        assert_eq!(m.trace[1].outputs, engine.tick());
    }

    #[test]
    fn clock_pause_manual_gap_bpm_and_restart() {
        let mut auto = WalkPatch::default();
        let mut manual = WalkPatch::default();
        auto.start(0.);
        assert!(!auto.update(0.12));
        assert!(auto.update(0.125));
        manual.step(0.);
        auto.step(0.2);
        manual.step(0.);
        assert!(!auto.update(0.21));
        assert!(!auto.update(2.));
        assert!(auto.update(2.125));
        manual.step(0.);
        auto.stop();
        assert!(!auto.update(2.5));
        auto.bpm = 240.;
        auto.start(3.);
        assert!(!auto.update(3.06));
        assert!(auto.update(3.0625));
        manual.step(0.);
        assert_eq!(auto.trace, manual.trace);
        auto.restart();
        assert!(!auto.running && auto.trace.is_empty());
        assert!(!auto.update(4.));
    }

    #[test]
    fn cap_prevents_engine_and_walk_mutation() {
        let mut m = WalkPatch::default();
        m.start(0.);
        pulses(&mut m, SESSION_LIMIT);
        assert!(m.full() && !m.running);
        let trace = m.trace.clone();
        let indices = m.walk.indices().to_vec();
        let bits = m.tm.register_bits();
        m.start(1.);
        m.step(2.);
        assert!(!m.update(3.));
        assert_eq!(m.trace, trace);
        assert_eq!(m.walk.indices(), indices);
        assert_eq!(m.tm.register_bits(), bits);
        m.restart();
        assert!(!m.full() && m.trace.is_empty());
    }
}
