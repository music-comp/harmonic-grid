//! Prepared, GUI-independent harmonic performance at sixteenth-note resolution.
//! Construction and configuration may allocate. Ticks and snapshots do not.
mod clock;
mod performance;
mod renderer;
pub use performance::{Controls, Fault, HostTime, Inspection, State};
pub use renderer::{
    Duration, EventLog, NoteEvent, NoteKey, NoteKind, NoteRenderer, OwnedLane, PendingAttack,
    PreviewClock, RenderConfig, RenderError, RenderSnapshot, RenderStatus,
};
mod voicing;
pub use clock::{BlockTime, ClockError, ClockTick, VisualClock, schedule_block};
use music_comp_mt::{
    harmony::{
        CommonPracticeSpace, DiatonicChord, DiatonicRelation, HarmonicCatalogue, HarmonicSpace,
    },
    scale::Mode,
};
pub use oxurack_mod_turingmachine::StepOutputs;
use oxurack_mod_turingmachine::TuringMachine;
use std::f64::consts::TAU;
pub use voicing::{
    Register, VOICING_CAPACITY, VoiceSnapshot, Voicing, VoicingError, VoicingMode, VoicingTable,
};

/// Number of independently configurable pulse sources and destinations.
pub const LANES: usize = 6;
/// Number of retained harmonic observations.
pub const HISTORY: usize = 256;

/// Invalid source, destination, or harmonic configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// Source index must be below six.
    Source,
    /// Voice index must be below four.
    Voice,
    /// A division or Euclidean pattern is outside its domain.
    Pattern,
    /// Turing stage must be below seven.
    Stage,
    /// Length must be a physical Mk2 length.
    Length,
    /// q must be finite and within zero through one.
    Probability,
    /// Start index must be below seven.
    Start,
}
impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid configuration: {self:?}")
    }
}
impl std::error::Error for ConfigError {}

/// Validated zero-based source socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceId(u8);
impl SourceId {
    /// Select one of six source sockets.
    /// # Errors
    /// Returns Source when index is at least six.
    pub fn new(index: usize) -> Result<Self, ConfigError> {
        if index < LANES {
            Ok(Self(index as u8))
        } else {
            Err(ConfigError::Source)
        }
    }
    /// Zero-based socket index.
    pub fn index(self) -> usize {
        usize::from(self.0)
    }
}

/// Destination sockets, with validated indexing at the routing boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    /// Advance harmonic decisions.
    Harmony,
    /// Reattack currently realised voices in a future renderer.
    Articulation,
    /// Adopt a voice target, indexed 0–3.
    Voice(usize),
}
impl Destination {
    /// All sockets in mask order.
    pub const ALL: [Self; LANES] = [
        Self::Harmony,
        Self::Articulation,
        Self::Voice(0),
        Self::Voice(1),
        Self::Voice(2),
        Self::Voice(3),
    ];
    /// Index in the destination mask.
    /// # Errors
    /// Returns Voice for a voice index outside 0–3.
    pub fn index(self) -> Result<usize, ConfigError> {
        match self {
            Self::Harmony => Ok(0),
            Self::Articulation => Ok(1),
            Self::Voice(n) if n < 4 => Ok(n + 2),
            _ => Err(ConfigError::Voice),
        }
    }
}

/// A pulse source evaluated against the common subdivision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PulseKind {
    /// Periodic pulse at phase modulo period.
    Division { period: usize, phase: usize },
    /// Euclidean distribution rotated forward by rotation.
    Euclidean {
        pulses: usize,
        steps: usize,
        rotation: usize,
    },
    /// Clock a private Turing machine and read bit 0 through 6.
    Turing { stage: usize },
}

/// Prepared source configuration. All fields are validated together on edit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceConfig {
    /// Pattern or Turing stage.
    pub kind: PulseKind,
    /// Private deterministic seed.
    pub seed: u64,
    /// Physical loop length.
    pub length: usize,
    /// Canonical inversion probability.
    pub q: f32,
}
/// Physical Mk2 lengths accepted by Oxurack.
pub const LENGTHS: [usize; 8] = [2, 3, 4, 5, 6, 8, 12, 16];

