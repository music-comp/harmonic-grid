//! Six source sockets and six destination sockets for the shared engine.
use crate::{
    colour::*,
    performance::{Command, PerformanceModel},
};
use egui::*;
use harmonic_grid_engine::{Destination, LANES, LENGTHS, PulseKind, default_sources};

const DESTS: [&str; LANES] = [
    "Harmony",
    "Articulation",
    "Voice 1",
    "Voice 2",
    "Voice 3",
    "Voice 4",
];
const MINT: Color32 = Color32::from_rgb(102, 229, 207);
const GOLD: Color32 = Color32::from_rgb(255, 207, 101);

#[derive(Default)]
pub(crate) struct RhythmView {
    pub open: bool,
    selected: usize,
    dragging: Option<usize>,
    last_renderer_open: bool,
    #[cfg(test)]
    pub sockets: Option<[[Rect; LANES]; 2]>,
}

impl RhythmView {
    pub fn show(
        &mut self,
        ctx: &Context,
        patch: &mut impl PerformanceModel,
        renderer_open: &mut bool,
    ) {
        if !self.open {
            return;
        }
        let mut open = self.open;
        let pos = if *renderer_open {
            ctx.content_rect().center() - vec2(550., 340.)
        } else {
            ctx.content_rect().center() - vec2(320., 340.)
        };
        let moved = self.last_renderer_open != *renderer_open;
        self.last_renderer_open = *renderer_open;
        let window = Window::new("Rhythm patch")
            .id(Id::new("rhythm patch"))
            .open(&mut open)
            .default_pos(pos)
            .resizable(false)
            .collapsible(false)
            .vscroll(true)
            .default_height(640.);
        let window = if moved {
            window.current_pos(pos)
        } else {
            window
        };
        window.show(ctx, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(620., 570.), Sense::hover());
            let r = |x, y, w, h| Rect::from_min_size(area.min + vec2(x, y), vec2(w, h));
            let p = ui.painter().clone();
            let label = |x, y, text: &str, colour| {
                p.text(
                    area.min + vec2(x, y),
                    Align2::LEFT_CENTER,
                    text,
                    FontId::proportional(13.),
                    colour,
                );
            };
            label(8., 10., "Sources · select or drag", SOFT);
            label(396., 10., "Destinations · × disconnects", SOFT);
            let sources =
                std::array::from_fn::<_, LANES, _>(|i| r(8., 24. + 33. * i as f32, 202., 28.));
            let dests =
                std::array::from_fn::<_, LANES, _>(|i| r(396., 24. + 33. * i as f32, 216., 28.));
            #[cfg(test)]
            {
                self.sockets = Some([sources, dests]);
            }
            let source_port = |i: usize| pos2(sources[i].right(), sources[i].center().y);
            let dest_port = |i: usize| pos2(dests[i].left(), dests[i].center().y);
            for (i, _) in Destination::ALL.into_iter().enumerate() {
                if let Some(source) = patch.controls().routes[i].checked_sub(1) {
                    let a = source_port(source as usize);
                    let b = dest_port(i);
                    p.add(epaint::CubicBezierShape::from_points_stroke(
                        [a, a + vec2(65., 0.), b - vec2(65., 0.), b],
                        false,
                        Color32::TRANSPARENT,
                        Stroke::new(2.5, MINT),
                    ));
                }
            }
            if let Some(i) = self.dragging
                && let Some(pointer) = ui.ctx().pointer_interact_pos()
            {
                p.line_segment([source_port(i), pointer], Stroke::new(2., GOLD));
            }
            for i in 0..LANES {
                let config = patch.controls().sources[i];
                let name = match config.kind {
                    PulseKind::Division { period, phase } => {
                        format!("{}  ÷{period} · {phase}", i + 1)
                    }
                    PulseKind::Euclidean {
                        pulses,
                        steps,
                        rotation,
                    } => format!("{}  E({pulses},{steps}) +{rotation}", i + 1),
                    PulseKind::Turing { stage } => format!("{}  TM bit {stage}", i + 1),
                };
                let response = ui.interact(
                    sources[i],
                    ui.id().with(("source", i)),
                    Sense::click_and_drag(),
                );
                if response.clicked() || response.drag_started() {
                    self.selected = i;
                }
                if response.drag_started() {
                    self.dragging = Some(i);
                }
                p.rect_filled(
                    sources[i],
                    4.,
                    if self.selected == i { HEAD } else { PANEL },
                );
                p.text(
                    sources[i].left_center() + vec2(8., 0.),
                    Align2::LEFT_CENTER,
                    name,
                    FontId::proportional(14.),
                    INK,
                );

                let response = ui.interact(dests[i], ui.id().with(("dest", i)), Sense::click());
                if response.clicked() {
                    let mut c = patch.controls();
                    let before = c;
                    c.routes[i] = self.selected as u8 + 1;
                    patch.command(Command::Set(before, c), 0.);
                }
                if let Some(source) = self.dragging
                    && ui.input(|input| input.pointer.any_released())
                    && ui
                        .ctx()
                        .pointer_interact_pos()
                        .is_some_and(|pos| dests[i].contains(pos))
                {
                    let mut c = patch.controls();
                    let before = c;
                    c.routes[i] = source as u8 + 1;
                    patch.command(Command::Set(before, c), 0.);
                }
                p.rect_filled(dests[i], 4., PANEL);
                let route = patch.controls().routes[i].checked_sub(1);
                let text = format!(
                    "{}   source {}",
                    DESTS[i],
                    route.map_or("—".to_owned(), |s| (s + 1).to_string())
                );
                p.text(
                    dests[i].left_center() + vec2(8., 0.),
                    Align2::LEFT_CENTER,
                    text,
                    FontId::proportional(14.),
                    INK,
                );
                let disconnect = ui.put(r(586., 26. + 33. * i as f32, 23., 24.), Button::new("×"));
                if disconnect.clicked() {
                    let mut c = patch.controls();
                    let before = c;
                    c.routes[i] = 0;
                    patch.command(Command::Set(before, c), 0.);
                }
                p.circle_filled(source_port(i), 5., MINT);
                p.circle_filled(
                    dest_port(i),
                    5.,
                    if route.is_some() { MINT } else { BORDER },
                );
            }
            if ui.input(|i| i.pointer.any_released()) {
                self.dragging = None;
            }
            p.line_segment(
                [area.min + vec2(8., 230.), area.min + vec2(612., 230.)],
                Stroke::new(1., BORDER),
            );
            label(8., 246., &format!("Edit source {}", self.selected + 1), INK);
            let mut config = patch.controls().sources[self.selected];
            let original = config;
            for (i, (title, kind)) in [
                (
                    "Division",
                    PulseKind::Division {
                        period: 4,
                        phase: 0,
                    },
                ),
                (
                    "Euclidean",
                    PulseKind::Euclidean {
                        pulses: 5,
                        steps: 16,
                        rotation: 0,
                    },
                ),
                ("Turing", PulseKind::Turing { stage: 0 }),
            ]
            .into_iter()
            .enumerate()
            {
                let active = std::mem::discriminant(&config.kind) == std::mem::discriminant(&kind);
                if ui
                    .put(
                        r(148. + i as f32 * 90., 234., 86., 25.),
                        Button::new(title).selected(active),
                    )
                    .clicked()
                {
                    config.kind = kind;
                }
            }
            let mut field =
                |x: f32, title: &str, value: &mut usize, range: std::ops::RangeInclusive<usize>| {
                    label(x, 283., title, SOFT);
                    ui.put(
                        r(x + 58., 271., 75., 25.),
                        DragValue::new(value).range(range),
                    );
                };
            let raw_before = patch.source_request(self.selected);
            let mut raw = raw_before;
            match config.kind {
                PulseKind::Division { .. } => {
                    field(8., "Period", &mut raw[0], 1..=64);
                    field(202., "Phase", &mut raw[1], 0..=63);
                }
                PulseKind::Euclidean { .. } => {
                    field(8., "Hits", &mut raw[2], 0..=64);
                    field(202., "Steps", &mut raw[0], 1..=64);
                    field(396., "Rotate", &mut raw[1], 0..=63);
                }
                PulseKind::Turing { .. } => {
                    field(8., "Bit", &mut raw[3], 0..=6);
                }
            }
            if raw != raw_before && original.kind == config.kind {
                patch.command(Command::SourceFields(self.selected, raw_before, raw), 0.);
            }
            label(8., 320., "Seed", SOFT);
            ui.put(r(66., 307., 114., 26.), DragValue::new(&mut config.seed));
            label(202., 320., "Length", SOFT);
            let mut length_index = LENGTHS
                .iter()
                .position(|&n| n == config.length)
                .expect("valid length");
            ui.put(
                r(260., 307., 75., 26.),
                DragValue::new(&mut length_index)
                    .range(0..=LENGTHS.len() - 1)
                    .custom_formatter(|n, _| LENGTHS.get(n as usize).unwrap_or(&16).to_string())
                    .custom_parser(|s| {
                        s.parse::<usize>()
                            .ok()
                            .and_then(|n| LENGTHS.iter().position(|&l| l == n))
                            .map(|n| n as f64)
                    }),
            );
            config.length = LENGTHS[length_index];
            label(396., 320., "q", SOFT);
            ui.put(
                r(420., 307., 140., 26.),
                DragValue::new(&mut config.q).range(0.0..=1.0).speed(0.01),
            );
            if config != original {
                let mut c = patch.controls();
                let before = c;
                c.sources[self.selected] = config;
                patch.command(Command::Set(before, c), 0.);
            }
            if ui
                .put(r(8., 346., 115., 30.), Button::new("Clear routes"))
                .clicked()
            {
                let mut c = patch.controls();
                let before = c;
                c.routes = [0; 6];
                patch.command(Command::Set(before, c), 0.);
            }
            if ui
                .put(r(133., 346., 120., 30.), Button::new("Reset patch"))
                .clicked()
            {
                let mut c = patch.controls();
                let before = c;
                c.sources = default_sources();
                c.routes = [0; 6];
                patch.command(Command::Set(before, c), 0.);
                patch.command(Command::ResetSources, 0.);
            }
            let requested = patch.source_request(self.selected);
            let actual = patch.inspect();
            let source_status = actual.as_ref().map_or("Updating".to_owned(), |i| {
                let s = i.sources[self.selected];
                format!(
                    "Seed {} -> {} · rev {}/{}",
                    s.seed,
                    config.seed,
                    i.state.applied_revisions[self.selected],
                    i.state.source_revisions[self.selected]
                )
            });
            label(265., 355., &source_status, SOFT);
            label(
                265.,
                373.,
                &format!(
                    "Requested span {} · phase {} · hits {} · bit {}",
                    requested[0], requested[1], requested[2], requested[3]
                ),
                SOFT,
            );
            crate::voice_view::draw(ui, area.min + vec2(0., 390.), patch, renderer_open);
        });
        self.open = open;
    }
}
