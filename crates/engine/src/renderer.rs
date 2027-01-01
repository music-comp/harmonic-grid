//! Bounded, synchronous note ownership for adopted stable voice lanes.
//! A sink acknowledges each event separately. All timestamps are absolute samples.
use crate::VoiceSnapshot;

/// Gate duration in physical milliseconds, or until a pitch change/stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Duration {
    /// Sustain until superseded.
    #[default]
    Sustain,
    /// Release this lane's ownership after 1–10000 milliseconds.
    Millis(u16),
}

/// Renderer settings. Validate before use; channel is zero-based.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderConfig {
    /// MIDI-style channel 0–15.
    pub channel: u8,
    /// Attack velocity 1–127.
    pub velocity: u8,
    /// Physical duration from accepted onset.
    pub duration: Duration,
    /// Reattack an unchanged pitch on its own voice pulse.
    pub retrigger: bool,
    /// Gap before a requested attack, in milliseconds, 0–250.
    pub detached_ms: u16,
    /// Delay per stable lane, in milliseconds, 0–250.
    pub strum_ms: u16,
    /// Physical sample rate, 8000–384000 Hz.
    pub sample_rate: f64,
}
impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            channel: 0,
            velocity: 96,
            duration: Duration::Sustain,
            retrigger: false,
            detached_ms: 0,
            strum_ms: 0,
            sample_rate: 48_000.,
        }
    }
}
impl RenderConfig {
    /// Validate all settings before changing renderer state.
    /// # Errors
    /// Rejects out-of-range fields and nonfinite sample rates.
    pub fn validate(self) -> Result<(), RenderError> {
        if self.channel > 15
            || !(1..=127).contains(&self.velocity)
            || matches!(self.duration, Duration::Millis(n) if !(1..=10000).contains(&n))
            || self.detached_ms > 250
            || self.strum_ms > 250
            || !self.sample_rate.is_finite()
            || !(8000. ..=384000.).contains(&self.sample_rate)
        {
            Err(RenderError::Config)
        } else {
            Ok(())
        }
    }
    fn samples(self, ms: u16) -> u64 {
        // First causal sample. The epsilon only removes floating roundoff at an integer.
        (f64::from(ms) * self.sample_rate / 1000. - 1e-9)
            .ceil()
            .max(0.) as u64
    }
}

/// A channel and key jointly identify an externally owned note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteKey {
    /// Zero-based channel.
    pub channel: u8,
    /// MIDI key.
    pub key: u8,
}
/// Kind of accepted event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    /// Release an owned aggregate.
    Off,
    /// Attack an aggregate.
    On,
}
/// One synchronous output request. Off velocity is zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteEvent {
    /// Absolute sample within the epoch.
    pub sample: u64,
    /// Event type.
    pub kind: NoteKind,
    /// Aggregate identity.
    pub note: NoteKey,
    /// Attack velocity, or zero for release.
    pub velocity: u8,
}
/// Renderer output state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderStatus {
    /// No new attacks are generated.
    Stopped,
    /// Musical intents may generate attacks.
    Running,
    /// Output failed or a deadline overflowed. Cleanup and explicit recovery are required.
    Fault,
}
/// Typed failure. A sink rejection can follow partial successful output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderError {
    /// Invalid configuration.
    Config,
    /// An input pitch is outside 0–127.
    Key,
    /// Time went backwards or an input timestamp was repeated.
    Time,
    /// A deadline or generation could not be represented. Cleanup is required.
    Overflow,
    /// Explicit start/recovery is required.
    Stopped,
    /// Fault must be cleaned and explicitly recovered.
    Fault,
    /// A sink rejected an event. Accepted ownership is retained.
    Sink,
}
impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "renderer error: {self:?}")
    }
}
impl std::error::Error for RenderError {}

