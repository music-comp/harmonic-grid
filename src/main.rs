mod canvas;
mod colour;
#[cfg(test)]
mod interactions;
mod patch;
mod studies;
mod widget;

use canvas::{Canvas, SIZE};
use colour::*;
use eframe::egui::*;
use studies::Study;
use widget::{PitchCircle, View};

fn main() -> eframe::Result {
    let mut args = std::env::args_os().skip(1);
    let mut preview = None;
    let mut fullscreen = true;
    let mut study = Study::Recipe;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--preview") => preview = args.next(),
            Some("--windowed") => fullscreen = false,
            Some("--study") => {
                study = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("recipe") => Study::Recipe,
                    Some("neighbours") => Study::Neighbours,
                    Some("rhythm") => Study::Rhythm,
                    Some("palette") => Study::Palette,
                    _ => {
                        eprintln!("Choose --study recipe, neighbours, rhythm or palette");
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
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
            Ok(Box::new(Grid {
                enter_fullscreen: fullscreen,
                study,
                preview,
                ..Default::default()
            }))
        }),
    )
}

#[derive(Default)]
struct Grid {
    enter_fullscreen: bool,
    canvas: Canvas,
    other_canvas: Canvas,
    patch: patch::Patch,
    study: Study,
    module: PitchCircle,
    preview: Option<std::ffi::OsString>,
}

fn tool(ui: &mut Ui, rect: Rect, symbol: &str, tip: &str) -> bool {
    let r = ui
        .interact(rect, Id::new(tip), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    if r.hovered() || r.has_focus() {
        p.rect_filled(rect, 5., HEAD);
    }
    let c = rect.center();
    if symbol == "frame" || symbol == "full" {
        for x in [-1., 1.] {
            for y in [-1., 1.] {
                let a = c + vec2(x, y) * 8.;
                p.add(Shape::line(
                    vec![a - vec2(x * 5., 0.), a, a - vec2(0., y * 5.)],
                    Stroke::new(1.6_f32, INK),
                ));
            }
        }
        if symbol == "frame" {
            p.circle_stroke(c, 3.5, Stroke::new(1.5_f32, INK));
        }
    } else {
        p.text(
            c,
            Align2::CENTER_CENTER,
            symbol,
            if symbol.ends_with('%') {
                FontId::monospace(14.)
            } else {
                FontId::proportional(22.)
            },
            INK,
        );
    }
    r.on_hover_text(tip).clicked()
}

impl Grid {
    fn toolbar(&mut self, ui: &mut Ui, full: bool) {
        let p = ui.painter().clone();
        let rect = ui.max_rect();
        let y = rect.center().y;
        p.rect_filled(rect, 0., Color32::from_rgb(21, 25, 34));
        p.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1_f32, HEAD),
        );
        for (i, h) in [10., 18., 25., 16., 11.].into_iter().enumerate() {
            p.rect_filled(
                Rect::from_center_size(pos2(22. + i as f32 * 5., y), vec2(3.3, h)),
                2.,
                self.module.palette.colour(i * 2),
            );
        }
        if rect.width() >= 840. {
            p.text(
                pos2(56., y),
                Align2::LEFT_CENTER,
                "Harmonic Grid",
                FontId::proportional(19.),
                INK,
            );
        }
        let start = (rect.center().x - 181.).min(rect.right() - 625.);
        let switcher = Rect::from_min_size(pos2(start, y - 17.), vec2(362., 34.));
        p.rect_filled(switcher, 8., PAPER);
        let mut x = start + 3.;
        for ((study, width), key) in Study::ALL.into_iter().zip([98., 104., 77., 71.]).zip([
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Num4,
        ]) {
            let tab = Rect::from_min_size(pos2(x, y - 14.), vec2(width, 28.));
            x += width + 2.;
            let hit = ui
                .interact(tab, Id::new(study.title()), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if (hit.clicked() || ui.input(|i| i.modifiers.is_none() && i.key_pressed(key)))
                && study != self.study
            {
                if study == Study::Palette || self.study == Study::Palette {
                    std::mem::swap(&mut self.canvas, &mut self.other_canvas);
                }
                self.study = study;
                ui.ctx().request_repaint();
            }
            if self.study == study || hit.hovered() || hit.has_focus() {
                p.rect_filled(tab, 5., HEAD);
            }
            p.text(
                tab.center(),
                Align2::CENTER_CENTER,
                study.title(),
                FontId::proportional(13.),
                if self.study == study { INK } else { SOFT },
            );
        }
        let button =
            |dx: f32, w: f32| Rect::from_center_size(pos2(rect.right() - dx, y), vec2(w, 32.));
        let minus = tool(ui, button(232., 32.), "−", "Zoom out");
        let reset = tool(
            ui,
            button(184., 60.),
            &format!("{:.0}%", self.canvas.zoom * 100.),
            "Actual size",
        );
        let plus = tool(ui, button(136., 32.), "+", "Zoom in");
        let centre = tool(ui, button(88., 32.), "frame", "Centre view (Home)");
        p.vline(
            rect.right() - 61.,
            y - 10. ..=y + 10.,
            Stroke::new(1_f32, MAJOR),
        );
        if tool(ui, button(33., 34.), "full", "Toggle full screen (F)")
            || ui.input(|i| i.key_pressed(Key::F))
        {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Fullscreen(!full));
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) && full {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Fullscreen(false));
        }
        let zoom = self.canvas.zoom;
        if plus || minus || reset {
            self.canvas.zoom_at(
                Vec2::ZERO,
                if reset {
                    1.
                } else if plus {
                    zoom + 0.1
                } else {
                    zoom - 0.1
                },
            );
        }
        if centre || ui.input(|i| i.key_pressed(Key::Home)) {
            if self.study == Study::Palette {
                self.canvas.centre();
            } else {
                self.patch.centre(&mut self.canvas);
            }
        }
    }
    fn sheet(&mut self, ui: &mut Ui) {
        let p = ui.painter().clone();
        let area = ui.max_rect();
        let paper = ui.interact(area, Id::new("paper"), Sense::drag());
        if paper.dragged() {
            self.canvas.pan += paper.drag_delta();
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        if let Some(mouse) = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|x| area.contains(*x))
        {
            let scale = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta.y * 0.002).exp());
            if scale != 1. {
                self.canvas
                    .zoom_at(mouse - area.center(), self.canvas.zoom * scale);
            }
        }
        if self.study != Study::Palette {
            self.patch
                .draw(self.study, ui, &mut self.canvas, self.module.palette);
            return;
        }
        let z = self.canvas.zoom;
        let origin = self.canvas.paint(&p, area, SIZE) + self.canvas.snapped() * z;
        ui.interact(
            Rect::from_min_size(origin, SIZE * z),
            Id::new("module"),
            Sense::drag(),
        );
        let handle = self.module.draw(ui, &View { p: &p, origin, z });
        if handle.dragged() {
            self.canvas.drag_block(handle.drag_delta());
            ui.ctx().request_repaint();
        }
        if handle.drag_stopped() {
            self.canvas.block = self.canvas.snapped();
        }
    }
}

