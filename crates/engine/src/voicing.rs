//! Registered four-voice targets and independently adopted stable lanes.
use crate::PulseFrame;
use music_comp_mt::{
    harmony::{CommonPracticeSpace, HarmonicCatalogue},
    note::{Note, Pitch},
    voice_leading::minimal_movement,
};

/// Maximum prepared target states for one mode and register, allocated on the heap.
pub const VOICING_CAPACITY: usize = 256;
const MEMBERS: usize = 7;

/// Candidate constraints for a registered chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoicingMode {
    /// Ascending original tertian order, rooted at the lowest available root.
    RootPosition,
    /// Four distinct chord classes within twelve semitones.
    #[default]
    Close,
    /// Four distinct chord classes spanning thirteen through twenty-four semitones.
    Open,
}

/// A validated octave-aligned, inclusive two-octave window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register(u8);
impl Default for Register {
    fn default() -> Self {
        Self(48)
    }
}
impl Register {
    /// Select the lowest MIDI key, an octave boundary from 12 through 84.
    /// # Errors
    /// Rejects all other lower bounds.
    pub fn new(low: u8) -> Result<Self, VoicingError> {
        if (12..=84).contains(&low) && low.is_multiple_of(12) {
            Ok(Self(low))
        } else {
            Err(VoicingError::Register)
        }
    }
    /// Inclusive lower key.
    pub fn low(self) -> u8 {
        self.0
    }
    /// Inclusive upper key.
    pub fn high(self) -> u8 {
        self.0 + 24
    }
}

/// Recoverable preparation or frame validation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoicingError {
    /// Invalid register lower bound.
    Register,
    /// Catalogue index outside the seven members.
    Member,
    /// Frame does not agree with the current member or destination.
    Frame,
    /// Catalogue does not contain four distinct classes in tertian order.
    Catalogue,
    /// No candidate or insufficient bounded storage.
    Capacity,
    /// The assignment owner rejected the candidate.
    Assignment,
}
impl std::fmt::Display for VoicingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "voicing error: {self:?}")
    }
}
impl std::error::Error for VoicingError {}

#[derive(Debug)]
struct Target {
    member: usize,
    keys: [u8; 4],
    next: [usize; MEMBERS],
}

/// Immutable prepared transitions and starting targets for one mode and register.
/// Construction allocates and calls the music theory assignment owner.
#[derive(Debug)]
pub struct VoicingTable {
    mode: VoicingMode,
    register: Register,
    targets: Box<[Target]>,
    starts: [usize; MEMBERS],
}

fn note(key: u8) -> Note {
    Note::new(Pitch::from_u8(key % 12), key / 12 - 1)
}

fn choose(from: [u8; 4], candidates: &[(usize, [u8; 4])]) -> Result<usize, VoicingError> {
    let source = from.map(note);
    let mut best = None;
    for &(id, keys) in candidates {
        let result =
            minimal_movement(&source, &keys.map(note)).map_err(|_| VoicingError::Assignment)?;
        // Rank pairing of sorted registered keys preserves the stable source lanes.
        let assigned: [u8; 4] =
            std::array::from_fn(|i| result.movements[i].to.absolute_semitones() as u8);
        if assigned != keys {
            return Err(VoicingError::Assignment);
        }
        let moving = result.movements.iter().filter(|m| m.semitones != 0).count();
        let rank = (result.total_distance, moving, assigned);
        if best.as_ref().is_none_or(|(old, _)| rank < *old) {
            best = Some((rank, id));
        }
    }
    best.map(|(_, id)| id).ok_or(VoicingError::Capacity)
}

