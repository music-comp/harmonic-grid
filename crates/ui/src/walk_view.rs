//! Shared, editor-only controls and module drawing for the harmonic patch.
use crate::{
    canvas::{Canvas, STEP},
    colour::*,
    performance::{Command, PerformanceModel},
    walk::{LABELS, LENGTHS, RELATIONS, Reason},
    widget::View,
};
use egui::*;
use harmonic_grid_engine::Inspection;
use music_comp_mt::harmony::DiatonicRelation;
use std::time::Duration;

const POS: [Vec2; 5] = [
    vec2(0., 0.),
    vec2(280., 0.),
    vec2(640., 0.),
    vec2(0., 320.),
    vec2(640., 240.),
];
const SIZES: [Vec2; 5] = [
    vec2(240., 184.),
    vec2(320., 280.),
    vec2(320., 184.),
    vec2(600., 220.),
    vec2(320., 280.),
];
const EXTENT: Vec2 = vec2(960., 540.);
const MINT: Color32 = Color32::from_rgb(102, 229, 207);

fn seed_readout(snapshot: Option<&Inspection>, requested: u64) -> String {
    match snapshot {
        Some(i) => format!("Active seed: {} · next {requested}", i.state.active_seed),
        None => format!("Active seed: Updating · next {requested}"),
    }
}

fn clock_status(snapshot: Option<&Inspection>, hosted: bool) -> &'static str {
    match snapshot {
        Some(i) if i.state.preparing => "Preparing",
        Some(i) if i.state.running => "Running",
        Some(_) => "Stopped",
        None if hosted => "Updating",
        None => "Stopped",
    }
}

fn tempo_readout(tempo: Option<f64>, hosted: bool, fresh: bool) -> String {
    match (
        tempo.filter(|bpm| bpm.is_finite() && *bpm > 0.),
        hosted,
        fresh,
    ) {
        (Some(bpm), true, true) => format!("Host {bpm:.0} BPM"),
        (Some(bpm), false, _) => format!("Tempo {bpm:.0} BPM"),
        (_, true, false) => "Updating host tempo…".into(),
        (_, true, true) => "Host tempo unavailable".into(),
        _ => "Tempo unavailable".into(),
    }
}

fn circle_readout(snapshot: Option<&Inspection>) -> Option<(usize, bool)> {
    let i = snapshot?;
    Some(match i.harmony.as_ref() {
        Some(h) => (h.current, true),
        None => (i.controls.harmony.start, false),
    })
}

#[cfg(test)]
mod readout_tests {
    use super::*;
    use crate::walk::WalkPatch;

    #[test]
    fn hosted_readouts_distinguish_unknown_active_and_prepared() {
        let mut patch = WalkPatch::default();
        patch.seed = 99;
        let mut observed = patch.inspect().unwrap();
        // The actual local inspection retains active 42 while 99 is pending.
        assert_eq!(observed.state.active_seed, 42);
        for absent in [None, None] {
            // initial open and stale/reopened reader
            assert_eq!(seed_readout(absent, 99), "Active seed: Updating · next 99");
            assert_eq!(clock_status(absent, true), "Updating");
            assert_eq!(tempo_readout(None, true, false), "Updating host tempo…");
            assert_eq!(circle_readout(absent), None);
        }
        assert_eq!(
            seed_readout(Some(&observed), 99),
            "Active seed: 42 · next 99"
        );
        assert!(circle_readout(Some(&observed)).unwrap().1);
        observed.state.running = false;
        observed.harmony = None; // a fresh disarmed host observation
        assert_eq!(clock_status(Some(&observed), true), "Stopped");
        assert_eq!(
            circle_readout(Some(&observed)),
            Some((observed.controls.harmony.start, false))
        );
        assert_eq!(tempo_readout(None, true, true), "Host tempo unavailable");
        assert_eq!(
            tempo_readout(Some(f64::NAN), true, true),
            "Host tempo unavailable"
        );
        assert_eq!(tempo_readout(Some(60.), true, true), "Host 60 BPM");
        assert_eq!(tempo_readout(Some(120.), false, true), "Tempo 120 BPM");
    }
}

