//! Registered target and stable-lane monitor in the rhythm patch.
use crate::{
    colour::*,
    walk::{LABELS, WalkPatch},
};
use egui::*;
use harmonic_grid_engine::{Register, VoicingMode};

fn pitch(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(key % 12)],
        i16::from(key / 12) - 1
    )
}

pub(crate) fn draw(ui: &mut Ui, origin: Pos2, patch: &mut WalkPatch, renderer_open: &mut bool) {
    let r = |x, y, w, h| Rect::from_min_size(origin + vec2(x, y), vec2(w, h));
    let p = ui.painter().clone();
    let label = |x, y, s: &str, colour| {
        p.text(
            origin + vec2(x, y),
            Align2::LEFT_CENTER,
            s,
            FontId::proportional(13.),
            colour,
        );
    };
    p.line_segment(
        [origin + vec2(8., 1.), origin + vec2(612., 1.)],
        Stroke::new(1., BORDER),
    );
    let state = patch.voices.snapshot();
    label(
        8.,
        16.,
        &format!(
            "Voices · current > target · {} [{}] · subdivision {}",
            LABELS[state.member],
            state.member,
            state.subdivision.map_or("—".into(), |n| n.to_string())
        ),
        INK,
    );
    for (i, (name, mode)) in [
        ("Root position", VoicingMode::RootPosition),
        ("Close", VoicingMode::Close),
        ("Open", VoicingMode::Open),
    ]
    .into_iter()
    .enumerate()
    {
        if ui
            .put(
                r(8. + i as f32 * 105., 29., 100., 25.),
                Button::new(name).selected(state.mode == mode),
            )
            .clicked()
        {
            patch.configure_voices(mode, state.register);
        }
    }
    if ui
        .put(
            r(440., 29., 172., 25.),
            Button::new("Renderer controls").selected(*renderer_open),
        )
        .clicked()
    {
        *renderer_open = !*renderer_open;
    }
    label(8., 72., "Window", SOFT);
    for i in 0..7 {
        let low = 12 + i * 12;
        let register = Register::new(low).expect("octave in range");
        let name = format!("C{}–C{}", i, i + 2);
        if ui
            .put(
                r(68. + f32::from(i) * 78., 59., 74., 25.),
                Button::new(name).selected(state.register == register),
            )
            .clicked()
        {
            patch.configure_voices(patch.voices.snapshot().mode, register);
        }
    }
    let state = patch.voices.snapshot();
    for i in 0..4 {
        let x = 8. + i as f32 * 152.;
        p.rect_filled(r(x, 91., 145., 61.), 4., PANEL);
        label(
            x + 6.,
            103.,
            &format!(
                "V{}  {} > {}",
                i + 1,
                pitch(state.current[i]),
                pitch(state.target[i])
            ),
            INK,
        );
        let render = patch.renderer.snapshot();
        let gate = render.owned[i].map_or_else(
            || "Gate off".to_owned(),
            |o| format!("Gate {}", pitch(o.note.key)),
        );
        let pending = render.pending[i].map_or(String::new(), |p| format!(" · @{}", p.sample));
        label(x + 6., 143., &format!("{gate}{pending}"), SOFT);
        label(
            x + 6.,
            123.,
            if state.waiting[i] {
                "Waiting"
            } else {
                "Aligned"
            },
            if state.waiting[i] {
                Color32::from_rgb(255, 207, 101)
            } else {
                SOFT
            },
        );
    }
    label(
        8.,
        165.,
        if state.intent[1] {
            "Articulation pulse · rendered preview · silent"
        } else {
            "Silent gates · circle shows target · contrary motion / constraints future"
        },
        SOFT,
    );
}
