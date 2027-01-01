use crate::{canvas::SIZE, colour::*, studies::NAMES};
use eframe::egui::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct PitchCircle {
    pub palette: Palette,
    pub active: [bool; 12],
}

impl Default for PitchCircle {
    fn default() -> Self {
        Self {
            palette: Palette::default(),
            active: std::array::from_fn(|i| matches!(i, 0 | 4 | 7 | 11)),
        }
    }
}

pub struct View<'a> {
    pub p: &'a Painter,
    pub origin: Pos2,
    pub z: f32,
}

impl View<'_> {
    pub(crate) fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.z
    }
    pub(crate) fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), vec2(w, h) * self.z)
    }
    pub(crate) fn label(&self, x: f32, y: f32, text: &str, size: f32, col: Color32) {
        self.p.text(
            self.at(x, y),
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(size * self.z),
            col,
        );
    }
}

// Draw the accidental at the label's optical centre, independently of font coverage.
pub(crate) fn note_name(p: &Painter, centre: Pos2, name: &str, z: f32) {
    let sharp = name.ends_with('#');
    p.text(
        centre - vec2(if sharp { 4.5 * z } else { 0. }, 0.),
        Align2::CENTER_CENTER,
        name.trim_end_matches('#'),
        FontId::proportional(16. * z),
        PAPER,
    );
    if sharp {
        let c = centre + vec2(6. * z, -z);
        for s in [-1., 1.] {
            let vertical = c + vec2(1.6 * s, -0.5 * s) * z;
            let cross = c + vec2(0., 2.35 * s) * z;
            p.line_segment(
                [vertical - vec2(0., 5.7) * z, vertical + vec2(0., 5.7) * z],
                Stroke::new(1.05 * z, PAPER),
            );
            p.line_segment(
                [cross - vec2(3.4, -1.2) * z, cross + vec2(3.4, -1.2) * z],
                Stroke::new(1.65 * z, PAPER),
            );
        }
    }
}

pub(crate) fn ring(
    p: &Painter,
    centre: Pos2,
    radii: [f32; 2],
    index: usize,
    count: usize,
    colour: Color32,
) {
    let mut mesh = Mesh::default();
    let arc = TAU / count as f32;
    let mid = index as f32 * arc - FRAC_PI_2;
    for i in 0..=20 {
        let a = mid + (i as f32 / 20. - 0.5) * (arc - 0.026);
        for radius in radii {
            mesh.colored_vertex(centre + Vec2::angled(a) * radius, colour);
        }
        if i > 0 {
            let n = i * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n, n - 1, n + 1);
        }
    }
    p.add(mesh);
}