/// A lane's acknowledged ownership, including its independent expiry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnedLane {
    /// Accepted aggregate key.
    pub note: NoteKey,
    /// Absolute release deadline, or sustain.
    pub release: Option<u64>,
    /// Lane generation associated with this ownership.
    pub generation: u64,
}
/// An attack requested for a future sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingAttack {
    /// Requested onset sample.
    pub sample: u64,
    /// Key to attack.
    pub note: NoteKey,
    /// Requested velocity.
    pub velocity: u8,
    /// Lane generation.
    pub generation: u64,
    /// Physical duration captured when requested, in samples.
    pub duration: Option<u64>,
    /// Explicit reattack of an already owned aggregate.
    pub retrigger: bool,
}
/// Fixed-size inspection of accepted gates and pending work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderSnapshot {
    /// Output lifecycle.
    pub status: RenderStatus,
    /// Most recently adopted keys, independent of gate ownership.
    pub adopted: [u8; 4],
    /// Accepted lane ownership. Several lanes may share one aggregate.
    pub owned: [Option<OwnedLane>; 4],
    /// At most one future attack per lane.
    pub pending: [Option<PendingAttack>; 4],
    /// Earliest permitted next timestamp, if processing has started.
    pub cursor: Option<u64>,
}

#[derive(Debug)]
/// Pure timed renderer. Processing uses fixed arrays and a synchronous fallible sink.
pub struct NoteRenderer {
    config: RenderConfig,
    status: RenderStatus,
    adopted: [u8; 4],
    owned: [Option<OwnedLane>; 4],
    pending: [Option<PendingAttack>; 4],
    generations: [u64; 4],
    cursor: Option<u64>,
    last_input: Option<u64>,
}
impl Default for NoteRenderer {
    fn default() -> Self {
        Self::new(RenderConfig::default()).expect("valid defaults")
    }
}

fn keys(owners: &[Option<OwnedLane>; 4]) -> [Option<NoteKey>; 4] {
    let mut result = [None; 4];
    let mut n = 0;
    for owner in owners.iter().flatten() {
        if !result[..n].contains(&Some(owner.note)) {
            result[n] = Some(owner.note);
            n += 1;
        }
    }
    result.sort_unstable_by_key(|k| (k.is_none(), *k));
    result
}
fn event(sample: u64, kind: NoteKind, note: NoteKey, velocity: u8) -> NoteEvent {
    NoteEvent {
        sample,
        kind,
        note,
        velocity,
    }
}

