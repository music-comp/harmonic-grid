//! Harmonic Grid Notes, a native CLAP note generator.
pub mod controller;
use controller::{Controller, Controls, HostTime};
use harmonic_grid_engine::NoteKind;
use nice_plug::{
    midi::{Channel, Key, VoiceID},
    prelude::*,
};
use std::sync::Arc;

#[derive(Params)]
struct NotesParams {
    #[id = "armed"]
    arm: BoolParam,
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "harmony_route"]
    harmony: IntParam,
    #[id = "articulation_route"]
    articulation: IntParam,
    #[id = "voice_1_route"]
    v1: IntParam,
    #[id = "voice_2_route"]
    v2: IntParam,
    #[id = "voice_3_route"]
    v3: IntParam,
    #[id = "voice_4_route"]
    v4: IntParam,
}
impl Default for NotesParams {
    fn default() -> Self {
        let route = |name, value| IntParam::new(name, value, IntRange::Linear { min: 0, max: 6 });
        Self {
            arm: BoolParam::new("Arm", false),
            bypass: BoolParam::new("Bypass", false).make_bypass(),
            harmony: route("Harmony source", 1),
            articulation: route("Articulation source", 2),
            v1: route("Voice 1 source", 3),
            v2: route("Voice 2 source", 0),
            v3: route("Voice 3 source", 0),
            v4: route("Voice 4 source", 0),
        }
    }
}
impl NotesParams {
    fn controls(&self) -> Controls {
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
        }
    }
}
#[derive(Default)]
struct Notes {
    params: Arc<NotesParams>,
    controller: Option<Controller>,
}
impl Plugin for Notes {
    const NAME: &'static str = "Harmonic Grid Notes";
    const VENDOR: &'static str = "Music Comp";
    const URL: &'static str = "https://github.com/music-comp/harmonic-grid";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[];
    const MIDI_OUTPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();
    type Editor = ();
    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }
    fn activate(
        &mut self,
        _: &AudioIOLayout,
        config: &BufferConfig,
        _: &mut impl ActivateContext<Self>,
    ) -> bool {
        if config.max_buffer_size == 0 || config.max_buffer_size > 8192 {
            return false;
        }
        let Some(mut prepared) = Controller::prepare(f64::from(config.sample_rate)) else {
            return false;
        };
        if let Some(old) = self.controller.as_mut() {
            prepared.inherit_output(old);
        }
        self.controller = Some(prepared);
        true
    }
    fn reset(&mut self) {
        if let Some(c) = self.controller.as_mut() {
            c.reset();
        }
    }
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let t = context.transport();
        let host = HostTime {
            playing: t.playing,
            beat: t.pos_beats,
            seconds: t.pos_seconds,
            bpm: t.tempo,
            frames: buffer.samples(),
        };
        if let Some(c) = self.controller.as_mut() {
            c.process(host, self.params.controls(), &mut |timing, e| {
                let event = match e.kind {
                    NoteKind::On => NoteEvent::NoteOn {
                        timing,
                        voice_id: VoiceID::Wildcard,
                        channel: Channel::Number(e.note.channel),
                        key: Key::Number(e.note.key),
                        velocity: f32::from(e.velocity) / 127.,
                    },
                    NoteKind::Off => NoteEvent::NoteOff {
                        timing,
                        voice_id: VoiceID::Wildcard,
                        channel: Channel::Number(e.note.channel),
                        key: Key::Number(e.note.key),
                        velocity: 0.,
                    },
                };
                context.try_send_event(event).map_err(|_| ())
            });
        }
        ProcessStatus::KeepAlive
    }
}
impl ClapPlugin for Notes {
    const CLAP_ID: &'static str = "org.music-comp.harmonic-grid.notes";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Generative harmonic note performance");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::NoteEffect, ClapFeature::Utility];
    fn remote_controls(&self, context: &mut impl RemoteControlsContext) {
        context.add_section("Performance", |section| {
            section.add_page("Performance", |page| {
                page.add_param(&self.params.arm);
                page.add_param(&self.params.bypass);
                page.add_param(&self.params.harmony);
                page.add_param(&self.params.articulation);
                page.add_param(&self.params.v1);
                page.add_param(&self.params.v2);
                page.add_param(&self.params.v3);
                page.add_param(&self.params.v4);
            })
        });
    }
}
nice_export_clap!(Notes);
