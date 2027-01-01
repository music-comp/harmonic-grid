mod canvas;
mod colour;
#[cfg(test)]
mod interactions;
mod patch;
mod performance;
mod renderer_view;
mod rhythm_view;
mod studies;
mod voice_view;
mod walk;
mod walk_view;
mod widget;

use canvas::{Canvas, SIZE};
use colour::*;
use egui::*;
pub use performance::{Command as PerformanceCommand, PerformanceModel};
pub use studies::Study;

/// Shared patch surface. Its controller supplies observations and commands.
#[derive(Default)]
pub struct PerformanceView {
    canvas: Canvas,
    layout: walk_view::WalkLayout,
    rhythm: rhythm_view::RhythmView,
    renderer: renderer_view::RendererView,
}

impl PerformanceView {
    /// Open the shared rhythm and voice monitor.
    pub fn open_rhythms(&mut self) {
        self.rhythm.open = true;
    }
    pub fn show(&mut self, ui: &mut Ui, model: &mut impl PerformanceModel) {
        Panel::top("performance toolbar").exact_size(46.).frame(Frame::NONE.fill(HEAD)).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(16.);
                ui.heading("Harmonic Grid");
                ui.toggle_value(&mut self.rhythm.open, "Rhythm patch");
                ui.toggle_value(&mut self.renderer.open, "Renderer");
                if ui.button("−").clicked() { self.canvas.zoom_at(Vec2::ZERO, self.canvas.zoom - 0.1); }
                if ui.button("+").clicked() { self.canvas.zoom_at(Vec2::ZERO, self.canvas.zoom + 0.1); }
                if ui.button("Centre").clicked() { self.layout.centre(&mut self.canvas); }
                if let Some((sequence, dropped)) = model.observation() {
                    ui.label(format!("Snapshot {} · lost {dropped}", sequence.map_or("Updating".into(), |s| s.to_string())));
                    if let Some(i)=model.inspect() {
                        let s=i.state;
                        ui.label(if s.preparing {"Preparing"} else if s.blocked {"Fault"} else if s.running {"Running"} else {"Idle"})
                            .on_hover_text(format!("Prepared starts: {}\nRefill pending: {}\nRetired owners: {}\nFault: {:?}\nSeed active / requested: {} / {}",
                                s.remaining,s.refill_pending,s.retired_backlog,s.fault,s.active_seed,s.pending_seed));
                    }
                }
            });
        });
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            let area = ui.max_rect();
            let paper = ui.interact(area, Id::new("performance paper"), Sense::drag());
            if paper.dragged() {
                self.canvas.pan += paper.drag_delta();
            }
            if let Some(mouse) = ui
                .input(|i| i.pointer.hover_pos())
                .filter(|p| area.contains(*p))
            {
                let scale = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta.y * 0.002).exp());
                if scale != 1. {
                    self.canvas
                        .zoom_at(mouse - area.center(), self.canvas.zoom * scale);
                }
            }
            self.layout.draw(
                model,
                ui,
                &mut self.canvas,
                Palette::default(),
                &mut self.rhythm.open,
            );
        });
        self.rhythm.show(ui.ctx(), model, &mut self.renderer.open);
        self.renderer.show(ui.ctx(), model);
    }
}
use widget::{PitchCircle, View};

#[derive(Default)]
pub struct Grid {
    embedded: bool,
    canvas: Canvas,
    other_canvas: Canvas,
    patch: patch::Patch,
    walk: walk::WalkPatch,
    walk_layout: walk_view::WalkLayout,
    rhythm_view: rhythm_view::RhythmView,
    renderer_view: renderer_view::RendererView,
    walk_canvas: Canvas,
    study: Study,
    module: PitchCircle,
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
    /// Open the Walk study's interactive rhythm patch.
    pub fn open_rhythms(&mut self) {
        self.select_study(Study::Walk);
        self.rhythm_view.open = true;
    }
    /// Open the silent note renderer controls and its rhythm/voice monitor.
    pub fn open_renderer(&mut self) {
        self.open_rhythms();
        self.renderer_view.open = true;
        self.walk.initialize();
    }
    pub fn standalone(study: Study) -> Self {
        Self {
            study,
            ..Self::default()
        }
    }

    pub fn embedded() -> Self {
        Self {
            embedded: true,
            ..Self::default()
        }
    }

    pub fn configure(ctx: &Context) {
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
    }

