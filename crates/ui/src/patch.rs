//! The two-module mock-ups use the same coordinates as the grid at 100%.
use crate::{
    canvas::{Canvas, STEP},
    colour::*,
    studies::*,
    widget::{View, note_name, ring},
};
use egui::{epaint::CubicBezierShape, *};
use std::f32::consts::{FRAC_PI_2, TAU};

const SOURCE: Vec2 = vec2(288., 288.);
const OUTPUT: Vec2 = vec2(240., 288.);
const GAP: f32 = 80.;
const EXTENT: Vec2 = vec2(SOURCE.x + GAP + OUTPUT.x, SOURCE.y);
const TYPE: f32 = 12.5;
const MINT: Color32 = Color32::from_rgb(102, 229, 207);
const GOLD: Color32 = Color32::from_rgb(255, 207, 101);

#[derive(Default)]
pub struct Patch {
    pub recipe: Recipe,
    pub sharp: bool,
    pub neighbours: Neighbours,
    pub rhythm: Rhythm,
    pub output_offset: Vec2,
}

fn curve(p: &Painter, from: Pos2, to: Pos2, bend: Vec2, stroke: Stroke) {
    p.add(CubicBezierShape::from_points_stroke(
        [from, from + bend, to - bend, to],
        false,
        Color32::TRANSPARENT,
        stroke,
    ));
}

impl Patch {
    fn voices(&mut self, ui: &mut Ui, v: &View<'_>, palette: Palette) -> [Note; 4] {
        let p = v.p;
        let z = v.z;
        let recipes = [Recipe::Chain, Recipe::Fifths, Recipe::Thirds];
        let index = v.choices(
            ui,
            v.rect(13., 56., 262., 32.),
            &["Thirds chain", "Two fifths", "Two thirds"],
            self.recipe as usize,
        );
        self.recipe = recipes[index];
        v.label(13., 259., "First voice", TYPE, SOFT);
        self.sharp = v.choices(
            ui,
            v.rect(167., 243., 108., 32.),
            &["C4", "C#4"],
            usize::from(self.sharp),
        ) == 1;
        p.rect_filled(v.rect(13., 98., 262., 135.), 6. * z, PAPER);
        let notes = self.recipe.notes(self.sharp);
        let positions = match self.recipe {
            Recipe::Chain => [(38., 195.), (109., 175.), (179., 156.), (250., 136.)],
            Recipe::Fifths => [(59., 138.), (59., 194.), (229., 138.), (229., 194.)],
            Recipe::Thirds => [(59., 138.), (229., 138.), (59., 194.), (229., 194.)],
        }
        .map(|(x, y)| v.at(x, y));
        for &(i, j, interval) in self.recipe.edges() {
            let from = positions[i] + vec2(16. * z, 0.);
            let to = positions[j] - vec2(21. * z, 0.);
            let stroke = Stroke::new(1.5 * z, palette.colour(notes[i].class));
            curve(p, from, to, vec2((to.x - from.x) / 2., 0.), stroke);
            for side in [-1., 1.] {
                p.line_segment([to, to + vec2(-4., side * 4.) * z], stroke);
            }
            let height = if self.recipe == Recipe::Chain {
                23.
            } else {
                14.
            };
            v.text(from.lerp(to, 0.5) - vec2(0., height * z), interval, SOFT);
        }
        for (i, pos) in positions.into_iter().enumerate() {
            let colour = palette.colour(notes[i].class);
            if !self.recipe.edges().iter().any(|&(_, j, _)| i == j) {
                p.circle_stroke(pos, 20.5 * z, Stroke::new(1.2 * z, colour));
            }
            p.circle_filled(pos, 17. * z, colour);
            v.text(pos, &notes[i].name, PAPER);
        }
        notes
    }