#[derive(Default)]
pub(crate) struct WalkLayout {
    offsets: [Vec2; 5],
}

impl WalkLayout {
    pub fn centre(&self, canvas: &mut Canvas) {
        let bounds = (0..5)
            .map(|i| Rect::from_min_size((POS[i] + self.offsets[i]).to_pos2(), SIZES[i]))
            .reduce(|a, b| a.union(b))
            .expect("five panels");
        canvas.pan = (EXTENT * 0.5 - bounds.center().to_vec2()) * canvas.zoom;
    }

    pub fn draw(
        &mut self,
        model: &mut impl PerformanceModel,
        ui: &mut Ui,
        canvas: &mut Canvas,
        palette: Palette,
        rhythm_open: &mut bool,
    ) {
        let p = ui.painter().clone();
        let origin = canvas.paint(&p, ui.max_rect(), EXTENT);
        let z = canvas.zoom;
        let positions = std::array::from_fn::<_, 5, _>(|i| origin + (POS[i] + self.offsets[i]) * z);
        let views = positions.map(|origin| View { p: &p, origin, z });
        for (from, to) in [(0, 1), (1, 3), (2, 3), (3, 4)] {
            if (from, to) == (2, 3) && self.offsets.iter().all(|offset| *offset == Vec2::ZERO) {
                let at = |x, y| origin + vec2(x, y) * z;
                for points in [
                    [
                        at(800., 184.),
                        at(800., 212.),
                        at(620., 184.),
                        at(620., 212.),
                    ],
                    [
                        at(620., 212.),
                        at(620., 320.),
                        at(560., 300.),
                        at(560., 320.),
                    ],
                ] {
                    p.add(epaint::CubicBezierShape::from_points_stroke(
                        points,
                        false,
                        Color32::TRANSPARENT,
                        Stroke::new(3. * z, MINT),
                    ));
                }
                continue;
            }
            let source = Rect::from_min_size(views[from].origin, SIZES[from] * z);
            let target = Rect::from_min_size(views[to].origin, SIZES[to] * z);
            let (a, b, direction) = if target.top() >= source.bottom() {
                (
                    pos2(source.center().x, source.bottom()),
                    pos2(
                        if (from, to) == (2, 3) {
                            target.left() + 560. * z
                        } else {
                            target.center().x
                        },
                        target.top(),
                    ),
                    Vec2::DOWN,
                )
            } else if target.bottom() <= source.top() {
                (
                    pos2(source.center().x, source.top()),
                    pos2(target.center().x, target.bottom()),
                    Vec2::UP,
                )
            } else if target.center().x >= source.center().x {
                (
                    pos2(source.right(), source.center().y),
                    pos2(target.left(), target.center().y),
                    Vec2::RIGHT,
                )
            } else {
                (
                    pos2(source.left(), source.center().y),
                    pos2(target.right(), target.center().y),
                    Vec2::LEFT,
                )
            };
            let bend = direction * (a.distance(b) * 0.4).clamp(24. * z, 160. * z);
            p.add(epaint::CubicBezierShape::from_points_stroke(
                [a, a + bend, b - bend, b],
                false,
                Color32::TRANSPARENT,
                Stroke::new(3. * z, MINT),
            ));
        }
        let handles = [
            views[0].panel(
                ui,
                SIZES[0],
                "Clock",
                if model.hosted() { "Host" } else { "Visual" },
            ),
            views[1].panel(ui, SIZES[1], "Turing Machine", "Oxurack"),
            views[2].panel(ui, SIZES[2], "Harmonic Space", "C Ionian"),
            views[3].panel(ui, SIZES[3], "Harmonic Walk", "Session"),
            views[4].panel(ui, SIZES[4], "Pitch Circle", "Walk target"),
        ];
        let now = ui.input(|i| i.time);
        clock_controls(&views[0], ui, model, now);
        machine_controls(&views[1], ui, model);
        space_controls(&views[2], ui, model);
        model.advance(now);
        clock_readout(&views[0], model);
        machine_readout(&views[1], model);
        if model.hosted() || model.inspect().is_some_and(|i| i.state.running) {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
        walk_readout(&views[3], model);
        if button(
            &views[3],
            ui,
            views[3].rect(425., 48., 160., 26.),
            "Rhythm patch",
            *rhythm_open,
        ) {
            *rhythm_open = !*rhythm_open;
        }
        let inspection = model.inspect();
        let member = circle_readout(inspection.as_ref());
        let pitches: Vec<usize> = inspection
            .as_ref()
            .zip(member)
            .map_or_else(Vec::new, |(i, (index, _))| {
                i.classes[index].into_iter().map(usize::from).collect()
            });
        let circle = View {
            p: &p,
            origin: views[4].at(40., -12.),
            z,
        };
        circle.circle(12, &pitches, Some(palette));
        p.text(
            views[4].at(160., 255.),
            Align2::CENTER_CENTER,
            match member {
                Some((index, true)) => LABELS[index].to_owned(),
                Some((index, false)) => format!("Prepared {}", LABELS[index]),
                None => "Updating…".to_owned(),
            },
            FontId::monospace(17. * z),
            INK,
        );
        for i in 0..5 {
            let handle = &handles[i];
            if handle.dragged() {
                let next = self.offsets[i] + handle.drag_delta() / z;
                let snapped = (next / STEP).round() * STEP;
                let bounds = Rect::from_min_size((POS[i] + snapped).to_pos2(), SIZES[i]);
                if (0..5).filter(|&j| j != i).all(|j| {
                    !bounds.intersects(Rect::from_min_size(
                        (POS[j] + self.offsets[j]).to_pos2(),
                        SIZES[j],
                    ))
                }) {
                    self.offsets[i] = next;
                }
                ui.ctx().request_repaint();
            }
            if handle.drag_stopped() {
                self.offsets[i] = (self.offsets[i] / STEP).round() * STEP;
            }
        }
    }
}

fn button(v: &View<'_>, ui: &mut Ui, rect: Rect, name: &str, selected: bool) -> bool {
    let clicked = v.button(ui, rect, name, selected, true);
    v.text(rect.center(), name, if selected { PAPER } else { INK });
    clicked
}

fn slider(v: &View<'_>, ui: &mut Ui, rect: Rect, id: &str, value: &mut f32) {
    let response = ui
        .interact(rect, ui.id().with(id), Sense::click_and_drag())
        .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
    if let Some(pos) = response.interact_pointer_pos() {
        *value = ((pos.x - rect.left()) / rect.width()).clamp(0., 1.);
    }
    v.p.rect_filled(
        Rect::from_center_size(rect.center(), vec2(rect.width(), 4. * v.z)),
        2. * v.z,
        HEAD,
    );
    let point = pos2(rect.left() + *value * rect.width(), rect.center().y);
    v.p.circle_filled(point, 6. * v.z, MINT);
}

fn clock_controls(v: &View<'_>, ui: &mut Ui, m: &mut impl PerformanceModel, now: f64) {
    let c = m.controls();
    let running = m.inspect().is_some_and(|i| i.state.running);
    if button(
        v,
        ui,
        v.rect(12., 52., 66., 30.),
        if m.hosted() {
            if c.arm { "Disarm" } else { "Arm" }
        } else if running {
            "Stop"
        } else {
            "Start"
        },
        running,
    ) {
        m.command(
            if if m.hosted() { c.arm } else { running } {
                Command::Stop
            } else {
                Command::Start
            },
            now,
        );
    }
    if m.hosted() {
        if button(v, ui, v.rect(84., 52., 66., 30.), "Panic", false) {
            m.command(Command::Panic, now);
        }
    } else if button(v, ui, v.rect(84., 52., 66., 30.), "Step", false) {
        m.command(Command::Step, now);
    }
    if button(v, ui, v.rect(156., 52., 72., 30.), "Restart", false) {
        m.command(Command::Restart, now);
    }
    v.label(
        12.,
        104.,
        &tempo_readout(m.tempo(), m.hosted(), m.inspect().is_some()),
        13.,
        INK,
    );
    if !m.hosted() {
        let current = m.tempo().expect("local clock has a tempo");
        let mut tempo = ((current - 40.) / 200.) as f32;
        slider(v, ui, v.rect(18., 116., 204., 20.), "tempo", &mut tempo);
        let bpm = (40. + f64::from(tempo) * 200.).round();
        if bpm != current {
            m.set_tempo(bpm, now);
        }
    } else {
        v.label(12., 130., "Host transport", 12., SOFT);
    }
}

fn clock_readout(v: &View<'_>, m: &impl PerformanceModel) {
    v.label(
        12.,
        154.,
        if m.hosted() {
            "Host transport · read only"
        } else {
            "Step = quarter · 4 ticks"
        },
        12.,
        SOFT,
    );
    v.label(
        12.,
        171.,
        clock_status(m.inspect().as_ref(), m.hosted()),
        11.,
        SOFT,
    );
}

fn machine_controls(v: &View<'_>, ui: &mut Ui, m: &mut impl PerformanceModel) {
    let mut c = m.controls();
    let before = c;
    v.label(12., 61., "Seed next restart", 13., SOFT);
    if m.hosted() {
        ui.put(
            v.rect(137., 48., 171., 26.),
            DragValue::new(&mut c.harmony.seed).range(0..=65535),
        );
    } else {
        ui.put(
            v.rect(137., 48., 171., 26.),
            DragValue::new(&mut c.harmony.seed),
        );
    }
    v.label(
        12.,
        83.,
        &seed_readout(m.inspect().as_ref(), c.harmony.seed),
        12.,
        SOFT,
    );
    for (i, len) in LENGTHS.into_iter().enumerate() {
        if button(
            v,
            ui,
            v.rect(12. + i as f32 * 37., 114., 34., 25.),
            &len.to_string(),
            c.harmony.length == len,
        ) {
            c.harmony.length = len;
        }
    }
    v.label(12., 105., "Physical length", 13., INK);
    v.label(12., 160., &format!("Base q  {:.3}", c.harmony.q), 13., INK);
    slider(
        v,
        ui,
        v.rect(18., 171., 282., 20.),
        "inversion",
        &mut c.harmony.q,
    );
    if button(
        v,
        ui,
        v.rect(12., 198., 105., 27.),
        "Lock q=0",
        c.harmony.locked,
    ) {
        c.harmony.locked = !c.harmony.locked;
    }
    if button(
        v,
        ui,
        v.rect(123., 198., 185., 27.),
        "Sine LFO · 32 pulses",
        c.harmony.lfo,
    ) {
        c.harmony.lfo = !c.harmony.lfo;
    }
    if c.harmony != before.harmony {
        m.command(Command::Set(before, c), 0.);
    }
}

fn machine_readout(v: &View<'_>, m: &impl PerformanceModel) {
    let snapshot = m.inspect();
    let last = snapshot
        .as_ref()
        .and_then(|i| i.harmony.as_ref())
        .and_then(|h| h.last.as_ref());
    let read = last
        .map(|t| {
            format!(
                "DAC {:03}  Gate {}  {:04X}",
                t.outputs.dac_byte,
                if t.outputs.gate { "on" } else { "off" },
                t.outputs.register_bits
            )
        })
        .unwrap_or_else(|| "DAC —   Gate —   Register —".into());
    v.label(12., 243., &read, 13., INK);
    let c = m.controls();
    let q = last
        .map(|t| t.outputs.inversion_probability)
        .or_else(|| (!m.hosted()).then_some(if c.harmony.locked { 0. } else { c.harmony.q }));
    let q = q.map_or_else(
        || "Last effective q —".to_owned(),
        |q| format!("Last effective q {q:.3}"),
    );
    v.label(12., 263., &q, 12., SOFT);
}

fn space_controls(v: &View<'_>, ui: &mut Ui, m: &mut impl PerformanceModel) {
    let mut c = m.controls();
    let before = c;
    for (i, (label, relation)) in ["1 class", "Semitone", "Root 5th"]
        .into_iter()
        .zip(RELATIONS)
        .enumerate()
    {
        if button(
            v,
            ui,
            v.rect(12. + i as f32 * 100., 51., 96., 28.),
            label,
            c.harmony.relation == relation,
        ) {
            c.harmony.relation = relation;
        }
    }
    v.label(12., 96., "Start chord · resets session", 13., SOFT);
    for (i, label) in LABELS.into_iter().enumerate() {
        if button(
            v,
            ui,
            v.rect(12. + i as f32 * 42., 107., 40., 26.),
            label,
            c.harmony.start == i,
        ) {
            c.harmony.start = i;
        }
    }
    let policy = if c.harmony.relation == DiatonicRelation::OneClassApart {
        "DAC <128: +2  ·  ≥128: −2"
    } else {
        "Index = floor(DAC × choices / 256)"
    };
    v.label(12., 153., policy, 12., INK);
    v.label(12., 171., "Gate off or no choices: hold", 12., SOFT);
    if c.harmony != before.harmony {
        m.command(Command::Set(before, c), 0.);
    }
}

fn walk_readout(v: &View<'_>, m: &impl PerformanceModel) {
    let Some(i) = m.inspect() else {
        v.label(12., 59., "Updating performance…", 15., SOFT);
        return;
    };
    let Some(snapshot) = i.harmony.as_ref() else {
        v.label(
            12.,
            59.,
            &format!(
                "Prepared {} · waiting for host",
                LABELS[i.controls.harmony.start]
            ),
            15.,
            SOFT,
        );
        return;
    };
    let index = snapshot.current;
    v.label(
        12.,
        59.,
        &format!(
            "Now  {} [{}]     Decisions  {} · dropped {}",
            LABELS[index], index, snapshot.decisions, snapshot.dropped
        ),
        15.,
        INK,
    );
    let choices = i.choices[..i.choice_count]
        .iter()
        .map(|&n| format!("{} [{n}]", LABELS[n]))
        .collect::<Vec<_>>()
        .join("  ·  ");
    v.label(
        12.,
        81.,
        &format!(
            "Choices now  {}",
            if choices.is_empty() { "none" } else { &choices }
        ),
        13.,
        SOFT,
    );
    let last = snapshot
        .last
        .as_ref()
        .map(|t| {
            format!(
                "Last  {} > {}  {:?}",
                LABELS[t.from], LABELS[t.to], t.reason
            )
        })
        .unwrap_or_else(|| "Last  —".into());
    v.label(12., 102., &last, 13., MINT);
    v.label(
        12.,
        122.,
        "Recent 8 · pulse / before > after / DAC / gate / reason",
        12.,
        SOFT,
    );
    for (n, t) in i.history.iter().flatten().enumerate() {
        let reason = match t.reason {
            Reason::Move => "move",
            Reason::GateHold => "gate hold",
            Reason::NoChoices => "no choices",
        };
        let line = format!(
            "{:>4}  {}>{}  {:02X}  {}  {}",
            t.sequence,
            LABELS[t.from],
            LABELS[t.to],
            t.outputs.dac_byte,
            if t.outputs.gate { "1" } else { "0" },
            reason
        );
        v.p.text(
            v.at(12. + (n / 4) as f32 * 292., 141. + (n % 4) as f32 * 17.),
            Align2::LEFT_CENTER,
            line,
            FontId::monospace(11. * v.z),
            INK,
        );
    }
}
