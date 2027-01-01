//! Harmonic Grid Notes, a native CLAP note generator.
pub mod bridge;
pub mod controller;
mod editor;
pub mod factory;
pub mod params;
use bridge::{Publisher, Reader};
use controller::{Controller, HostTime};
use harmonic_grid_engine::NoteKind;
use nice_plug::{
    midi::{Channel, Key, VoiceID},
    prelude::*,
};
use params::NotesParams;
use std::sync::Arc;

struct Notes {
    params: Arc<NotesParams>,
    controller: Option<Controller>,
    publisher: Publisher,
    reader: Reader,
}
impl Default for Notes {
    fn default() -> Self {
        let (publisher, reader) = bridge::channel();
        Self {
            params: Arc::default(),
            controller: None,
            publisher,
            reader,
        }
    }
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
    type Editor = editor::FixedEditor;
    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }
    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Self::Editor> {
        editor::create(self.params.clone(), self.reader.clone())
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
        let Some((mut prepared, _)) =
            Controller::prepare_with(f64::from(config.sample_rate), self.params.controls(), true)
        else {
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
    fn deactivate(&mut self) {
        if let Some(c) = self.controller.as_mut() {
            c.deactivate();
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
            self.publisher.publish(c.inspect());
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
        self.params.pages(context);
    }
}
nice_export_clap!(Notes);