/// Evaluate the Euclidean rule at a step. Invalid configurations return false.
pub fn euclidean_hit(step: u64, pulses: usize, steps: usize, rotation: usize) -> bool {
    if !(1..=64).contains(&steps) || pulses > steps || rotation >= steps {
        return false;
    }
    let position = (step % steps as u64) as usize;
    ((position + steps - rotation) % steps) * pulses % steps < pulses
}

impl SourceConfig {
    /// Validate the pattern, physical length and probability.
    pub fn validate(self) -> Result<(), ConfigError> {
        match self.kind {
            PulseKind::Division { period, phase }
                if !(1..=64).contains(&period) || phase >= period =>
            {
                return Err(ConfigError::Pattern);
            }
            PulseKind::Euclidean {
                pulses,
                steps,
                rotation,
            } if !(1..=64).contains(&steps) || pulses > steps || rotation >= steps => {
                return Err(ConfigError::Pattern);
            }
            PulseKind::Turing { stage } if stage >= 7 => return Err(ConfigError::Stage),
            _ => {}
        }
        if !LENGTHS.contains(&self.length) {
            return Err(ConfigError::Length);
        }
        if !self.q.is_finite() || !(0.0..=1.0).contains(&self.q) {
            return Err(ConfigError::Probability);
        }
        Ok(())
    }
    fn prepare(self) -> TuringMachine {
        let mut tm = TuringMachine::with_seed(self.seed);
        tm.try_set_physical_length(self.length)
            .expect("validated physical length");
        tm.set_inversion_probability(self.q);
        tm
    }
}

/// A privately seeded source prepared outside real-time processing.
#[derive(Debug)]
pub struct PreparedSource {
    config: SourceConfig,
    machine: TuringMachine,
}
impl PreparedSource {
    /// Construct a fresh stream. This may allocate.
    pub fn prepare(config: SourceConfig) -> Result<Self, ConfigError> {
        config.validate()?;
        Ok(Self {
            config,
            machine: config.prepare(),
        })
    }
}

/// Default source bank, with independent seeds 43 through 48.
pub fn default_sources() -> [SourceConfig; LANES] {
    let kinds = [
        PulseKind::Division {
            period: 4,
            phase: 0,
        },
        PulseKind::Euclidean {
            pulses: 1,
            steps: 16,
            rotation: 9,
        },
        PulseKind::Division {
            period: 16,
            phase: 10,
        },
        PulseKind::Division {
            period: 1,
            phase: 0,
        },
        PulseKind::Euclidean {
            pulses: 5,
            steps: 16,
            rotation: 0,
        },
        PulseKind::Turing { stage: 0 },
    ];
    std::array::from_fn(|i| SourceConfig {
        kind: kinds[i],
        seed: 43 + i as u64,
        length: 8,
        q: 0.5,
    })
}

/// Harmonic decision settings. Changes to seed take effect on preparation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HarmonyConfig {
    /// Original catalogue index.
    pub start: usize,
    /// Graph relation.
    pub relation: DiatonicRelation,
    /// Independent harmonic decision seed.
    pub seed: u64,
    /// Physical length.
    pub length: usize,
    /// Base inversion probability.
    pub q: f32,
    /// Suppress inversion and LFO.
    pub locked: bool,
    /// Modulate q over 32 decisions.
    pub lfo: bool,
}
impl Default for HarmonyConfig {
    fn default() -> Self {
        Self {
            start: 1,
            relation: DiatonicRelation::OneClassApart,
            seed: 42,
            length: 16,
            q: 0.5,
            locked: false,
            lfo: false,
        }
    }
}
impl HarmonyConfig {
    /// Validate the starting member, physical length and probability.
    pub fn validate(self) -> Result<(), ConfigError> {
        if self.start >= 7 {
            return Err(ConfigError::Start);
        }
        SourceConfig {
            kind: PulseKind::Turing { stage: 0 },
            seed: self.seed,
            length: self.length,
            q: self.q,
        }
        .validate()
    }
}

