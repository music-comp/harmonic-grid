//! CLAP adapter for the interactive preview. All musical state is local to the editor.
use harmonic_grid_ui::Grid;
use nice_plug::prelude::*;
use nice_plug::{
    context::gui::GuiContext,
    editor::{
        HostCallbacks, HostMethods, SpawnedEditor,
        dpi::{LogicalSize, NativeSize, Size},
    },
};
use nice_plug_egui::{
    EguiEditor, EguiEditorState, EguiNiceSettings, Frame, NiceEguiApp, RepaintNotifier, baseview,
    create_egui_editor,
};
use std::{error::Error, sync::Arc};

const SIZE: LogicalSize<u32> = LogicalSize::new(1120, 720);

// AppKit can change the backing scale while a view is being attached. The
// logical size is unchanged, and Bitwig rejects resize requests before show.
struct FixedSize(Box<dyn HostCallbacks>);

impl HostCallbacks for FixedSize {
    fn request_resize(&mut self, size: Size, scale: f64) -> Result<(), Box<dyn Error>> {
        if size.to_logical::<u32>(scale) == SIZE {
            Ok(())
        } else {
            Err("The preview has a fixed window size".into())
        }
    }

    fn destroyed(&mut self) {
        self.0.destroyed();
    }
}

struct FixedEditor(EguiEditor<Preview>);

impl Editor for FixedEditor {
    type Handle = <EguiEditor<Preview> as Editor>::Handle;

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        wait_for_parent: bool,
        fallback_scale_factor: Option<f64>,
        gui_context: GuiContext,
        host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn Error>> {
        let host = host.map(|h| HostMethods {
            callbacks: Box::new(FixedSize(h.callbacks)),
            ..h
        });
        self.0.spawn(
            parent,
            wait_for_parent,
            fallback_scale_factor,
            gui_context,
            host,
        )
    }

    fn size(&self) -> NativeSize<u32> {
        self.0.size()
    }
}

struct Preview(Grid);

impl NiceEguiApp for Preview {
    fn build(
        &mut self,
        ctx: egui::Context,
        _: GuiContext,
        _: &mut Frame,
    ) -> Result<(), baseview::HandlerError> {
        Grid::configure(&ctx);
        Ok(())
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut Frame) {
        self.0.show(ui);
    }
}

#[derive(Default, Params)]
struct PreviewParams {}

#[derive(Default)]
struct HarmonicGrid {
    params: Arc<PreviewParams>,
}

impl Plugin for HarmonicGrid {
    const NAME: &'static str = "Harmonic Grid";
    const VENDOR: &'static str = "Music Comp";
    const URL: &'static str = "https://github.com/music-comp/harmonic-grid";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    type SysExMessage = ();
    type BackgroundTask = ();
    type Editor = FixedEditor;

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Self::Editor> {
        // The adapter owns one Grid per instance across editor close/reopen.
        create_egui_editor(
            EguiEditorState::from_size(SIZE, 1.),
            RepaintNotifier::new(),
            EguiNiceSettings::default(),
            Preview(Grid::embedded()),
        )
        .map(FixedEditor)
    }

    fn process(
        &mut self,
        _: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        _: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // nice-plug supplies an in-place buffer prefilled with the input.
        ProcessStatus::Normal
    }
}

impl ClapPlugin for HarmonicGrid {
    const CLAP_ID: &'static str = "org.music-comp.harmonic-grid.preview";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Interactive Harmonic Grid preview with stereo pass-through");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> =
        Some("https://github.com/music-comp/harmonic-grid/issues");
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Utility,
    ];
}

nice_export_clap!(HarmonicGrid);
