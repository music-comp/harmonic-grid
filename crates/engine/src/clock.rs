//! Conversion from musical quarter beats to causal sample offsets.

/// Timing of a nonempty host block at constant tempo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockTime {
    /// Start position in quarter beats.
    pub start_quarter: f64,
    /// Quarter notes per minute.
    pub bpm: f64,
    /// Samples per second.
    pub sample_rate: f64,
    /// Number of samples in the block.
    pub frames: usize,
}

/// A sixteenth boundary and its causal offset within a block.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClockTick {
    /// Absolute sixteenth index.
    pub subdivision: u64,
    /// First sample at or after the boundary.
    pub frame: usize,
}

/// Rejection from block scheduling. Output is unchanged on error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockError {
    /// A timing field is nonfinite or outside its supported range.
    InvalidTime,
    /// The caller's output buffer cannot hold all ticks.
    Capacity { needed: usize },
}

impl std::fmt::Display for ClockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTime => f.write_str("invalid block time"),
            Self::Capacity { needed } => write!(f, "clock output requires {needed} entries"),
        }
    }
}
impl std::error::Error for ClockError {}

/// Schedule sixteenth boundaries in the half-open sample block.
///
/// # Errors
/// Rejects invalid time fields or insufficient output capacity before writing.
/// Starts must be within 0–1e9 beats, tempo 30–240 BPM, rate 8–384 kHz,
/// and block length 1–8192 samples.
pub fn schedule_block(time: BlockTime, out: &mut [ClockTick]) -> Result<usize, ClockError> {
    if !time.start_quarter.is_finite()
        || !(0.0..=1e9).contains(&time.start_quarter)
        || !time.bpm.is_finite()
        || !(30.0..=240.0).contains(&time.bpm)
        || !time.sample_rate.is_finite()
        || !(8000.0..=384000.0).contains(&time.sample_rate)
        || !(1..=8192).contains(&time.frames)
    {
        return Err(ClockError::InvalidTime);
    }
    let first = (time.start_quarter * 4.).floor() as u64;
    let samples_per_beat = 60. * time.sample_rate / time.bpm;
    let boundaries = || {
        (first..)
            .map(|subdivision| {
                let offset = ((subdivision as f64 / 4. - time.start_quarter) * samples_per_beat
                    - 1e-9)
                    .ceil();
                (subdivision, offset)
            })
            .take_while(|(_, offset)| *offset < time.frames as f64)
            .filter(|(_, offset)| *offset >= 0.)
    };
    let needed = boundaries().count();
    if needed > out.len() {
        return Err(ClockError::Capacity { needed });
    }
    for (slot, (subdivision, offset)) in out.iter_mut().zip(boundaries()) {
        *slot = ClockTick {
            subdivision,
            frame: offset as usize,
        };
    }
    Ok(needed)
}

/// Frame-driven visual clock. Long or backward gaps reanchor without catch-up.
#[derive(Debug, Default)]
pub struct VisualClock {
    running: bool,
    deadline: Option<f64>,
    last: Option<f64>,
}
impl VisualClock {
    /// Whether the visual clock is running.
    pub fn running(&self) -> bool {
        self.running
    }
    /// Start or resume at the next subdivision.
    pub fn start(&mut self, now: f64, bpm: f64) {
        if now.is_finite() && bpm.is_finite() && (30.0..=240.0).contains(&bpm) {
            self.running = true;
            self.reanchor(now, bpm);
        }
    }
    /// Pause the clock.
    pub fn stop(&mut self) {
        self.running = false;
        self.deadline = None;
    }
    /// Reanchor after manual steps or tempo changes.
    pub fn reanchor(&mut self, now: f64, bpm: f64) {
        if now.is_finite() && bpm.is_finite() && (30.0..=240.0).contains(&bpm) {
            self.deadline = self.running.then_some(now + 15. / bpm);
            self.last = Some(now);
        }
    }
    /// Return whether one subdivision is due, without replaying missed frames.
    pub fn due(&mut self, now: f64, bpm: f64) -> bool {
        if !now.is_finite() || !bpm.is_finite() || !(30.0..=240.0).contains(&bpm) {
            return false;
        }
        let gap = self.last.is_some_and(|last| now < last || now - last > 1.);
        self.last = Some(now);
        if !self.running {
            return false;
        }
        if gap {
            self.reanchor(now, bpm);
            return false;
        }
        if self.deadline.is_some_and(|d| now >= d) {
            self.reanchor(now, bpm);
            true
        } else {
            false
        }
    }
}