    fn moves(&mut self, ui: &mut Ui, v: &View<'_>, palette: Palette) {
        let state = &mut self.neighbours;
        let space = v.choices(
            ui,
            v.rect(13., 56., 262., 32.),
            &["C major sevenths", "OTH tetrads"],
            usize::from(!state.diatonic),
        );
        state.set_diatonic(space == 0);
        for (i, key) in DM7.into_iter().enumerate() {
            let y = 98. + 35. * i as f32;
            v.text(v.at(144., y + 15.), NAMES[key], palette.colour(key));
            for (x, delta) in [(13., -1), (170., 1)] {
                let dest = transpose(key, delta);
                let rect = v.rect(x, y, 105., 30.);
                let selected = state.movement == Some((i, delta));
                let enabled = state.allowed((i, delta));
                let name = format!("{} to {}", NAMES[key], NAMES[dest]);
                if v.button(ui, rect, &name, selected, enabled) {
                    state.movement = Some((i, delta));
                }
                let offset = vec2(17. * delta as f32 * v.z, 0.);
                let label = if selected {
                    PAPER
                } else if enabled {
                    palette.colour(dest)
                } else {
                    BORDER
                };
                v.text(rect.center() + offset, NAMES[dest], label);
                let arrow = if selected {
                    PAPER
                } else if enabled {
                    SOFT
                } else {
                    BORDER
                };
                let direction = vec2(13. * delta as f32 * v.z, 0.);
                v.p.arrow(
                    rect.center() - offset - direction * 0.5,
                    direction,
                    Stroke::new(1.25 * v.z, arrow),
                );
            }
        }
        v.label(
            13.,
            259.,
            if state.diatonic {
                "1 neighbour"
            } else {
                "8 neighbours"
            },
            TYPE,
            SOFT,
        );
        let hold = v.rect(191., 245., 84., 28.);
        if v.button(ui, hold, "Hold Dm7", state.movement.is_none(), true) {
            state.movement = None;
        }
        v.text(
            hold.center(),
            "Hold Dm7",
            if state.movement.is_none() { PAPER } else { INK },
        );
    }

    fn pattern(&mut self, ui: &mut Ui, v: &View<'_>, out: &View<'_>) {
        for (i, name) in ["Pulses", "Steps", "Rotation"].into_iter().enumerate() {
            let y = 198. + 32. * i as f32;
            v.label(13., y, name, TYPE, SOFT);
            for (x, delta, symbol) in [(167., -1, "−"), (243., 1, "+")] {
                let next = self.rhythm.adjusted(i, delta);
                let enabled = next != self.rhythm;
                let rect = v.rect(x, y - 13., 32., 26.);
                if v.button(ui, rect, &format!("{name} {symbol}"), false, enabled) {
                    self.rhythm = next;
                }
                v.p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    symbol,
                    FontId::proportional(16. * v.z),
                    if enabled { INK } else { BORDER },
                );
            }
        }
        let r = self.rhythm;
        for (i, value) in [r.pulses, r.steps, r.rotation].into_iter().enumerate() {
            v.text(v.at(221., 198. + 32. * i as f32), &value.to_string(), INK);
        }
        let hits = r.hits();
        v.p.rect_filled(v.rect(13., 56., 262., 119.), 6. * v.z, PAPER);
        let w = 244. / r.steps as f32;
        for i in 0..r.steps {
            let x = 22. + w * i as f32;
            v.p.rect_filled(
                v.rect(x, 82., w - 2.5, 50.),
                2. * v.z,
                if hits.contains(&i) { GOLD } else { HEAD },
            );
            if i % 4 == 0 {
                v.text(v.at(x + (w - 2.5) * 0.5, 146.), &(i + 1).to_string(), SOFT);
            }
        }
        out.circle(r.steps, &hits, None);
        out.p.text(
            out.at(120., 263.),
            Align2::CENTER_CENTER,
            r.summary(&hits),
            FontId::monospace(14. * out.z),
            INK,
        );
    }

    fn positions(&self, canvas: &Canvas) -> [Vec2; 2] {
        [
            canvas.snapped(),
            vec2(SOURCE.x + GAP, 0.) + (self.output_offset / STEP).round() * STEP,
        ]
    }

    pub fn centre(&self, canvas: &mut Canvas) {
        let [left, right] = self.positions(canvas);
        let bounds = Rect::from_min_size(left.to_pos2(), SOURCE)
            .union(Rect::from_min_size(right.to_pos2(), OUTPUT));
        canvas.pan = (EXTENT * 0.5 - bounds.center().to_vec2()) * canvas.zoom;
    }

    pub fn draw(&mut self, study: Study, ui: &mut Ui, canvas: &mut Canvas, palette: Palette) {
        let p = ui.painter().clone();
        let origin = canvas.paint(&p, ui.max_rect(), EXTENT);
        let z = canvas.zoom;
        let [src, dst] = self.positions(canvas).map(|offset| View {
            p: &p,
            origin: origin + offset * z,
            z,
        });
        let wire = if study == Study::Rhythm { GOLD } else { MINT };
        // Use facing edges even after the user stacks or reverses the modules.
        let (a, b, direction) = if src.at(SOURCE.x, 0.).x <= dst.origin.x {
            (src.at(SOURCE.x, 176.), dst.at(0., 112.), Vec2::RIGHT)
        } else if dst.at(OUTPUT.x, 0.).x <= src.origin.x {
            (src.at(0., 176.), dst.at(OUTPUT.x, 112.), Vec2::LEFT)
        } else if dst.origin.y > src.origin.y {
            (src.at(176., SOURCE.y), dst.at(88., 0.), Vec2::DOWN)
        } else {
            (src.at(176., 0.), dst.at(88., OUTPUT.y), Vec2::UP)
        };
        let reach = ((b - a).dot(direction) * 0.625).min(240. * z);
        curve(&p, a, b, direction * reach, Stroke::new(3.5 * z, wire));
        let (title, detail, out) = match study {
            Study::Recipe => ("Voice recipe", "4 voices".to_owned(), "Pitch circle"),
            Study::Neighbours => ("Neighbours", "±1 semitone".to_owned(), "Pitch circle"),
            Study::Rhythm => (
                "Euclidean rhythm",
                format!("{} / {}", self.rhythm.pulses, self.rhythm.steps),
                "Rhythm circle",
            ),
            Study::Palette | Study::Walk => unreachable!("study has its own canvas"),
        };
        let source = src.panel(ui, SOURCE, title, &detail);
        let target = dst.panel(ui, OUTPUT, out, "");
        match study {
            Study::Recipe => {
                let notes = self.voices(ui, &src, palette);
                dst.pitch_circle(&notes, palette);
            }
            Study::Neighbours => {
                self.moves(ui, &src, palette);
                dst.pitch_circle(&self.neighbours.notes(), palette);
            }
            Study::Rhythm => self.pattern(ui, &src, &dst),
            Study::Palette | Study::Walk => unreachable!(),
        }
        for port in [a, b] {
            p.circle_filled(port, 9. * z, PAPER);
            p.circle_filled(port, 6. * z, wire);
        }
        p.circle_filled(b, 3. * z, PAPER);

        // Keep both grips reachable. Slide past an occupied module on either axis.
        for (handle, offset, size, other, other_size) in [
            (source, &mut canvas.block, SOURCE, dst.origin, OUTPUT),
            (target, &mut self.output_offset, OUTPUT, src.origin, SOURCE),
        ] {
            if handle.dragged() {
                let current = handle.rect.min;
                let start = (*offset / STEP).round() * STEP;
                for axis in 0..2 {
                    let mut next = *offset;
                    next[axis] += handle.drag_delta()[axis] / z;
                    let pos = current + ((next / STEP).round() * STEP - start) * z;
                    if !Rect::from_min_size(pos, size * z)
                        .intersects(Rect::from_min_size(other, other_size * z))
                    {
                        *offset = next;
                    }
                }
                ui.ctx().request_repaint();
            }
            if handle.drag_stopped() {
                *offset = (*offset / STEP).round() * STEP;
            }
        }
    }
}

