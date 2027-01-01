//! Host parameters and their validated musical interpretation.
use crate::{controller::Controls, factory::relation};
use harmonic_grid_engine::{
    Duration, HarmonyConfig, LENGTHS, PulseKind, RenderConfig, SourceConfig, VoicingMode,
    default_sources,
};
use nice_plug::prelude::*;
use std::sync::Arc;

fn int(name: &str, value: i32, min: i32, max: i32) -> IntParam {
    IntParam::new(name, value, IntRange::Linear { min, max })
}
fn choice(name: &str, value: i32, labels: &'static [&'static str]) -> IntParam {
    int(name, value, 0, labels.len() as i32 - 1).with_value_to_string(Arc::new(move |n| {
        labels.get(n as usize).unwrap_or(&"Unknown").to_string()
    }))
}
fn length(name: &str, len: usize) -> IntParam {
    let index = LENGTHS.iter().position(|&n| n == len).unwrap_or(7) as i32;
    int(name, index, 0, 7).with_value_to_string(Arc::new(|n| {
        LENGTHS.get(n as usize).copied().unwrap_or(16).to_string()
    }))
}
fn probability(name: &str, q: f32) -> FloatParam {
    FloatParam::new(name, q, FloatRange::Linear { min: 0., max: 1. })
}
#[derive(Params)]
pub struct SourceParams {
    #[id = "kind"]
    pub kind: IntParam,
    #[id = "span"]
    pub span: IntParam,
    #[id = "phase"]
    pub phase: IntParam,
    #[id = "hits"]
    pub hits: IntParam,
    #[id = "stage"]
    pub stage: IntParam,
    #[id = "length"]
    pub length: IntParam,
    #[id = "q"]
    pub q: FloatParam,
    #[id = "seed"]
    pub seed: IntParam,
}
impl SourceParams {
    fn new(c: SourceConfig) -> Self {
        let (kind, span, phase, hits, stage) = match c.kind {
            PulseKind::Division { period, phase } => (0, period, phase, 0, 0),
            PulseKind::Euclidean {
                pulses,
                steps,
                rotation,
            } => (1, steps, rotation, pulses, 0),
            PulseKind::Turing { stage } => (2, 16, 0, 0, stage),
        };
        Self {
            kind: choice("Kind", kind, &["Division", "Euclidean", "Turing"]),
            span: int("Span", span as i32, 1, 64),
            phase: int("Phase / rotation (wrap)", phase as i32, 0, 63),
            hits: int("Hits (max span)", hits as i32, 0, 64),
            stage: int("Turing bit", stage as i32, 0, 6),
            length: length("TM length", c.length),
            q: probability("q", c.q),
            seed: int("Seed", c.seed as i32, 0, 65535),
        }
    }
    fn config(&self) -> SourceConfig {
        let span = self.span.value().clamp(1, 64) as usize;
        let phase = self.phase.value().clamp(0, 63) as usize % span;
        let kind = match self.kind.value() {
            1 => PulseKind::Euclidean {
                pulses: (self.hits.value().clamp(0, 64) as usize).min(span),
                steps: span,
                rotation: phase,
            },
            2 => PulseKind::Turing {
                stage: self.stage.value().clamp(0, 6) as usize,
            },
            _ => PulseKind::Division {
                period: span,
                phase,
            },
        };
        SourceConfig {
            kind,
            seed: self.seed.value().clamp(0, 65535) as u64,
            length: LENGTHS[self.length.value().clamp(0, 7) as usize],
            q: self.q.value().clamp(0., 1.),
        }
    }
    fn page(&self, p: &mut impl RemoteControlsPage) {
        p.add_param(&self.kind);
        p.add_param(&self.span);
        p.add_param(&self.phase);
        p.add_param(&self.hits);
        p.add_param(&self.stage);
        p.add_param(&self.length);
        p.add_param(&self.q);
        p.add_param(&self.seed);
    }
}
#[derive(Params)]
pub struct NotesParams {
    #[id = "armed"]
    pub arm: BoolParam,
    #[id = "bypass"]
    pub bypass: BoolParam,
    #[id = "harmony_route"]
    pub harmony: IntParam,
    #[id = "articulation_route"]
    pub articulation: IntParam,
    #[id = "voice_1_route"]
    pub v1: IntParam,
    #[id = "voice_2_route"]
    pub v2: IntParam,
    #[id = "voice_3_route"]
    pub v3: IntParam,
    #[id = "voice_4_route"]
    pub v4: IntParam,
    #[id = "restart"]
    pub restart: BoolParam,
    #[id = "seed"]
    pub seed: IntParam,
    #[id = "length"]
    pub length: IntParam,
    #[id = "q"]
    pub q: FloatParam,
    #[id = "lock"]
    pub lock: BoolParam,
    #[id = "lfo"]
    pub lfo: BoolParam,
    #[id = "start"]
    pub start: IntParam,
    #[id = "relation"]
    pub relation: IntParam,
    #[id = "mode"]
    pub mode: IntParam,
    #[id = "window"]
    pub window: IntParam,
    #[id = "reset_sources"]
    pub reset_sources: BoolParam,
    #[id = "channel"]
    pub channel: IntParam,
    #[id = "velocity"]
    pub velocity: IntParam,
    #[id = "sustain"]
    pub sustain: BoolParam,
    #[id = "duration"]
    pub duration: IntParam,
    #[id = "retrigger"]
    pub retrigger: BoolParam,
    #[id = "detached"]
    pub detached: IntParam,
    #[id = "strum"]
    pub strum: IntParam,
    #[nested(id_prefix = "source1", group = "Source 1")]
    pub source1: SourceParams,
    #[nested(id_prefix = "source2", group = "Source 2")]
    pub source2: SourceParams,
    #[nested(id_prefix = "source3", group = "Source 3")]
    pub source3: SourceParams,
    #[nested(id_prefix = "source4", group = "Source 4")]
    pub source4: SourceParams,
    #[nested(id_prefix = "source5", group = "Source 5")]
    pub source5: SourceParams,
    #[nested(id_prefix = "source6", group = "Source 6")]
    pub source6: SourceParams,
}
impl Default for NotesParams {
    fn default() -> Self {
        let c = default_sources();
        let route = |n, v| int(n, v, 0, 6);
        Self {
            arm: BoolParam::new("Arm", false),
            bypass: BoolParam::new("Bypass", false).make_bypass(),
            harmony: route("Harmony source", 1),
            articulation: route("Articulation source", 2),
            v1: route("Voice 1 source", 3),
            v2: route("Voice 2 source", 0),
            v3: route("Voice 3 source", 0),
            v4: route("Voice 4 source", 0),
            restart: BoolParam::new("Restart", false),
            seed: int("Seed", 42, 0, 65535),
            length: length("Length", 16),
            q: probability("q", 0.5),
            lock: BoolParam::new("Lock", false),
            lfo: BoolParam::new("LFO", false),
            start: int("Start member", 1, 0, 6),
            relation: choice(
                "Relation",
                0,
                &["One class apart", "Semitone", "Root fifth"],
            ),
            mode: choice("Voicing mode", 1, &["Root position", "Close", "Open"]),
            window: int("Window", 3, 0, 6),
            reset_sources: BoolParam::new("Reset sources", false),
            channel: int("Channel", 1, 1, 16),
            velocity: int("Velocity", 96, 1, 127),
            sustain: BoolParam::new("Sustain", true),
            duration: int("Duration ms", 250, 1, 10000),
            retrigger: BoolParam::new("Retrigger voice", false),
            detached: int("Detached ms", 0, 0, 250),
            strum: int("Strum ms", 0, 0, 250),
            source1: SourceParams::new(c[0]),
            source2: SourceParams::new(c[1]),
            source3: SourceParams::new(c[2]),
            source4: SourceParams::new(c[3]),
            source5: SourceParams::new(c[4]),
            source6: SourceParams::new(c[5]),
        }
    }
}
impl NotesParams {
    pub fn sources(&self) -> [&SourceParams; 6] {
        [
            &self.source1,
            &self.source2,
            &self.source3,
            &self.source4,
            &self.source5,
            &self.source6,
        ]
    }
    pub fn controls(&self) -> Controls {
        Controls {
            arm: self.arm.value(),
            bypass: self.bypass.value(),
            routes: [
                self.harmony.value(),
                self.articulation.value(),
                self.v1.value(),
                self.v2.value(),
                self.v3.value(),
                self.v4.value(),
            ]
            .map(|v| v.clamp(0, 6) as u8),
            harmony: HarmonyConfig {
                seed: self.seed.value().clamp(0, 65535) as u64,
                length: LENGTHS[self.length.value().clamp(0, 7) as usize],
                q: self.q.value().clamp(0., 1.),
                locked: self.lock.value(),
                lfo: self.lfo.value(),
                start: self.start.value().clamp(0, 6) as usize,
                relation: relation(self.relation.value().clamp(0, 2) as u8),
            },
            restart: self.restart.value(),
            reset_sources: self.reset_sources.value(),
            sources: self.sources().map(SourceParams::config),
            mode: match self.mode.value() {
                0 => VoicingMode::RootPosition,
                2 => VoicingMode::Open,
                _ => VoicingMode::Close,
            },
            window: self.window.value().clamp(0, 6) as u8,
            render: RenderConfig {
                channel: (self.channel.value().clamp(1, 16) - 1) as u8,
                velocity: self.velocity.value().clamp(1, 127) as u8,
                duration: if self.sustain.value() {
                    Duration::Sustain
                } else {
                    Duration::Millis(self.duration.value().clamp(1, 10000) as u16)
                },
                retrigger: self.retrigger.value(),
                detached_ms: self.detached.value().clamp(0, 250) as u16,
                strum_ms: self.strum.value().clamp(0, 250) as u16,
                ..RenderConfig::default()
            },
        }
    }
    pub fn pages(&self, context: &mut impl RemoteControlsContext) {
        context.add_section("Performance", |s| {
            s.add_page("Performance", |p| {
                p.add_param(&self.arm);
                p.add_param(&self.bypass);
                p.add_param(&self.harmony);
                p.add_param(&self.articulation);
                p.add_param(&self.v1);
                p.add_param(&self.v2);
                p.add_param(&self.v3);
                p.add_param(&self.v4);
            })
        });
        context.add_section("Walk", |s| {
            s.add_page("Walk", |p| {
                p.add_param(&self.restart);
                p.add_param(&self.seed);
                p.add_param(&self.length);
                p.add_param(&self.q);
                p.add_param(&self.lock);
                p.add_param(&self.lfo);
                p.add_param(&self.start);
                p.add_param(&self.relation);
            });
            s.add_page("Voicing", |p| {
                p.add_param(&self.mode);
                p.add_param(&self.window);
                p.add_param(&self.reset_sources);
            });
            s.add_page("Renderer", |p| {
                p.add_param(&self.channel);
                p.add_param(&self.velocity);
                p.add_param(&self.sustain);
                p.add_param(&self.duration);
                p.add_param(&self.retrigger);
                p.add_param(&self.detached);
                p.add_param(&self.strum);
            });
        });
        context.add_section("Sources", |s| {
            for (i, source) in self.sources().into_iter().enumerate() {
                s.add_page(format!("Source {}", i + 1), |p| source.page(p));
            }
        });
    }
}