/// Fixed-size ascending neighbour list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choices {
    indices: [usize; 7],
    len: usize,
}
impl Choices {
    /// Borrow the populated indices.
    pub fn as_slice(&self) -> &[usize] {
        &self.indices[..self.len]
    }
    fn from_slice(values: &[usize]) -> Self {
        let mut result = Self {
            indices: [0; 7],
            len: values.len(),
        };
        result.indices[..values.len()].copy_from_slice(values);
        result
    }
}

/// Result of a harmonic decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// A graph edge was traversed.
    Move,
    /// The Turing gate was low.
    GateHold,
    /// The current member had no adjacent choices.
    NoChoices,
}

/// One retained harmonic observation.
#[derive(Debug, Clone, PartialEq)]
pub struct HarmonyEvent {
    /// One-based decision number.
    pub sequence: u64,
    /// Absolute subdivision.
    pub subdivision: u64,
    /// Previous catalogue occurrence.
    pub from: usize,
    /// Resulting catalogue occurrence.
    pub to: usize,
    /// Choices before the decision.
    pub choices: Choices,
    /// Real Turing output.
    pub outputs: StepOutputs,
    /// Move or hold reason.
    pub reason: Reason,
}

/// Pulses and decision collected at one timestamp.
#[derive(Debug, Clone, PartialEq)]
pub struct PulseFrame {
    /// Absolute sixteenth index.
    pub subdivision: u64,
    /// Source pulses in socket order.
    pub sources: [bool; LANES],
    /// Coalesced destination pulses in Destination::ALL order.
    pub destinations: [bool; LANES],
    /// At most one harmonic decision.
    pub decision: Option<HarmonyEvent>,
}

/// Fixed-size observation of engine state.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// Starting catalogue index.
    pub start: usize,
    /// Current original member index.
    pub current: usize,
    /// Next subdivision to process.
    pub next_subdivision: u64,
    /// Total decisions since restart.
    pub decisions: u64,
    /// Number of observations overwritten.
    pub dropped: u64,
    /// First retained sequence, or one if empty.
    pub window_start: u64,
    /// Most recent frame.
    pub frame: Option<PulseFrame>,
    /// Most recent harmonic decision.
    pub last: Option<HarmonyEvent>,
}

/// Prepared performance owner. Ticks, queries and snapshots allocate nothing.
#[derive(Debug)]
pub struct Engine {
    harmony: HarmonyConfig,
    space: CommonPracticeSpace,
    current: usize,
    decision_tm: TuringMachine,
    configs: [SourceConfig; LANES],
    machines: [TuringMachine; LANES],
    source_outputs: [Option<StepOutputs>; LANES],
    routes: [Option<SourceId>; LANES],
    next: u64,
    decisions: u64,
    history: [Option<HarmonyEvent>; HISTORY],
    frame: Option<PulseFrame>,
}