impl Grid {
    fn show(&mut self, ctx: &Context) {
        let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        TopBottomPanel::top("bar")
            .exact_height(54.)
            .frame(Frame::NONE)
            .show(ctx, |ui| self.toolbar(ui, full));
        let bar = Frame::NONE.fill(Color32::from_rgb(21, 25, 34));
        TopBottomPanel::bottom("foot")
            .exact_height(34.)
            .frame(bar)
            .show(ctx,|ui| {
                let y=ui.max_rect().center().y;
                let p=ui.painter();
                let message=if ui.max_rect().width()>760. && self.study == Study::Palette {
                    "Drag canvas to pan     /     Scroll to zoom     /     Drag module header to snap     /     Click pitches to toggle"
                } else if ui.max_rect().width()>760. {
                    "Drag canvas to pan     /     Scroll to zoom     /     Drag either header to snap     /     1–4 switch studies"
                } else {
                    "Drag to pan    /    Scroll to zoom    /    Drag header to snap"
                };
                p.text(pos2(20.,y),Align2::LEFT_CENTER,message,FontId::proportional(13.),SOFT);
                p.text(pos2(ui.max_rect().right()-20.,y),Align2::RIGHT_CENTER,"Visual preview",FontId::proportional(13.),SOFT);
            });
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| self.sheet(ui));
    }
}

impl eframe::App for Grid {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.show(ctx);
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