    fn select_study(&mut self, study: Study) {
        if study == self.study {
            return;
        }
        if self.study == Study::Walk {
            self.walk.stop();
            std::mem::swap(&mut self.canvas, &mut self.walk_canvas);
        }
        if study == Study::Palette || self.study == Study::Palette {
            std::mem::swap(&mut self.canvas, &mut self.other_canvas);
        }
        if study == Study::Walk {
            std::mem::swap(&mut self.canvas, &mut self.walk_canvas);
        }
        self.study = study;
    }

    fn toolbar(&mut self, ui: &mut Ui) {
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
        let start = (rect.center().x - 221.).min(rect.right() - 625.).max(44.);
        let compact = rect.width() < 840.;
        let switcher = Rect::from_min_size(
            pos2(start, y - 17.),
            vec2(if compact { 376. } else { 392. }, 34.),
        );
        p.rect_filled(switcher, 8., PAPER);
        let mut x = start + 3.;
        for ((study, width), key) in Study::ALL.into_iter().zip([90., 98., 68., 62., 62.]).zip([
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Num4,
            Key::Num5,
        ]) {
            let width = width * if compact { 0.94 } else { 1. };
            let tab = Rect::from_min_size(pos2(x, y - 14.), vec2(width, 28.));
            x += width + 2.;
            let hit = ui
                .interact(tab, Id::new(study.title()), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if (hit.clicked()
                || (!ui.ctx().egui_wants_keyboard_input()
                    && ui.input(|i| i.modifiers.is_none() && i.key_pressed(key))))
                && study != self.study
            {
                self.select_study(study);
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
        let button = |dx: f32, w: f32| {
            Rect::from_center_size(
                pos2(rect.right() - dx + if self.embedded { 52. } else { 0. }, y),
                vec2(w, 32.),
            )
        };
        let minus = tool(ui, button(232., 32.), "−", "Zoom out");
        let reset = tool(
            ui,
            button(184., 60.),
            &format!("{:.0}%", self.canvas.zoom * 100.),
            "Actual size",
        );
        let plus = tool(ui, button(136., 32.), "+", "Zoom in");
        let centre = tool(ui, button(88., 32.), "frame", "Centre view (Home)");
        if !self.embedded {
            let full = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
            p.vline(
                rect.right() - 61.,
                y - 10. ..=y + 10.,
                Stroke::new(1_f32, MAJOR),
            );
            if tool(ui, button(33., 34.), "full", "Toggle full screen (F)")
                || (!ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::F)))
            {
                ui.ctx()
                    .send_viewport_cmd(ViewportCommand::Fullscreen(!full));
            }
            if !ui.ctx().egui_wants_keyboard_input()
                && ui.input(|i| i.key_pressed(Key::Escape))
                && full
            {
                ui.ctx()
                    .send_viewport_cmd(ViewportCommand::Fullscreen(false));
            }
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
        if centre
            || (!ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Home)))
        {
            if self.study == Study::Walk {
                self.walk_layout.centre(&mut self.canvas);
            } else if self.study == Study::Palette {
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
        if self.study == Study::Walk {
            self.walk_layout.draw(
                &mut self.walk,
                ui,
                &mut self.canvas,
                self.module.palette,
                &mut self.rhythm_view.open,
            );
            return;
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
    pub fn show(&mut self, ui: &mut Ui) {
        Panel::top("bar")
            .exact_size(54.)
            .frame(Frame::NONE)
            .show(ui, |ui| self.toolbar(ui));
        let bar = Frame::NONE.fill(Color32::from_rgb(21, 25, 34));
        Panel::bottom("foot")
            .exact_size(34.)
            .frame(bar)
            .show(ui,|ui| {
                let y=ui.max_rect().center().y;
                let p=ui.painter();
                let message=if ui.max_rect().width()>760. && self.study == Study::Palette {
                    "Drag canvas to pan     /     Scroll to zoom     /     Drag module header to snap     /     Click pitches to toggle"
                } else if ui.max_rect().width()>760. {
                    "Drag canvas to pan     /     Scroll to zoom     /     Drag headers to snap     /     1–5 switch studies"
                } else {
                    "Drag to pan    /    Scroll to zoom    /    Drag header to snap"
                };
                p.text(pos2(20.,y),Align2::LEFT_CENTER,message,FontId::proportional(13.),SOFT);
                p.text(pos2(ui.max_rect().right()-20.,y),Align2::RIGHT_CENTER,"Visual preview",FontId::proportional(13.),SOFT);
            });
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.sheet(ui));
        if self.study == Study::Walk {
            self.rhythm_view
                .show(ui.ctx(), &mut self.walk, &mut self.renderer_view.open);
            self.renderer_view.show(ui.ctx(), &mut self.walk);
        }
    }
}