impl VoicingTable {
    /// Prepare all candidate transitions for the original seven catalogue members.
    /// # Errors
    /// Rejects malformed catalogues, empty/oversized tables and assignment failures.
    pub fn prepare(
        space: &CommonPracticeSpace,
        mode: VoicingMode,
        register: Register,
    ) -> Result<Self, VoicingError> {
        if space.members().len() != MEMBERS {
            return Err(VoicingError::Catalogue);
        }
        let mut targets = Vec::with_capacity(VOICING_CAPACITY);
        let mut candidates: [Vec<(usize, [u8; 4])>; MEMBERS] = std::array::from_fn(|_| Vec::new());
        let mut anchors = [[0; 4]; MEMBERS];
        for (member, chord) in space.members().iter().enumerate() {
            let pcs = chord.chord.pitch_classes_in_chord_order();
            let pcs: Vec<_> = pcs.into_iter().collect();
            if pcs.len() != 4 || (0..4).any(|i| pcs[..i].contains(&pcs[i])) {
                return Err(VoicingError::Catalogue);
            }
            let root = register.low() + (chord.root.as_u8() + 12 - register.low() % 12) % 12;
            let mut anchor = [root; 4];
            for i in 1..4 {
                anchor[i] = anchor[i - 1] + (pcs[i] + 12 - pcs[i - 1]) % 12;
            }
            if anchor[3] > register.high() {
                return Err(VoicingError::Catalogue);
            }
            anchors[member] = anchor;
            let mut add = |keys: [u8; 4]| -> Result<(), VoicingError> {
                if targets.len() == VOICING_CAPACITY {
                    return Err(VoicingError::Capacity);
                }
                let id = targets.len();
                targets.push(Target {
                    member,
                    keys,
                    next: [0; MEMBERS],
                });
                candidates[member].push((id, keys));
                Ok(())
            };
            if mode == VoicingMode::RootPosition {
                add(anchor)?;
            } else {
                for a in register.low()..=register.high() {
                    for b in a + 1..=register.high() {
                        for c in b + 1..=register.high() {
                            for d in c + 1..=register.high() {
                                let keys = [a, b, c, d];
                                let span = d - a;
                                let fits = match mode {
                                    VoicingMode::Close => span <= 12,
                                    VoicingMode::Open => span >= 13,
                                    VoicingMode::RootPosition => false,
                                };
                                if fits && pcs.iter().all(|pc| keys.iter().any(|k| k % 12 == *pc)) {
                                    add(keys)?;
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut starts = [0; MEMBERS];
        for member in 0..MEMBERS {
            starts[member] = choose(anchors[member], &candidates[member])?;
        }
        for target in &mut targets {
            for member in 0..MEMBERS {
                target.next[member] = choose(target.keys, &candidates[member])?;
            }
        }
        Ok(Self {
            mode,
            register,
            targets: targets.into_boxed_slice(),
            starts,
        })
    }
    /// Number of prepared registered targets.
    pub fn target_count(&self) -> usize {
        self.targets.len()
    }
}

/// Fixed-size view of the intended member and independently realised lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceSnapshot {
    /// Original catalogue member.
    pub member: usize,
    /// Registered target in stable voice order.
    pub target: [u8; 4],
    /// Currently realised keys in stable voice order.
    pub current: [u8; 4],
    /// Each lane differs from its latest target.
    pub waiting: [bool; 4],
    /// Candidate constraint.
    pub mode: VoicingMode,
    /// Inclusive register.
    pub register: Register,
    /// Last consumed subdivision, if any.
    pub subdivision: Option<u64>,
    /// Last destination pulses, in Destination::ALL order. These are intents only.
    pub intent: [bool; 6],
}

/// Bounded voice state. The table remains immutable during frame processing.
#[derive(Debug)]
pub struct Voicing {
    table: VoicingTable,
    target: usize,
    current: [u8; 4],
    subdivision: Option<u64>,
    intent: [bool; 6],
}
impl Voicing {
    /// Initialise from the selected original member.
    /// # Errors
    /// Rejects a member index outside the catalogue.
    pub fn new(table: VoicingTable, start: usize) -> Result<Self, VoicingError> {
        let target = *table.starts.get(start).ok_or(VoicingError::Member)?;
        let current = table.targets[target].keys;
        Ok(Self {
            table,
            target,
            current,
            subdivision: None,
            intent: [false; 6],
        })
    }
    /// Reset to an initial member without rebuilding the table.
    /// # Errors
    /// Rejects an invalid member before changing state.
    pub fn reset(&mut self, start: usize) -> Result<(), VoicingError> {
        let target = *self.table.starts.get(start).ok_or(VoicingError::Member)?;
        self.target = target;
        self.current = self.table.targets[target].keys;
        self.subdivision = None;
        self.intent = [false; 6];
        Ok(())
    }
    /// Apply harmony, then individual voice intents. Articulation remains an intent.
    /// # Errors
    /// Rejects forged or inconsistent member decisions before mutating any lane.
    pub fn consume(&mut self, frame: &PulseFrame) -> Result<(), VoicingError> {
        let member = self.table.targets[self.target].member;
        let next = match &frame.decision {
            Some(d) if d.from >= MEMBERS || d.to >= MEMBERS => return Err(VoicingError::Member),
            Some(d)
                if d.from != member
                    || !frame.destinations[0]
                    || d.subdivision != frame.subdivision =>
            {
                return Err(VoicingError::Frame);
            }
            None if frame.destinations[0] => return Err(VoicingError::Frame),
            Some(d) if d.to != member => self.table.targets[self.target].next[d.to],
            _ => self.target,
        };
        self.target = next;
        let keys = self.table.targets[next].keys;
        for (i, key) in keys.into_iter().enumerate() {
            if frame.destinations[i + 2] {
                self.current[i] = key;
            }
        }
        self.subdivision = Some(frame.subdivision);
        self.intent = frame.destinations;
        Ok(())
    }
    /// Read fixed-size state without allocation.
    pub fn snapshot(&self) -> VoiceSnapshot {
        let target = &self.table.targets[self.target];
        VoiceSnapshot {
            member: target.member,
            target: target.keys,
            current: self.current,
            waiting: std::array::from_fn(|i| self.current[i] != target.keys[i]),
            mode: self.table.mode,
            register: self.table.register,
            subdivision: self.subdivision,
            intent: self.intent,
        }
    }
}

#[cfg(test)]
#[path = "voicing_tests.rs"]
mod tests;
