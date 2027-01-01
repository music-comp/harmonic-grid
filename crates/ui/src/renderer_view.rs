//! Shared renderer controls and accepted event observations.
use crate::{
    colour::*,
    performance::{Command, PerformanceModel},
};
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
    pub fn show(&mut self, ctx: &Context, patch: &mut impl PerformanceModel) {
        if !self.open {
            self.placement_frames = 0;
            return;
        }
        let mut open = self.open;
        let pos = ctx.content_rect().right_top() + vec2(-435., 18.);
        let window = Window::new("Note renderer")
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
            let inspection = patch.inspect();
            let status = inspection.as_ref().map(|i| i.render.status);
            label(8., 12., &format!("Accepted gates · {:?}", status), INK);
            for (x, w, name, command) in [
                (
                    8.,
                    100.,
                    if patch.hosted() { "Arm" } else { "Start" },
                    Command::Start,
                ),
                (
                    114.,
                    85.,
                    if patch.hosted() { "Disarm" } else { "Stop" },
                    Command::Stop,
                ),
                (205., 85., "Panic", Command::Panic),
                (296., 104., "Recover", Command::Recover),
            ] {
                if ui.put(r(x, 28., w, 27.), Button::new(name)).clicked() {
                    patch.command(command, ui.input(|i| i.time));
                }
            }
            let mut c = patch.controls();
            let before = c;
            label(8., 78., "Channel", SOFT);
            let mut channel = c.render.channel + 1;
            ui.put(
                r(72., 65., 72., 26.),
                DragValue::new(&mut channel).range(1..=16),
            );
            c.render.channel = channel.saturating_sub(1);
            label(180., 78., "Velocity", SOFT);
            ui.put(
                r(248., 65., 100., 26.),
                DragValue::new(&mut c.render.velocity).range(1..=127),
            );
            let mut sustain = c.render.duration == GateDuration::Sustain;
            ui.put(
                r(8., 102., 120., 27.),
                Checkbox::new(&mut sustain, "Sustain"),
            );
            label(145., 116., "Duration ms", SOFT);
            ui.put(
                r(240., 102., 108., 27.),
                DragValue::new(&mut c.duration_ms).range(1..=10000),
            );
            c.render.duration = if sustain {
                GateDuration::Sustain
            } else {
                GateDuration::Millis(c.duration_ms)
            };
            ui.put(
                r(8., 139., 190., 27.),
                Checkbox::new(&mut c.render.retrigger, "Retrigger voice"),
            );
            label(8., 186., "Detached ms", SOFT);
            ui.put(
                r(105., 173., 76., 26.),
                DragValue::new(&mut c.render.detached_ms).range(0..=250),
            );
            label(210., 186., "Strum ms", SOFT);
            ui.put(
                r(286., 173., 80., 26.),
                DragValue::new(&mut c.render.strum_ms).range(0..=250),
            );
            let old = before;
            if c.render != old.render || c.duration_ms != old.duration_ms {
                patch.command(Command::Set(before, c), 0.);
            }
            label(8., 215., "Accepted events · newest first", INK);
            if let Some(i) = inspection {
                label(
                    8.,
                    236.,
                    &format!(
                        "Accepted {} · overwritten {}",
                        i.event_total, i.event_dropped
                    ),
                    SOFT,
                );
                for (row, e) in i.events.into_iter().flatten().take(7).enumerate() {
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
                if status == Some(RenderStatus::Fault) || i.state.blocked {
                    label(
                        8.,
                        402.,
                        &format!("Fault {:?}", i.state.fault),
                        Color32::YELLOW,
                    );
                }
            } else {
                label(8., 236., "Updating performance…", SOFT);
            }
        });
        self.open = open;
    }
}
