//! Controls and bounded event observations for the silent renderer preview.
use crate::{colour::*, walk::WalkPatch};
use egui::*;
use harmonic_grid_engine::{Duration as GateDuration, RenderStatus};

#[derive(Default)]
pub(crate) struct RendererView {
    pub open: bool,
    placement_frames: u8,
    #[cfg(test)]
    pub area: Option<Rect>,
}
impl RendererView {
    pub fn show(&mut self, ctx: &Context, patch: &mut WalkPatch) {
        if !self.open {
            self.placement_frames = 0;
            return;
        }
        let mut open = self.open;
        let pos = ctx.content_rect().right_top() + vec2(-435., 18.);
        let window = Window::new("Note renderer · silent preview")
            .id(Id::new("note renderer"))
            .open(&mut open)
            .default_pos(pos)
            .constrain(false)
            .default_height(445.)
            .resizable(false)
            .collapsible(false)
            .vscroll(true);
        let window = if self.placement_frames < 4 {
            self.placement_frames += 1;
            window.current_pos(pos)
        } else {
            window
        };
        window.show(ctx, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(408., 410.), Sense::hover());
            #[cfg(test)]
            {
                self.area = Some(area);
            }
            let r = |x, y, w, h| Rect::from_min_size(area.min + vec2(x, y), vec2(w, h));
            let p = ui.painter().clone();
            let label = |x, y, s: &str, c| {
                p.text(
                    area.min + vec2(x, y),
                    Align2::LEFT_CENTER,
                    s,
                    FontId::proportional(13.),
                    c,
                );
            };
            let state = patch.renderer.snapshot();
            label(
                8.,
                12.,
                &format!(
                    "Preview {:?} · sample {} · 48 kHz",
                    state.status,
                    patch.preview_time().map_or("—".into(), |n| n.to_string())
                ),
                INK,
            );
            if ui
                .put(r(8., 28., 100., 27.), Button::new("Start"))
                .clicked()
            {
                patch.start(ui.input(|i| i.time));
            }
            if ui
                .put(r(114., 28., 85., 27.), Button::new("Stop"))
                .clicked()
            {
                patch.stop();
            }
            if ui
                .put(r(205., 28., 85., 27.), Button::new("Panic"))
                .clicked()
            {
                patch.panic();
            }
            if ui
                .put(r(296., 28., 104., 27.), Button::new("Recover"))
                .clicked()
            {
                patch.recover_renderer();
            }
            let mut config = patch.renderer.config();
            label(8., 78., "Channel", SOFT);
            let mut channel = config.channel + 1;
            ui.put(
                r(72., 65., 72., 26.),
                DragValue::new(&mut channel).range(1..=16),
            );
            config.channel = channel - 1;
            label(180., 78., "Velocity", SOFT);
            ui.put(
                r(248., 65., 100., 26.),
                DragValue::new(&mut config.velocity).range(1..=127),
            );
            let mut sustain = config.duration == GateDuration::Sustain;
            ui.put(
                r(8., 102., 120., 27.),
                Checkbox::new(&mut sustain, "Sustain"),
            );
            let mut ms = match config.duration {
                GateDuration::Sustain => 250,
                GateDuration::Millis(n) => n,
            };
            label(145., 116., "Duration ms", SOFT);
            ui.put(
                r(240., 102., 108., 27.),
                DragValue::new(&mut ms).range(1..=10000),
            );
            config.duration = if sustain {
                GateDuration::Sustain
            } else {
                GateDuration::Millis(ms)
            };
            ui.put(
                r(8., 139., 190., 27.),
                Checkbox::new(&mut config.retrigger, "Retrigger voice"),
            );
            label(8., 186., "Detached ms", SOFT);
            ui.put(
                r(105., 173., 76., 26.),
                DragValue::new(&mut config.detached_ms).range(0..=250),
            );
            label(210., 186., "Strum ms", SOFT);
            ui.put(
                r(286., 173., 80., 26.),
                DragValue::new(&mut config.strum_ms).range(0..=250),
            );
            if config != patch.renderer.config() {
                patch.configure_renderer(config);
            }
            label(8., 215., "Rendered preview events · newest first", INK);
            let log = &patch.events;
            label(
                8.,
                236.,
                &format!("Accepted {} · overwritten {}", log.total(), log.dropped()),
                SOFT,
            );
            let retained = log.total().min(64) as usize;
            for row in 0..retained.min(7) {
                if let Some(e) = log.get(retained - 1 - row) {
                    label(
                        8.,
                        258. + row as f32 * 20.,
                        &format!(
                            "@{}  {:?}  ch{} key{} vel{}",
                            e.sample,
                            e.kind,
                            e.note.channel + 1,
                            e.note.key,
                            e.velocity
                        ),
                        INK,
                    );
                }
            }
            if state.status == RenderStatus::Fault || patch.render_error.is_some() {
                label(
                    8.,
                    402.,
                    &format!("Renderer error {:?}", patch.render_error),
                    Color32::from_rgb(255, 207, 101),
                );
            }
        });
        self.open = open;
    }
}
