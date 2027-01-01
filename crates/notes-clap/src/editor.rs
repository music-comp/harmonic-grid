//! Notes editor. It owns presentation state only.
use crate::{bridge::Reader, params::NotesParams};
use harmonic_grid_engine::{Controls, Inspection};
use harmonic_grid_ui::{PerformanceCommand, PerformanceModel, PerformanceView};
use nice_plug::{
    context::gui::GuiContext,
    editor::{
        HostCallbacks, HostMethods, SpawnedEditor,
        dpi::{LogicalSize, NativeSize, Size},
    },
    prelude::*,
};
use nice_plug_egui::{
    EguiEditor, EguiEditorState, EguiNiceSettings, Frame, NiceEguiApp, RepaintNotifier, baseview,
    create_egui_editor,
};
use std::{error::Error, sync::Arc};

const SIZE: LogicalSize<u32> = LogicalSize::new(1120, 720);
struct FixedSize(Box<dyn HostCallbacks>);
impl HostCallbacks for FixedSize {
    fn request_resize(&mut self, size: Size, scale: f64) -> Result<(), Box<dyn Error>> {
        if size.to_logical::<u32>(scale) == SIZE {
            Ok(())
        } else {
            Err("The Notes editor has a fixed window size".into())
        }
    }
    fn destroyed(&mut self) {
        self.0.destroyed();
    }
}
pub struct FixedEditor(EguiEditor<NotesApp>);
impl Editor for FixedEditor {
    type Handle = <EguiEditor<NotesApp> as Editor>::Handle;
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
pub fn create(params: Arc<NotesParams>, reader: Reader) -> Option<FixedEditor> {
    create_egui_editor(
        EguiEditorState::from_size(SIZE, 1.),
        RepaintNotifier::new(),
        EguiNiceSettings::default(),
        NotesApp {
            params,
            reader,
            view: PerformanceView::default(),
            context: None,
            watermark: 0,
            sequence: None,
            latest: None,
            last_received: None,
            captured: false,
            frames: 0,
        },
    )
    .map(FixedEditor)
}
pub struct NotesApp {
    params: Arc<NotesParams>,
    reader: Reader,
    view: PerformanceView,
    context: Option<GuiContext>,
    watermark: u64,
    sequence: Option<u64>,
    latest: Option<Inspection>,
    last_received: Option<f64>,
    captured: bool,
    frames: u32,
}
struct Model<'a> {
    params: &'a NotesParams,
    context: &'a GuiContext,
    inspection: Option<&'a Inspection>,
    observation: (Option<u64>, u64),
}
impl PerformanceModel for Model<'_> {
    fn controls(&self) -> Controls {
        self.params.controls()
    }
    fn inspect(&self) -> Option<Inspection> {
        self.inspection.cloned()
    }
    fn hosted(&self) -> bool {
        true
    }
    fn observation(&self) -> Option<(Option<u64>, u64)> {
        Some(self.observation)
    }
    fn source_request(&self, slot: usize) -> [usize; 4] {
        let p = self.params.sources()[slot];
        [
            p.span.value() as usize,
            p.phase.value() as usize,
            p.hits.value() as usize,
            p.stage.value() as usize,
        ]
    }
    fn advance(&mut self, _: f64) {}
    fn tempo(&self) -> Option<f64> {
        self.inspection
            .and_then(|i| i.state.host)
            .and_then(|h| h.bpm)
    }
    fn command(&mut self, command: PerformanceCommand, _: f64) {
        let mut c = self.params.controls();
        let before = c;
        match command {
            PerformanceCommand::Set(before, value) => {
                self.params
                    .apply(&self.context.param_setter(), before, value);
                return;
            }
            PerformanceCommand::SourceFields(slot, before, after) => {
                self.params
                    .apply_source_fields(&self.context.param_setter(), slot, before, after);
                return;
            }
            PerformanceCommand::Start => c.arm = true,
            PerformanceCommand::Stop | PerformanceCommand::Panic | PerformanceCommand::Recover => {
                c.arm = false
            }
            PerformanceCommand::Restart => c.restart = !c.restart,
            PerformanceCommand::ResetSources => c.reset_sources = !c.reset_sources,
            PerformanceCommand::Step => return,
        }
        self.params.apply(&self.context.param_setter(), before, c);
    }
}
fn observation_fresh(last_received: Option<f64>, now: f64) -> bool {
    last_received.is_some_and(|t| now >= t && now - t < 1.)
}