impl PitchCircle {
    pub fn draw(&mut self, ui: &mut Ui, v: &View<'_>) -> Response {
        let z = v.z;
        let p = v.p;
        let body = Rect::from_min_size(v.origin, SIZE * z);
        let r = (10. * z) as u8;
        for s in 1..=10 {
            p.rect_filled(
                body.expand(s as f32).translate(vec2(0., 5.)),
                r + s,
                Color32::from_black_alpha(8),
            );
        }
        p.rect_filled(body, r, PANEL);
        p.rect_filled(
            v.rect(0., 0., 640., 48.),
            CornerRadius {
                nw: r,
                ne: r,
                ..Default::default()
            },
            HEAD,
        );
        let drag = ui
            .interact(v.rect(0., 0., 535., 48.), Id::new("handle"), Sense::drag())
            .on_hover_and_drag_cursor(CursorIcon::Grab);
        for x in [18., 23.] {
            for y in [19., 24., 29.] {
                p.circle_filled(v.at(x, y), 1.25 * z, SOFT);
            }
        }
        v.label(40., 24., "Pitch circle", 18., INK);
        self.colour_controls(ui, v);
        self.wheel(ui, v);
        let count = self.active.iter().filter(|a| **a).count();
        p.text(
            v.at(516., 24.),
            Align2::RIGHT_CENTER,
            format!("{count} of 12 selected"),
            FontId::proportional(13. * z),
            SOFT,
        );
        let reset = ui
            .interact(v.rect(539., 9., 86., 30.), Id::new("reset"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if reset.clicked() {
            *self = Self::default();
        }
        p.rect(
            reset.rect,
            5.,
            if reset.hovered() { HEAD } else { PANEL },
            Stroke::new(
                1_f32,
                if reset.has_focus() || reset.hovered() {
                    INK
                } else {
                    BORDER
                },
            ),
            StrokeKind::Inside,
        );
        let c = v.at(559., 24.);
        let points = (0..=28)
            .map(|i| c + Vec2::angled(-2.7 + i as f32 * 0.19) * 6. * z)
            .collect();
        p.add(Shape::line(points, Stroke::new(1.5 * z, INK)));
        p.add(Shape::line(
            vec![
                c + vec2(-6., -7.) * z,
                c + vec2(-6., -2.) * z,
                c + vec2(-1., -2.) * z,
            ],
            Stroke::new(1.5 * z, INK),
        ));
        v.label(574., 24., "Reset", 14., INK);
        p.rect_stroke(
            body,
            r,
            Stroke::new(1.25_f32, if drag.dragged() { INK } else { BORDER }),
            StrokeKind::Inside,
        );
        p.line_segment(
            [v.at(320., 76.), v.at(320., 340.)],
            Stroke::new(1_f32, HEAD),
        );
        drag
    }

    fn wheel(&mut self, ui: &mut Ui, v: &View<'_>) {
        let p = v.p;
        let z = v.z;
        let centre = v.at(160., 208.);
        let pos =
            |i: usize, r: f32| centre + Vec2::angled(i as f32 * TAU / 12. - FRAC_PI_2) * r * z;
        p.circle_filled(centre, 134. * z, PAPER);
        for radius in [28., 55., 83.] {
            p.circle_stroke(centre, radius * z, Stroke::new(1_f32, HEAD));
        }
        let mut polygon = Mesh::default();
        let mut selected = Vec::new();
        for (i, name) in NAMES.iter().enumerate() {
            let col = self.palette.colour(i);
            p.line_segment([centre, pos(i, 96.)], Stroke::new(1_f32, HEAD));
            let hit = ui
                .interact(
                    Rect::from_center_size(pos(i, 115.), Vec2::splat(48. * z)),
                    Id::new(("key", i)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            let node = ui
                .interact(
                    Rect::from_center_size(pos(i, 83.), Vec2::splat(24. * z)),
                    Id::new(("vertex", i)),
                    Sense::click().difference(Sense::focusable_noninteractive()),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            if hit.clicked() || node.clicked() {
                self.active[i] = !self.active[i];
            }
            ring(p, centre, [98. * z, 132. * z], i, 12, col);
            note_name(p, pos(i, 115.), name, z);
            if hit.hovered() || node.hovered() || hit.has_focus() {
                p.circle_stroke(pos(i, 115.), 15. * z, Stroke::new(1.5 * z, PAPER));
            }
            if self.active[i] {
                selected.push(i);
                polygon.colored_vertex(pos(i, 83.), col.gamma_multiply(0.22));
            }
        }
        let n = selected.len();
        if n >= 3 {
            for i in 2..n as u32 {
                polygon.add_triangle(0, i - 1, i);
            }
            p.add(polygon);
        }
        if n >= 2 {
            for (j, &i) in selected.iter().enumerate() {
                let next = selected[(j + 1) % n];
                p.line_segment([pos(i, 83.), pos(next, 83.)], Stroke::new(1.9 * z, INK));
            }
        }
        for i in 0..12 {
            let col = self.palette.colour(i);
            if self.active[i] {
                p.circle(pos(i, 83.), 7. * z, col, Stroke::new(2. * z, PAPER));
                p.circle_filled(pos(i, 83.), 2.2 * z, PAPER);
            } else {
                p.circle_filled(pos(i, 83.), 2.5 * z, BORDER);
            }
        }
    }

    fn colour_controls(&mut self, ui: &mut Ui, v: &View<'_>) {
        let z = v.z;
        let p = v.p;
        v.label(348., 85., "Spectrum", 16., INK);
        p.text(
            v.at(612., 85.),
            Align2::RIGHT_CENTER,
            "OKLCH",
            FontId::monospace(12. * z),
            SOFT,
        );
        for (row, label) in ["Hue", "Chroma", "Lightness"].iter().enumerate() {
            let y = 196. + row as f32 * 64.;
            let bounds = v.rect(344., y - 13., 272., 26.);
            let hit = ui
                .interact(bounds, Id::new(label), Sense::click_and_drag())
                .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
            let max = [360., 0.25, 0.90][row];
            let min = [0., 0., 0.70][row];
            let value = match row {
                0 => &mut self.palette.hue,
                1 => &mut self.palette.chroma,
                _ => &mut self.palette.lightness,
            };
            if let Some(pointer) = hit.interact_pointer_pos() {
                hit.request_focus();
                *value =
                    min + ((pointer.x - v.at(348., y).x) / (264. * z)).clamp(0., 1.) * (max - min);
            }
            if hit.has_focus() {
                let change = ui.input(|i| {
                    i.num_presses(Key::ArrowRight) as f32 - i.num_presses(Key::ArrowLeft) as f32
                });
                *value = (*value + change * [1., 0.005, 0.01][row]).clamp(min, max);
            }
            let value = *value;
            let readout = match row {
                0 => format!("{value:.0}°"),
                1 => format!("{value:.3}"),
                _ => format!("{:.0}%", 100. * value),
            };
            v.label(348., y - 23., label, 14., SOFT);
            p.text(
                v.at(612., y - 23.),
                Align2::RIGHT_CENTER,
                readout,
                FontId::monospace(14. * z),
                INK,
            );
            let mut mesh = Mesh::default();
            for k in 0..=66 {
                let t = k as f32 / 66.;
                let col = match row {
                    0 => oklch(0.79, 0.2, t * 360.),
                    1 => oklch(0.79, t * 0.25, self.palette.hue),
                    _ => oklch(min + t * (max - min), self.palette.chroma, self.palette.hue),
                };
                for dy in [-2., 2.] {
                    mesh.colored_vertex(v.at(348. + 264. * t, y + dy), col);
                }
                if k > 0 {
                    let n = k * 2;
                    mesh.add_triangle(n - 2, n - 1, n);
                    mesh.add_triangle(n, n - 1, n + 1);
                }
            }
            p.add(mesh);
            let thumb = v.at(348. + 264. * (value - min) / (max - min), y);
            p.circle(thumb, 7. * z, INK, Stroke::new(2. * z, PAPER));
            if hit.hovered() || hit.has_focus() {
                p.circle_stroke(thumb, 10. * z, Stroke::new(1.5 * z, INK));
            }
        }
        for (i, name) in NAMES.iter().enumerate() {
            let col = self.palette.colour(i);
            let rect = v.rect(348. + i as f32 * 22., 107., 20., 35.);
            let hit = ui
                .interact(rect, Id::new(("colour", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let hex = format!("#{:02X}{:02X}{:02X}", col.r(), col.g(), col.b());
            p.rect_filled(rect, 3., col);
            if hit.hovered() || hit.has_focus() {
                p.rect_stroke(
                    rect.expand(1.),
                    3.,
                    Stroke::new(2_f32, INK),
                    StrokeKind::Outside,
                );
            }
            if hit.clicked() {
                ui.ctx().copy_text(hex.clone());
            }
            hit.on_hover_text(format!("{name}   {hex}   ·   Click to copy"));
        }
    }
}