impl View<'_> {
    pub(crate) fn panel(&self, ui: &mut Ui, size: Vec2, title: &str, detail: &str) -> Response {
        let p = self.p;
        let z = self.z;
        let body = Rect::from_min_size(self.origin, size * z);
        let header = self.rect(0., 0., size.x, 44.);
        ui.interact(body, Id::new(("body", title)), Sense::drag());
        let handle = ui
            .interact(header, Id::new(("grip", title)), Sense::drag())
            .on_hover_and_drag_cursor(CursorIcon::Grab);
        let r = (10. * z).round() as u8;
        for s in 1..=9 {
            p.rect_filled(
                body.expand(s as f32).translate(vec2(0., 5.)),
                r + s,
                Color32::from_black_alpha(8),
            );
        }
        p.rect_filled(body, r, PANEL);
        p.rect_filled(
            header,
            CornerRadius {
                nw: r,
                ne: r,
                ..Default::default()
            },
            HEAD,
        );
        p.rect_stroke(
            body,
            r,
            Stroke::new(1_f32, if handle.dragged() { INK } else { BORDER }),
            StrokeKind::Inside,
        );
        for x in [15., 20.] {
            for y in [17., 22., 27.] {
                p.circle_filled(self.at(x, y), 1.25 * z, SOFT);
            }
        }
        self.label(
            30.,
            22.,
            title,
            if detail.is_empty() { 16. } else { TYPE },
            INK,
        );
        p.text(
            self.at(size.x - 12., 22.),
            Align2::RIGHT_CENTER,
            detail,
            FontId::proportional(TYPE * z),
            SOFT,
        );
        handle
    }

    pub(crate) fn text(&self, at: Pos2, text: &str, colour: Color32) {
        self.p.text(
            at,
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(TYPE * self.z),
            colour,
        );
    }

    pub(crate) fn button(
        &self,
        ui: &mut Ui,
        rect: Rect,
        name: &str,
        selected: bool,
        enabled: bool,
    ) -> bool {
        let response = ui.interact(
            rect,
            ui.id().with(name),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let highlight = enabled && (response.hovered() || response.has_focus());
        let (fill, edge) = match (enabled, selected, highlight) {
            (false, _, _) => (PAPER, MAJOR),
            (_, true, _) => (MINT, MINT),
            (_, _, true) => (Color32::from_rgb(53, 67, 90), SOFT),
            _ => (HEAD, BORDER),
        };
        self.p.rect(
            rect,
            5. * self.z,
            fill,
            Stroke::new(1_f32, if highlight { INK } else { edge }),
            StrokeKind::Inside,
        );
        if enabled {
            response.on_hover_cursor(CursorIcon::PointingHand).clicked()
        } else {
            false
        }
    }

    fn choices(&self, ui: &mut Ui, bounds: Rect, labels: &[&str], current: usize) -> usize {
        self.p.rect(
            bounds,
            7. * self.z,
            PAPER,
            Stroke::new(1_f32, Color32::from_rgb(82, 97, 121)),
            StrokeKind::Inside,
        );
        let inset = bounds.shrink(3. * self.z);
        let mut choice = current;
        let w = (inset.width() + 2. * self.z) / labels.len() as f32;
        for (i, name) in labels.iter().enumerate() {
            let rect = Rect::from_min_size(
                inset.min + vec2(i as f32 * w, 0.),
                vec2(w - 2. * self.z, inset.height()),
            );
            let r = ui
                .interact(rect, Id::new(("option", name)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if r.clicked() {
                choice = i;
            }
            if current == i || r.hovered() || r.has_focus() {
                self.p
                    .rect_filled(rect, 5. * self.z, if current == i { MINT } else { HEAD });
            }
            self.text(rect.center(), name, if current == i { PAPER } else { SOFT });
        }
        choice
    }

    fn pitch_circle(&self, notes: &[Note; 4], palette: Palette) {
        let active = notes.each_ref().map(|note| note.class);
        self.circle(12, &active, Some(palette));
        for (i, note) in notes.iter().enumerate() {
            self.p.text(
                self.at(60. + 40. * i as f32, 263.),
                Align2::CENTER_CENTER,
                &note.name,
                FontId::monospace(15. * self.z),
                palette.colour(note.class),
            );
        }
    }

    pub(crate) fn circle(&self, count: usize, active: &[usize], palette: Option<Palette>) {
        let z = self.z;
        let p = self.p;
        let c = self.at(120., 150.);
        let at = |i: usize, radius: f32| {
            c + Vec2::angled(i as f32 * TAU / count as f32 - FRAC_PI_2) * radius * z
        };
        p.circle_filled(c, 95. * z, PAPER);
        for r in [20., 40., 60.] {
            p.circle_stroke(c, r * z, Stroke::new(1_f32, HEAD));
        }
        let mut points = Vec::new();
        for i in 0..count {
            let on = active.contains(&i);
            let colour = palette.map_or(
                if on {
                    GOLD
                } else {
                    Color32::from_rgb(51, 64, 87)
                },
                |pal| pal.colour(i),
            );
            p.line_segment([c, at(i, 69.)], Stroke::new(1_f32, HEAD));
            ring(p, c, [69. * z, 94. * z], i, count, colour);
            if palette.is_none() {
                self.text(
                    at(i, 81.),
                    &(i + 1).to_string(),
                    if on { PAPER } else { SOFT },
                );
            }
            if on {
                points.push(at(i, 60.));
            } else {
                p.circle_filled(at(i, 60.), 2. * z, BORDER);
            }
        }
        if palette.is_some() {
            for (i, name) in NAMES.iter().enumerate() {
                note_name(p, at(i, 81.), name, z * TYPE / 16.);
            }
        }
        let stroke = Stroke::new(1.6 * z, INK);
        match points.as_slice() {
            [a, b] => {
                p.line_segment([*a, *b], stroke);
            }
            [_, _, _, ..] => {
                let fill = if palette.is_some() { MINT } else { GOLD };
                p.add(Shape::convex_polygon(
                    points,
                    fill.gamma_multiply(0.11),
                    stroke,
                ));
            }
            _ => {}
        }
        for &i in active {
            let point = at(i, 60.);
            p.circle_filled(point, 6. * z, PAPER);
            p.circle_filled(point, 4.8 * z, palette.map_or(GOLD, |pal| pal.colour(i)));
            p.circle_filled(point, 1.8 * z, PAPER);
        }
    }
}