impl NiceEguiApp for NotesApp {
    fn build(
        &mut self,
        ctx: egui::Context,
        context: GuiContext,
        _: &mut Frame,
    ) -> Result<(), baseview::HandlerError> {
        harmonic_grid_ui::Grid::configure(&ctx);
        if std::env::var_os("HARMONIC_GRID_NOTES_CAPTURE_PATCH").is_some() {
            self.view.open_rhythms();
        }
        self.context = Some(context);
        self.watermark = self.reader.open();
        self.latest = None;
        self.sequence = None;
        self.last_received = None;
        self.captured = false;
        self.frames = 0;
        Ok(())
    }
    fn editor_closed(&mut self) {
        self.context = None;
        self.latest = None;
        self.last_received = None;
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        let now = ui.input(|i| i.time);
        if let Some(published) = self.reader.latest(self.watermark) {
            self.watermark = published.sequence;
            self.sequence = Some(published.sequence);
            self.latest = Some(published.inspection);
            self.last_received = Some(now);
        }
        let fresh = observation_fresh(self.last_received, now);
        if !fresh {
            self.latest = None;
        }
        if let Some(context) = self.context.as_ref() {
            let mut model = Model {
                params: &self.params,
                context,
                inspection: self.latest.as_ref(),
                observation: (
                    if fresh { self.sequence } else { None },
                    self.reader.dropped(),
                ),
            };
            self.view.show(ui, &mut model);
        }
        // Optional own-window diagnostic, on the GUI thread only.
        if fresh && self.latest.as_ref().is_some_and(|i| i.state.running) {
            self.frames = self.frames.saturating_add(1);
        } else {
            self.frames = 0;
        }
        if !self.captured
            && self.frames >= 4
            && fresh
            && let Some(path) = std::env::var_os("HARMONIC_GRID_NOTES_CAPTURE")
        {
            self.captured = true;
            if let Err(error) = capture(frame, std::path::Path::new(&path)) {
                eprintln!("Notes framebuffer capture failed: {error}");
            }
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn capture(frame: &mut Frame, path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    use glow::HasContext;
    let context = frame
        .baseview_window()
        .gl_context()
        .ok_or("No native GL context")?;
    // SAFETY: called on the owning GUI thread after a rendered frame.
    unsafe {
        context.make_current()?;
    }
    let gl = frame.gl();
    let mut viewport = [0; 4];
    // SAFETY: the editor's native context is current.
    unsafe {
        gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport);
    }
    let (w, h) = (viewport[2], viewport[3]);
    if !(1..=4096).contains(&w) || !(1..=4096).contains(&h) {
        unsafe {
            context.make_not_current()?;
        }
        return Err("Invalid framebuffer size".into());
    }
    let (w, h) = (w as usize, h as usize);
    let mut pixels = vec![0u8; w * h * 4];
    // SAFETY: buffer matches the validated RGBA viewport dimensions.
    unsafe {
        let previous = gl.get_parameter_i32(glow::READ_BUFFER) as u32;
        gl.read_buffer(glow::FRONT);
        gl.read_pixels(
            0,
            0,
            w as i32,
            h as i32,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(Some(&mut pixels)),
        );
        gl.read_buffer(previous);
        context.make_not_current()?;
    }
    for y in 0..h / 2 {
        let (a, b) = pixels.split_at_mut((h - 1 - y) * w * 4);
        a[y * w * 4..(y + 1) * w * 4].swap_with_slice(&mut b[..w * 4]);
    }
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&pixels)?;
    Ok(())
}

#[cfg(test)]
mod freshness_tests {
    use super::observation_fresh;

    #[test]
    fn opening_and_expired_observations_are_unavailable() {
        assert!(!observation_fresh(None, 10.));
        assert!(observation_fresh(Some(10.), 10.5));
        assert!(!observation_fresh(Some(10.), 11.));
        assert!(!observation_fresh(None, 12.)); // reopen resets the receipt
        assert!(observation_fresh(Some(12.), 12.));
    }
}