impl Engine {
    /// Prepare the default bank and unpatched routes outside real-time processing.
    /// # Errors
    /// Returns a configuration error if the supplied harmony is invalid.
    pub fn prepare(harmony: HarmonyConfig) -> Result<Self, ConfigError> {
        harmony.validate()?;
        let space = CommonPracticeSpace::sevenths(
            "C".parse().expect("C pitch"),
            Mode::Ionian,
            harmony.relation,
        )
        .expect("Ionian mode");
        let configs = default_sources();
        let machines = configs.map(SourceConfig::prepare);
        let mut decision_tm = TuringMachine::with_seed(harmony.seed);
        decision_tm
            .try_set_physical_length(harmony.length)
            .expect("validated length");
        Ok(Self {
            harmony,
            space,
            current: harmony.start,
            decision_tm,
            configs,
            machines,
            source_outputs: std::array::from_fn(|_| None),
            routes: [None; LANES],
            next: 0,
            decisions: 0,
            history: std::array::from_fn(|_| None),
            frame: None,
        })
    }
    /// Original immutable catalogue.
    pub fn space(&self) -> &CommonPracticeSpace {
        &self.space
    }
    /// Current original member.
    pub fn current(&self) -> &DiatonicChord {
        &self.space.members()[self.current]
    }
    /// Current catalogue index.
    pub fn current_index(&self) -> usize {
        self.current
    }
    /// Current sorted adjacent indices.
    pub fn choices(&self) -> &[usize] {
        self.space
            .graph()
            .neighbors(self.current)
            .expect("validated index")
    }
    /// Harmonic configuration.
    pub fn harmony(&self) -> HarmonyConfig {
        self.harmony
    }
    /// Configuration for a source.
    pub fn source(&self, id: SourceId) -> SourceConfig {
        self.configs[id.index()]
    }
    /// Latest real Turing output for a source, if it has ticked since preparation.
    pub fn source_output(&self, id: SourceId) -> Option<&StepOutputs> {
        self.source_outputs[id.index()].as_ref()
    }
    /// Current assignment for a destination.
    /// # Errors
    /// Returns Voice for invalid voice indices.
    pub fn route(&self, dest: Destination) -> Result<Option<SourceId>, ConfigError> {
        Ok(self.routes[dest.index()?])
    }
    /// Connect or disconnect a destination without advancing any stream.
    /// # Errors
    /// Returns Voice for invalid voice indices.
    pub fn connect(
        &mut self,
        dest: Destination,
        source: Option<SourceId>,
    ) -> Result<(), ConfigError> {
        self.routes[dest.index()?] = source;
        Ok(())
    }
    /// Restore unpatched destinations without rewinding streams.
    pub fn reset_routes(&mut self) {
        self.routes = [None; LANES];
    }
    /// Prepare and replace only the selected source. This may allocate and free.
    /// # Errors
    /// Invalid settings leave every stream untouched.
    pub fn configure_source(
        &mut self,
        id: SourceId,
        config: SourceConfig,
    ) -> Result<(), ConfigError> {
        config.validate()?;
        let machine = config.prepare();
        self.configs[id.index()] = config;
        self.machines[id.index()] = machine;
        self.source_outputs[id.index()] = None;
        Ok(())
    }
    /// Change a source's live pattern and probability without resetting its stream.
    /// Validation precedes mutation. This operation allocates nothing.
    pub fn set_source_live(
        &mut self,
        id: SourceId,
        kind: PulseKind,
        length: usize,
        q: f32,
    ) -> Result<(), ConfigError> {
        let i = id.index();
        let config = SourceConfig {
            kind,
            length,
            q,
            ..self.configs[i]
        };
        config.validate()?;
        self.machines[i]
            .try_set_physical_length(length)
            .map_err(|_| ConfigError::Length)?;
        self.machines[i].set_inversion_probability(q);
        self.configs[i] = config;
        Ok(())
    }
    /// Install a prepared stream and return the previous owner for off-thread disposal.
    /// No source is dropped or advanced here.
    pub fn exchange_source(&mut self, id: SourceId, prepared: PreparedSource) -> PreparedSource {
        let i = id.index();
        self.source_outputs[i] = None;
        PreparedSource {
            config: std::mem::replace(&mut self.configs[i], prepared.config),
            machine: std::mem::replace(&mut self.machines[i], prepared.machine),
        }
    }
    /// Change live harmonic length and q/LFO without consuming a decision.
    /// # Errors
    /// Rejects invalid length or probability before mutation.
    pub fn set_parameters(
        &mut self,
        length: usize,
        q: f32,
        locked: bool,
        lfo: bool,
    ) -> Result<(), ConfigError> {
        let config = HarmonyConfig {
            length,
            q,
            locked,
            lfo,
            ..self.harmony
        };
        config.validate()?;
        self.harmony = config;
        self.decision_tm
            .try_set_physical_length(length)
            .expect("validated length");
        Ok(())
    }
    /// Reprepare all streams, clearing time and observations while retaining routes and source settings.
    /// # Errors
    /// Invalid harmony leaves the engine unchanged. This operation may allocate and free.
    pub fn restart(&mut self, harmony: HarmonyConfig) -> Result<(), ConfigError> {
        harmony.validate()?;
        let mut replacement = Self::prepare(harmony)?;
        replacement.routes = self.routes;
        replacement.configs = self.configs;
        replacement.machines = self.configs.map(SourceConfig::prepare);
        *self = replacement;
        Ok(())
    }
    /// Read a retained event in chronological order.
    pub fn event(&self, offset: usize) -> Option<&HarmonyEvent> {
        let retained = self.decisions.min(HISTORY as u64) as usize;
        if offset >= retained {
            return None;
        }
        let oldest = self.decisions - retained as u64;
        self.history[((oldest + offset as u64) % HISTORY as u64) as usize].as_ref()
    }
    /// Read the latest frame and observation counters without allocating.
    pub fn snapshot(&self) -> Snapshot {
        let retained = self.decisions.min(HISTORY as u64);
        Snapshot {
            start: self.harmony.start,
            current: self.current,
            next_subdivision: self.next,
            decisions: self.decisions,
            dropped: self.decisions - retained,
            window_start: self.decisions - retained + 1,
            frame: self.frame.clone(),
            last: retained
                .checked_sub(1)
                .and_then(|i| self.event(i as usize))
                .cloned(),
        }
    }
    /// Probability used for the next harmonic decision.
    pub fn effective_q(&self) -> f32 {
        if self.harmony.locked {
            return 0.;
        }
        let phase = TAU * (self.decisions % 32) as f64 / 32.;
        (f64::from(self.harmony.q)
            + if self.harmony.lfo {
                0.125 * phase.sin()
            } else {
                0.
            })
        .clamp(0., 1.) as f32
    }
    /// Process one subdivision. Subdivision zero sounds the initial target without a decision.
    pub fn tick_next(&mut self) -> PulseFrame {
        let t = self.next;
        let sources = std::array::from_fn(|i| {
            let config = self.configs[i];
            match config.kind {
                PulseKind::Division { period, phase } => t % period as u64 == phase as u64,
                PulseKind::Euclidean {
                    pulses,
                    steps,
                    rotation,
                } => euclidean_hit(t, pulses, steps, rotation),
                PulseKind::Turing { stage } => {
                    let output = self.machines[i].tick();
                    let pulse = output.pulses_mk2.stages[stage];
                    self.source_outputs[i] = Some(output);
                    pulse
                }
            }
        });
        let mut destinations =
            std::array::from_fn(|i| self.routes[i].is_some_and(|s| sources[s.index()]));
        if self.routes[0].is_none() {
            destinations[0] = t > 0 && t.is_multiple_of(4);
        }
        if t == 0 {
            destinations[0] = false;
        }
        for (i, route) in self.routes.iter().enumerate().skip(2) {
            if route.is_none() {
                destinations[i] = t == 0 || destinations[0];
            }
        }
        let decision = if destinations[0] {
            Some(self.decide(t))
        } else {
            None
        };
        let frame = PulseFrame {
            subdivision: t,
            sources,
            destinations,
            decision,
        };
        self.next = self.next.saturating_add(1);
        self.frame = Some(frame.clone());
        frame
    }
    fn decide(&mut self, subdivision: u64) -> HarmonyEvent {
        let q = self.effective_q();
        self.decision_tm.set_inversion_probability(q);
        let outputs = self.decision_tm.tick();
        let from = self.current;
        let choices = Choices::from_slice(self.choices());
        let reason = if !outputs.gate {
            Reason::GateHold
        } else if choices.len == 0 {
            Reason::NoChoices
        } else {
            Reason::Move
        };
        let to = if reason != Reason::Move {
            from
        } else if self.harmony.relation == DiatonicRelation::OneClassApart {
            let candidate = (from + if outputs.dac_byte < 128 { 2 } else { 5 }) % 7;
            assert!(
                choices.as_slice().contains(&candidate),
                "one-class graph has third edge"
            );
            candidate
        } else {
            choices.as_slice()[usize::from(outputs.dac_byte) * choices.len / 256]
        };
        self.current = to;
        self.decisions = self.decisions.saturating_add(1);
        let event = HarmonyEvent {
            sequence: self.decisions,
            subdivision,
            from,
            to,
            choices,
            outputs,
            reason,
        };
        self.history[((self.decisions - 1) % HISTORY as u64) as usize] = Some(event.clone());
        event
    }
}
