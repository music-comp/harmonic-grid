use eframe::egui::*;
use harmonic_grid_ui::{Grid, Study};

struct Desktop {
    grid: Grid,
    enter_fullscreen: bool,
    preview: Option<std::ffi::OsString>,
}

fn main() -> eframe::Result {
    let mut args = std::env::args_os().skip(1);
    let mut preview = None;
    let mut fullscreen = true;
    let mut study = Study::Walk;
    let mut rhythms = false;
    let mut renderer = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--preview") => preview = args.next(),
            Some("--windowed") => fullscreen = false,
            Some("--rhythms") => rhythms = true,
            Some("--renderer") => renderer = true,
            Some("--study") => {
                study = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("recipe") => Study::Recipe,
                    Some("neighbours") => Study::Neighbours,
                    Some("rhythm") => Study::Rhythm,
                    Some("palette") => Study::Palette,
                    Some("walk") => Study::Walk,
                    _ => {
                        eprintln!("Choose --study recipe, neighbours, rhythm, palette or walk");
                        std::process::exit(2);
                    }
                }
            }
            _ => {}
        }
    }
    let options = eframe::NativeOptions {
        multisampling: 4,
        viewport: ViewportBuilder::default()
            .with_inner_size([1120., 720.])
            .with_min_inner_size([680., 490.]),
        ..Default::default()
    };
    eframe::run_native(
        "Harmonic Grid",
        options,
        Box::new(move |cc| {
            Grid::configure(&cc.egui_ctx);
            let mut grid = Grid::standalone(study);
            if renderer {
                grid.open_renderer();
            } else if rhythms {
                grid.open_rhythms();
            }
            Ok(Box::new(Desktop {
                enter_fullscreen: fullscreen,
                grid,
                preview,
            }))
        }),
    )
}

impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.grid.show(ui);
        let ctx = ui.ctx();
        // macOS needs a visible window before it can enter its own Space.
        if self.enter_fullscreen {
            if ctx.cumulative_frame_nr() >= 2 {
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
                self.enter_fullscreen = false;
            }
            ctx.request_repaint();
        }
        // Render only this app's own framebuffer for design comparisons.
        if let Some(path) = &self.preview {
            // Let the native full-screen transition and Retina scaling settle.
            if ctx.input(|i| i.time) < 2.0 || self.enter_fullscreen {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                return;
            }
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|event| match event {
                    Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                ctx.input(|i| {
                    eprintln!(
                        "Full screen {:?}, window {:?}, monitor {:?}",
                        i.viewport().fullscreen,
                        i.viewport().inner_rect,
                        i.viewport().monitor_size
                    )
                });
                if let Err(error) = save_preview(path, &image) {
                    eprintln!("Could not save {path:?}: {error}");
                    std::process::exit(1);
                }
                self.preview = None;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            }
        }
    }
}

fn save_preview(path: &std::ffi::OsStr, image: &ColorImage) -> Result<(), png::EncodingError> {
    let file = std::fs::File::create_new(path)?;
    let mut png = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.width() as u32,
        image.height() as u32,
    );
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    let bytes: Vec<_> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    let mut writer = png.write_header()?;
    writer.write_image_data(&bytes)?;
    writer.finish()
}
