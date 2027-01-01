//! Fixed requested controls and actual performance observations shared by editors and hosts.
use crate::{
    HarmonyConfig, HarmonyEvent, NoteEvent, RenderConfig, RenderSnapshot, Snapshot, SourceConfig,
    StepOutputs, VoiceSnapshot, VoicingMode, default_sources,
};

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
    pub duration_ms: u16,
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
            duration_ms: 250,
        }
    }
}
impl Controls {
    pub fn valid(self) -> bool {
        self.harmony.validate().is_ok()
            && self.sources.into_iter().all(|s| s.validate().is_ok())
            && self.render.validate().is_ok()
            && (1..=10000).contains(&self.duration_ms)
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
    pub choices: [usize; 7],
    pub choice_count: usize,
    pub history: [Option<HarmonyEvent>; 8],
    pub sources: [SourceConfig; 6],
    pub routes: [u8; 6],
    pub source_outputs: [Option<StepOutputs>; 6],
    pub classes: [[u8; 4]; 7],
    pub voices: VoiceSnapshot,
    pub render: RenderSnapshot,
    pub events: [Option<NoteEvent>; 8],
    pub event_total: u64,
    pub event_dropped: u64,
}