impl NoteRenderer {
    /// Prepare a stopped renderer.
    /// # Errors
    /// Rejects invalid settings.
    pub fn new(config: RenderConfig) -> Result<Self, RenderError> {
        config.validate()?;
        Ok(Self {
            config,
            status: RenderStatus::Stopped,
            adopted: [0; 4],
            owned: [None; 4],
            pending: [None; 4],
            generations: [0; 4],
            cursor: None,
            last_input: None,
        })
    }
    /// Current settings.
    pub fn config(&self) -> RenderConfig {
        self.config
    }
    /// Read accepted ownership and pending work.
    pub fn snapshot(&self) -> RenderSnapshot {
        RenderSnapshot {
            status: self.status,
            adopted: self.adopted,
            owned: self.owned,
            pending: self.pending,
            cursor: self.cursor,
        }
    }
    fn time(&self, t: u64) -> Result<(), RenderError> {
        if self.cursor.is_some_and(|c| t < c) {
            Err(RenderError::Time)
        } else {
            Ok(())
        }
    }
    fn validate_input(&self, t: u64, voices: &VoiceSnapshot) -> Result<(), RenderError> {
        self.time(t)?;
        if voices
            .current
            .iter()
            .chain(voices.target.iter())
            .any(|&k| k > 127)
        {
            return Err(RenderError::Key);
        }
        if self.last_input.is_some_and(|last| t <= last) {
            return Err(RenderError::Time);
        }
        Ok(())
    }
    fn fault(&mut self) {
        self.status = RenderStatus::Fault;
        self.pending = [None; 4];
    }
    fn deadline(&self) -> Option<u64> {
        self.pending
            .iter()
            .flatten()
            .map(|p| p.sample)
            .chain(self.owned.iter().flatten().filter_map(|o| o.release))
            .min()
    }
    /// Start all adopted lanes, coalescing any simultaneous articulation at this timestamp.
    /// # Errors
    /// Rejects invalid input, a running/faulted state, overflow, or sink failure.
    pub fn start<E>(
        &mut self,
        t: u64,
        voices: &VoiceSnapshot,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        self.time(t)?;
        if self.status == RenderStatus::Fault {
            return Err(RenderError::Fault);
        }
        if self.status == RenderStatus::Running {
            return Err(RenderError::Time);
        }
        if voices
            .current
            .iter()
            .chain(voices.target.iter())
            .any(|&k| k > 127)
        {
            return Err(RenderError::Key);
        }
        self.status = RenderStatus::Running;
        self.last_input = None;
        self.input(t, voices, true, sink)
    }
    /// Consume a single collected musical timestamp after voicing adoption.
    /// # Errors
    /// Rejects invalid input, time, stopped/faulted state, overflow or sink failure.
    pub fn process<E>(
        &mut self,
        t: u64,
        voices: &VoiceSnapshot,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        if self.status == RenderStatus::Fault {
            return Err(RenderError::Fault);
        }
        if self.status != RenderStatus::Running {
            return Err(RenderError::Stopped);
        }
        self.input(t, voices, false, sink)
    }
    fn input<E>(
        &mut self,
        t: u64,
        voices: &VoiceSnapshot,
        initial: bool,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        self.validate_input(t, voices)?;
        // Preflight the largest possible new deadline before draining or mutating.
        let duration = match self.config.duration {
            Duration::Sustain => 0,
            Duration::Millis(ms) => self.config.samples(ms),
        };
        let max_delay = self.config.samples(self.config.detached_ms)
            + self.config.samples(3 * self.config.strum_ms)
            + duration;
        if t.checked_add(max_delay).is_none() || self.generations.contains(&u64::MAX) {
            self.fault();
            return Err(RenderError::Overflow);
        }
        self.drain(t, sink)?;
        self.at(t, Some((voices, initial)), sink)?;
        self.last_input = Some(t);
        self.cursor = Some(t);
        Ok(())
    }
    fn drain<E>(
        &mut self,
        end: u64,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        while let Some(t) = self.deadline().filter(|&t| t < end) {
            self.at(t, None, sink)?;
        }
        Ok(())
    }
    /// Emit scheduled events strictly before the end of a half-open block.
    /// Merge musical inputs with process at their timestamp before flushing past them.
    /// # Errors
    /// Rejects backward time, faults or a sink rejection.
    pub fn flush_before<E>(
        &mut self,
        end: u64,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        self.time(end)?;
        if self.status == RenderStatus::Fault {
            return Err(RenderError::Fault);
        }
        if self.status == RenderStatus::Running {
            self.drain(end, sink)?;
        }
        self.cursor = Some(end);
        Ok(())
    }
    fn at<E>(
        &mut self,
        t: u64,
        input: Option<(&VoiceSnapshot, bool)>,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        let mut owners = self.owned;
        let mut pending = self.pending;
        let mut generations = self.generations;
        let mut force = [None; 4];
        let mut attacks = [None; 4];
        if let Some((v, initial)) = input {
            for i in 0..4 {
                let changed = self.adopted[i] != v.current[i];
                let explicit = !initial
                    && (v.intent[1] || (!changed && v.intent[i + 2] && self.config.retrigger));
                if initial || changed || explicit {
                    generations[i] += 1;
                    let note = NoteKey {
                        channel: self.config.channel,
                        key: v.current[i],
                    };
                    let gap = if initial {
                        0
                    } else {
                        self.config.samples(self.config.detached_ms)
                    };
                    let sample = t + gap + self.config.samples(i as u16 * self.config.strum_ms);
                    let duration = match self.config.duration {
                        Duration::Sustain => None,
                        Duration::Millis(ms) => Some(self.config.samples(ms)),
                    };
                    pending[i] = Some(PendingAttack {
                        sample,
                        note,
                        velocity: self.config.velocity,
                        generation: generations[i],
                        duration,
                        retrigger: explicit,
                    });
                    // Retain a common key until reconciliation can transfer ownership.
                    if explicit || owners[i].is_some_and(|o| o.note != note) {
                        owners[i] = None;
                    }
                }
            }
            // One shared key starts at the earliest requested onset.
            for i in 0..4 {
                if let Some(p) = pending[i] {
                    let earliest = pending
                        .iter()
                        .flatten()
                        .filter(|q| q.note == p.note)
                        .map(|q| q.sample)
                        .min()
                        .unwrap_or(p.sample);
                    if let Some(q) = &mut pending[i] {
                        q.sample = earliest;
                    }
                }
            }
            self.adopted = v.current;
        }
        // A key already sounding can transfer immediately between stable lanes.
        // Strum delays new attacks only. Explicit reattacks still observe their
        // scheduled gap and must never take this common-tone path.
        for i in 0..4 {
            if let Some(p) = pending[i].filter(|p| !p.retrigger && p.sample > t)
                && self
                    .owned
                    .iter()
                    .flatten()
                    .any(|o| o.note == p.note && o.release.is_none_or(|release| release > t))
            {
                let release = match p.duration {
                    Some(d) => match t.checked_add(d) {
                        Some(r) => Some(r),
                        None => {
                            self.fault();
                            return Err(RenderError::Overflow);
                        }
                    },
                    None => None,
                };
                owners[i] = Some(OwnedLane {
                    note: p.note,
                    release,
                    generation: p.generation,
                });
                pending[i] = None;
            }
        }
        for owner in &mut owners {
            if owner.is_some_and(|o| o.release.is_some_and(|r| r <= t)) {
                *owner = None;
            }
        }
        for i in 0..4 {
            if let Some(p) = pending[i].filter(|p| p.sample <= t && p.generation == generations[i])
            {
                let release = match p.duration {
                    Some(d) => match t.checked_add(d) {
                        Some(r) => Some(r),
                        None => {
                            self.fault();
                            return Err(RenderError::Overflow);
                        }
                    },
                    None => None,
                };
                owners[i] = Some(OwnedLane {
                    note: p.note,
                    release,
                    generation: p.generation,
                });
                attacks[i] = Some((p.note, p.velocity));
                if p.retrigger {
                    force[i] = Some((p.note, p.velocity));
                }
                pending[i] = None;
            }
        }
        let old_keys = keys(&self.owned);
        let new_keys = keys(&owners);
        let forced = |key| force.iter().flatten().any(|(k, _)| *k == key);
        for key in old_keys.into_iter().flatten() {
            if !new_keys.contains(&Some(key)) || forced(key) {
                if sink(event(t, NoteKind::Off, key, 0)).is_err() {
                    self.cursor = Some(t);
                    self.fault();
                    return Err(RenderError::Sink);
                }
                for owner in &mut self.owned {
                    if owner.is_some_and(|o| o.note == key) {
                        *owner = None;
                    }
                }
            }
        }
        // Transfer surviving aggregate ownership without emitting redundant notes.
        let surviving = keys(&self.owned);
        self.owned = owners.map(|o| o.filter(|o| surviving.contains(&Some(o.note))));
        for key in new_keys.into_iter().flatten() {
            if !surviving.contains(&Some(key)) {
                let velocity = force
                    .iter()
                    .flatten()
                    .chain(attacks.iter().flatten())
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| *v)
                    .unwrap_or(self.config.velocity);
                if sink(event(t, NoteKind::On, key, velocity)).is_err() {
                    self.cursor = Some(t);
                    self.fault();
                    return Err(RenderError::Sink);
                }
                for i in 0..4 {
                    if owners[i].is_some_and(|o| o.note == key) {
                        self.owned[i] = owners[i];
                    }
                }
            }
        }
        self.pending = pending;
        self.generations = generations;
        Ok(())
    }
    /// Stop or panic at a timestamp, invalidating pending work and releasing accepted keys.
    /// Each owned aggregate is attempted once, even when another release fails.
    /// # Errors
    /// Rejects backward time or reports a sink failure while retaining failed keys.
    pub fn stop<E>(
        &mut self,
        t: u64,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        self.time(t)?;
        let was_fault = self.status == RenderStatus::Fault;
        self.pending = [None; 4];
        self.cursor = Some(t);
        self.last_input = None;
        let mut failed = false;
        for key in keys(&self.owned).into_iter().flatten() {
            if sink(event(t, NoteKind::Off, key, 0)).is_ok() {
                for o in &mut self.owned {
                    if o.is_some_and(|o| o.note == key) {
                        *o = None;
                    }
                }
            } else {
                failed = true;
            }
        }
        self.status = if failed || was_fault {
            RenderStatus::Fault
        } else {
            RenderStatus::Stopped
        };
        if failed {
            Err(RenderError::Sink)
        } else {
            Ok(())
        }
    }
    /// Panic has the same bounded cleanup behavior as stop.
    /// # Errors
    /// Reports time or sink failure.
    pub fn panic<E>(
        &mut self,
        t: u64,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        self.stop(t, sink)
    }
    /// Clear a fault only after all accepted keys have been released.
    /// # Errors
    /// Rejects recovery while ownership remains.
    pub fn recover(&mut self) -> Result<(), RenderError> {
        if self.owned.iter().any(Option::is_some) {
            return Err(RenderError::Fault);
        }
        if self.status == RenderStatus::Fault {
            self.status = RenderStatus::Stopped;
        }
        Ok(())
    }
    /// Reset the sample epoch after releasing accepted notes at the old timestamp.
    /// # Errors
    /// A failed cleanup retains ownership and does not reset the epoch.
    pub fn reset_epoch<E>(
        &mut self,
        t: u64,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        self.stop(t, sink)?;
        if self.status == RenderStatus::Fault {
            return Err(RenderError::Fault);
        }
        self.cursor = None;
        self.generations = [0; 4];
        Ok(())
    }
    /// Change settings. Channel/rate changes release old ownership before restarting.
    /// Scalar edits affect only future requests and preserve existing deadlines.
    /// # Errors
    /// Rejects invalid settings/time or failed cleanup/output.
    pub fn configure<E>(
        &mut self,
        t: u64,
        config: RenderConfig,
        voices: &VoiceSnapshot,
        sink: &mut impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), RenderError> {
        config.validate()?;
        self.time(t)?;
        if voices
            .current
            .iter()
            .chain(voices.target.iter())
            .any(|&k| k > 127)
        {
            return Err(RenderError::Key);
        }
        if self.status == RenderStatus::Fault {
            return Err(RenderError::Fault);
        }
        let change_owner =
            config.channel != self.config.channel || config.sample_rate != self.config.sample_rate;
        let running = self.status == RenderStatus::Running;
        if change_owner && running {
            self.drain(t, sink)?;
            self.stop(t, sink)?;
            self.config = config;
            self.start(t, voices, sink)?;
        } else {
            if running {
                self.drain(t, sink)?;
            }
            self.config = config;
            self.cursor = Some(t);
        }
        Ok(())
    }
}

/// Bounded observation sink. Overwriting observations never rejects output.
#[derive(Debug)]
pub struct EventLog {
    events: [Option<NoteEvent>; 64],
    total: u64,
}
impl Default for EventLog {
    fn default() -> Self {
        Self {
            events: [None; 64],
            total: 0,
        }
    }
}
impl EventLog {
    /// Accept an event into the observation ring.
    pub fn record(&mut self, event: NoteEvent) -> Result<(), std::convert::Infallible> {
        self.events[(self.total % 64) as usize] = Some(event);
        self.total = self.total.saturating_add(1);
        Ok(())
    }
    /// Number of events accepted, including overwritten observations.
    pub fn total(&self) -> u64 {
        self.total
    }
    /// Number of observations overwritten.
    pub fn dropped(&self) -> u64 {
        self.total.saturating_sub(64)
    }
    /// Read retained events oldest first.
    pub fn get(&self, index: usize) -> Option<NoteEvent> {
        let count = self.total.min(64);
        if index as u64 >= count {
            return None;
        }
        self.events[((self.total - count + index as u64) % 64) as usize]
    }
}

/// Sample-causal virtual sixteenth clock for the standalone silent preview.
#[derive(Debug, Clone)]
pub struct PreviewClock {
    rate: f64,
    exact: f64,
    last: Option<u64>,
}
impl Default for PreviewClock {
    fn default() -> Self {
        Self {
            rate: 48_000.,
            exact: 0.,
            last: None,
        }
    }
}
impl PreviewClock {
    /// Timestamp of the most recently issued subdivision.
    pub fn last(&self) -> Option<u64> {
        self.last
    }
    /// Reset the virtual epoch to sample zero.
    pub fn reset(&mut self) {
        self.exact = 0.;
        self.last = None;
    }
    /// Issue the next subdivision and advance by one sixteenth at the given tempo.
    /// # Errors
    /// Rejects invalid tempo or loss of exact integer sample representation.
    pub fn next_subdivision(&mut self, bpm: f64) -> Result<u64, RenderError> {
        if !bpm.is_finite() || !(30. ..=240.).contains(&bpm) {
            return Err(RenderError::Config);
        }
        let sample = (self.exact - 1e-9).ceil().max(0.);
        let next = self.exact + self.rate * 15. / bpm;
        if next > (1u64 << 53) as f64 {
            return Err(RenderError::Overflow);
        }
        self.exact = next;
        self.last = Some(sample as u64);
        Ok(sample as u64)
    }
}
