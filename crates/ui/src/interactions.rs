// Exercise real egui input, hit regions, and snapping without opening a window.
use super::*;

#[derive(Default)]
struct Session {
    ctx: Context,
    grid: Grid,
}

impl Session {
    fn frame(&mut self, events: Vec<Event>) -> FullOutput {
        self.frame_at(events, self.ctx.input(|i| i.time) + 1. / 60.)
    }
    fn frame_at(&mut self, events: Vec<Event>, time: f64) -> FullOutput {
        let input = RawInput {
            time: Some(time),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120., 720.))),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| self.grid.show(ui));
        // Headless input tests have no renderer to consume font texture uploads.
        output.textures_delta.clear();
        output
    }
    fn drag(&mut self, from: Pos2, to: Pos2) -> FullOutput {
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![button(from, true)]);
        self.frame(vec![Event::PointerMoved(to)]);
        self.frame(vec![button(to, false)])
    }
    fn click(&mut self, pos: Pos2) -> FullOutput {
        self.drag(pos, pos)
    }
}

#[test]
fn graph_paper_and_module_drag_independently() {
    let mut app = Session::default();
    app.grid.study = Study::Palette;
    app.drag(pos2(300., 209.), pos2(330., 188.));
    assert_eq!(app.grid.canvas.block, vec2(32., -16.));
    assert_eq!(app.grid.canvas.pan, Vec2::ZERO);
    app.drag(pos2(30., 135.), pos2(49., 151.));
    assert_eq!(app.grid.canvas.pan, vec2(19., 16.));
    app.click(pos2(1032., 27.));
    assert_eq!(app.grid.canvas.pan, -app.grid.canvas.block);
}

#[test]
fn pitch_slider_copy_and_reset() {
    let mut app = Session::default();
    app.grid.study = Study::Palette;
    app.click(pos2(400., 279.));
    assert!(!app.grid.module.active[0]);
    app.drag(pos2(601., 382.), pos2(720., 382.));
    assert_eq!(app.grid.module.palette.hue, 180.);
    assert_eq!(app.grid.canvas.pan, Vec2::ZERO);
    let output = app.click(pos2(596., 300.));
    assert!(
        output.platform_output.commands.iter().any(
            |cmd| matches!(cmd,OutputCommand::CopyText(s) if s.starts_with('#') && s.len()==7)
        )
    );
    app.click(pos2(816., 210.));
    assert_eq!(app.grid.module.palette.hue, 18.);
    assert!(app.grid.module.active[0]);
}

#[test]
fn zoom_and_fullscreen_controls() {
    let mut app = Session::default();
    app.click(pos2(984., 27.));
    assert_eq!(app.grid.canvas.zoom, 1.1);
    let output = app.click(pos2(1087., 27.));
    assert!(
        output.viewport_output[&ViewportId::ROOT]
            .commands
            .iter()
            .any(|cmd| matches!(cmd, ViewportCommand::Fullscreen(true)))
    );
}

#[test]
fn embedded_instances_keep_separate_edits_and_leave_fullscreen_to_host() {
    let embedded = || Session {
        grid: Grid::embedded(),
        ..Session::default()
    };
    let mut a = embedded();
    let mut b = embedded();
    a.grid.select_study(Study::Recipe);
    a.click(pos2(504., 485.));
    b.click(pos2(568., 27.));
    assert!(a.grid.patch.sharp && !b.grid.patch.sharp);
    assert!(a.grid.study == Study::Recipe && b.grid.study == Study::Rhythm);
    let output = a.frame(vec![Event::Key {
        key: Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(
        !output.viewport_output[&ViewportId::ROOT]
            .commands
            .iter()
            .any(|cmd| matches!(cmd, ViewportCommand::Fullscreen(_)))
    );
}

#[test]
fn changing_recipe_and_switching_studies_retains_controls() {
    let mut app = Session::default();
    app.grid.select_study(Study::Recipe);
    app.click(pos2(504., 485.));
    assert!(app.grid.patch.sharp);
    let classes = |app: &Session| {
        let patch = &app.grid.patch;
        patch.recipe.notes(patch.sharp).map(|note| note.class)
    };
    assert_eq!(classes(&app), [1, 4, 8, 11]);
    app.click(pos2(313., 298.));
    assert_eq!(classes(&app), [1, 5, 8, 0]);
    app.click(pos2(486., 298.));
    assert_eq!(classes(&app), [1, 5, 7, 11]);
    app.click(pos2(635., 27.));
    assert!(app.grid.study == Study::Palette);
    app.click(pos2(387., 27.));
    assert!(app.grid.study == Study::Recipe);
    assert_eq!(classes(&app), [1, 5, 7, 11]);
}

#[test]
fn neighbours_filter_rejects_out_of_catalogue_moves() {
    let mut app = Session::default();
    app.click(pos2(483., 27.));
    assert!(app.grid.study == Study::Neighbours);
    app.click(pos2(478., 339.));
    assert_eq!(app.grid.patch.neighbours.movement, Some((0, 1)));
    app.click(pos2(320., 297.));
    app.click(pos2(478., 339.));
    assert_eq!(app.grid.patch.neighbours.movement, None);
    app.click(pos2(320., 443.));
    assert_eq!(
        app.grid.patch.neighbours.notes().map(|n| n.class),
        [2, 5, 9, 11]
    );
    app.click(pos2(490., 485.));
    assert_eq!(app.grid.patch.neighbours.movement, None);
}

#[test]
fn rhythm_buttons_wrap_and_retain_pulses() {
    let mut app = Session::default();
    app.click(pos2(568., 27.));
    assert!(app.grid.study == Study::Rhythm);
    assert_eq!(app.grid.patch.rhythm.hits(), [0, 4, 7, 10, 13]);
    app.click(pos2(439., 488.));
    assert_eq!(app.grid.patch.rhythm.rotation, 15);
    app.click(pos2(439., 456.));
    assert_eq!(app.grid.patch.rhythm.rotation, 0);
    assert_eq!(app.grid.patch.rhythm.steps, 15);
    app.click(pos2(515., 424.));
    assert_eq!(app.grid.patch.rhythm.pulses, 6);
    assert_eq!(app.grid.canvas.pan, Vec2::ZERO);
}

#[test]
fn grips_move_separately_and_centre_as_a_pair() {
    let mut app = Session::default();
    app.grid.select_study(Study::Recipe);
    app.drag(pos2(275., 248.), pos2(245., 270.));
    assert_eq!(app.grid.canvas.block, vec2(-32., 16.));
    assert_eq!(app.grid.patch.output_offset, Vec2::ZERO);
    app.drag(pos2(642., 248.), pos2(693., 212.));
    assert_eq!(app.grid.patch.output_offset, vec2(48., -32.));
    assert_eq!(app.grid.canvas.pan, Vec2::ZERO);
    app.click(pos2(1032., 27.));
    assert_eq!(app.grid.canvas.pan, vec2(-8., 8.));
    app.click(pos2(984., 27.));
    app.drag(pos2(230., 244.), pos2(249., 280.));
    assert_eq!(app.grid.canvas.block, vec2(-16., 48.));
}

#[test]
fn walk_controls_trace_and_circle_follow_real_pointer() {
    let mut app = Session::default();
    assert!(app.grid.study == Study::Walk);
    for expected in [3, 5, 3, 3] {
        app.click(pos2(197., 167.));
        assert_eq!(app.grid.walk.engine.current_index(), expected);
    }
    assert_eq!(app.grid.walk.engine.snapshot().decisions, 4);
    assert_eq!(
        app.grid.walk.engine.event(3).unwrap().reason,
        crate::walk::Reason::GateHold
    );
    app.click(pos2(272., 167.));
    assert_eq!(app.grid.walk.engine.snapshot().decisions, 0);
    app.click(pos2(574., 226.)); // length 8
    assert_eq!(app.grid.walk.length, 8);
    app.click(pos2(424., 312.)); // lock
    assert!(app.grid.walk.locked);
    app.click(pos2(560., 312.)); // LFO
    assert!(app.grid.walk.lfo && app.grid.walk.effective_q() == 0.);
    app.click(pos2(510., 281.)); // base q slider
    assert!(app.grid.walk.q > 0.4 && app.grid.walk.q < 0.6);
    app.click(pos2(868., 165.)); // Semitone
    assert_eq!(app.grid.walk.relation, crate::walk::RELATIONS[1]);
    app.click(pos2(752., 220.)); // C start
    assert_eq!(app.grid.walk.start, 0);
    app.click(pos2(197., 167.));
    assert_eq!(
        app.grid.walk.engine.event(0).unwrap().reason,
        crate::walk::Reason::NoChoices
    );
    app.click(pos2(125., 167.)); // start
    assert!(app.grid.walk.running);
    app.click(pos2(125., 167.)); // stop
    assert!(!app.grid.walk.running);
}

#[test]
fn walk_tab_keyboard_layout_and_embedded_instances_are_independent() {
    let mut a = Session {
        grid: Grid::embedded(),
        ..Session::default()
    };
    let b = Grid::embedded();
    a.drag(pos2(130., 122.), pos2(162., 138.));
    a.click(pos2(197. + 32., 167. + 16.));
    assert_eq!(a.grid.walk.engine.snapshot().decisions, 1);
    assert_eq!(b.walk.engine.snapshot().decisions, 0);
    a.click(pos2(157., 183.)); // moved start
    assert!(a.grid.walk.running);
    a.click(pos2(387., 27.));
    assert!(a.grid.study == Study::Recipe && !a.grid.walk.running);
    a.frame(vec![Event::Key {
        key: Key::Num5,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(a.grid.study == Study::Walk);
    assert_eq!(a.grid.walk.engine.snapshot().decisions, 1);
    let out = a.frame(vec![Event::Key {
        key: Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(
        !out.viewport_output[&ViewportId::ROOT]
            .commands
            .iter()
            .any(|c| matches!(c, ViewportCommand::Fullscreen(_)))
    );
}

#[test]
fn automatic_frame_draws_new_machine_and_walk_readouts_together() {
    let mut app = Session::default();
    app.grid.walk.start(0.);
    app.frame_at(vec![], 10.);
    for i in 1..4 {
        app.frame_at(vec![], 10. + i as f64 * 0.125);
    }
    let output = app.frame_at(vec![], 10.5);
    assert_eq!(app.grid.walk.engine.current_index(), 3);
    let labels: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(t) => Some(t.galley.job.text.as_str()),
            _ => None,
        })
        .collect();
    assert!(labels.iter().any(|s| s.contains("DAC 063")));
    assert!(labels.iter().any(|s| s.contains("Now  Fmaj7 [3]")));
    assert!(labels.contains(&"Fmaj7"));
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn seed_editor_owns_numeric_keys_until_restart() {
    let mut app = Session::default();
    app.frame(vec![]);
    app.click(pos2(582., 161.));
    app.click(pos2(582., 161.));
    assert!(app.ctx.egui_wants_keyboard_input());
    app.frame(vec![key(Key::A, Modifiers::COMMAND)]);
    for digit in ["1", "2", "3", "4", "5"] {
        let k = match digit {
            "1" => Key::Num1,
            "2" => Key::Num2,
            "3" => Key::Num3,
            "4" => Key::Num4,
            _ => Key::Num5,
        };
        app.frame(vec![key(k, Modifiers::NONE), Event::Text(digit.into())]);
        assert!(app.grid.study == Study::Walk);
    }
    let out = app.frame(vec![key(Key::F, Modifiers::NONE)]);
    assert!(
        !out.viewport_output[&ViewportId::ROOT]
            .commands
            .iter()
            .any(|c| matches!(c, ViewportCommand::Fullscreen(_)))
    );
    app.frame(vec![key(Key::Enter, Modifiers::NONE)]);
    assert_eq!(app.grid.walk.seed, 12345);
    assert_eq!(app.grid.walk.active_seed, 42);
    app.click(pos2(272., 167.));
    assert_eq!(app.grid.walk.active_seed, 12345);
    app.click(pos2(30., 135.));
    assert!(!app.ctx.egui_wants_keyboard_input());
    app.frame(vec![key(Key::Num2, Modifiers::NONE)]);
    assert!(app.grid.study == Study::Neighbours);
}

#[test]
fn narrow_toolbar_keeps_last_tab_and_zoom_out_separate() {
    let mut app = Session::default();
    app.grid.study = Study::Palette;
    let mut frame = |events| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(680., 490.))),
            events,
            ..Default::default()
        };
        let mut out = app.ctx.run_ui(input, |ui| app.grid.show(ui));
        out.textures_delta.clear();
    };
    let click = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(vec![]);
    frame(vec![
        Event::PointerMoved(pos2(410., 27.)),
        click(pos2(410., 27.), true),
    ]);
    frame(vec![click(pos2(410., 27.), false)]);
    assert!(app.grid.study == Study::Walk);
    let input = |events| RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(680., 490.))),
        events,
        ..Default::default()
    };
    for events in [
        vec![
            Event::PointerMoved(pos2(440., 27.)),
            click(pos2(440., 27.), true),
        ],
        vec![click(pos2(440., 27.), false)],
    ] {
        let mut out = app.ctx.run_ui(input(events), |ui| app.grid.show(ui));
        out.textures_delta.clear();
    }
    assert_eq!(app.grid.canvas.zoom, 0.9);
}

#[test]
fn rhythm_sockets_connect_fanout_disconnect_reset_and_edit() {
    use harmonic_grid_engine::{Destination, PulseKind, SourceId};
    let mut app = Session::default();
    app.frame(vec![]);
    app.click(pos2(585., 481.));
    assert!(app.grid.rhythm_view.open);
    app.frame(vec![]);
    let [sources, dests] = app.grid.rhythm_view.sockets.unwrap();
    let source = SourceId::new(1).unwrap();
    app.click(sources[1].center());
    app.click(dests[0].center());
    app.click(dests[1].center());
    assert_eq!(
        app.grid.walk.engine.route(Destination::Harmony).unwrap(),
        Some(source)
    );
    assert_eq!(
        app.grid
            .walk
            .engine
            .route(Destination::Articulation)
            .unwrap(),
        Some(source)
    );
    app.drag(sources[2].center(), dests[4].center());
    assert_eq!(
        app.grid.walk.engine.route(Destination::Voice(2)).unwrap(),
        Some(SourceId::new(2).unwrap())
    );
    app.click(pos2(dests[0].right() - 14., dests[0].center().y));
    assert_eq!(
        app.grid.walk.engine.route(Destination::Harmony).unwrap(),
        None
    );
    assert_eq!(
        app.grid
            .walk
            .engine
            .route(Destination::Articulation)
            .unwrap(),
        Some(source)
    );
    app.click(sources[1].center());
    let origin = sources[0].min - vec2(8., 24.);
    let rotate = origin + vec2(490., 283.);
    app.click(rotate);
    app.click(rotate);
    let key = |key, modifiers| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    app.frame(vec![key(Key::A, Modifiers::COMMAND)]);
    app.frame(vec![
        key(Key::Num3, Modifiers::NONE),
        Event::Text("3".into()),
    ]);
    app.frame(vec![key(Key::Enter, Modifiers::NONE)]);
    assert_eq!(
        app.grid.walk.engine.source(source).kind,
        PulseKind::Euclidean {
            pulses: 1,
            steps: 16,
            rotation: 3
        }
    );
    app.click(origin + vec2(190., 361.));
    assert!(
        Destination::ALL
            .into_iter()
            .all(|d| app.grid.walk.engine.route(d).unwrap().is_none())
    );
}

#[test]
fn voice_monitor_controls_restart_with_active_seed_and_show_real_lanes() {
    use harmonic_grid_engine::{Register, VoicingMode};
    let mut app = Session::default();
    app.grid.open_rhythms();
    app.frame(vec![]);
    let [sources, _] = app.grid.rhythm_view.sockets.unwrap();
    let origin = sources[0].min - vec2(8., 24.);
    app.grid.walk.seed = 99;
    app.grid.walk.step(0.);
    app.click(origin + vec2(270., 432.)); // Open
    let state = app.grid.walk.voices.snapshot();
    assert_eq!(state.mode, VoicingMode::Open);
    assert_eq!(state.current, [48, 53, 57, 62]);
    assert_eq!(state.subdivision, None);
    assert_eq!((app.grid.walk.seed, app.grid.walk.active_seed), (99, 42));
    app.click(origin + vec2(72., 462.)); // C0–C2
    let state = app.grid.walk.voices.snapshot();
    assert_eq!(state.register, Register::new(12).unwrap());
    assert_eq!(state.current, [12, 17, 21, 26]);
    app.grid.walk.restart();
    assert_eq!(app.grid.walk.active_seed, 99);
}

#[test]
fn renderer_controls_drive_real_preview_ownership_and_panic() {
    use harmonic_grid_engine::{Duration, RenderStatus};
    let mut app = Session::default();
    app.grid.open_renderer();
    app.frame(vec![]);
    let origin = app.grid.renderer_view.area.unwrap().min;
    let state = app.grid.walk.renderer.snapshot();
    assert_eq!(state.status, RenderStatus::Running);
    assert!(state.owned.iter().all(Option::is_some));
    assert_eq!(app.grid.walk.events.total(), 4);
    app.click(origin + vec2(55., 152.)); // opt in to unchanged retrigger
    assert!(app.grid.walk.renderer.config().retrigger);
    app.click(origin + vec2(55., 115.)); // finite duration
    assert_eq!(
        app.grid.walk.renderer.config().duration,
        Duration::Millis(250)
    );
    app.click(origin + vec2(245., 42.)); // panic
    assert_eq!(
        app.grid.walk.renderer.snapshot().status,
        RenderStatus::Stopped
    );
    assert!(
        app.grid
            .walk
            .renderer
            .snapshot()
            .owned
            .iter()
            .all(Option::is_none)
    );
    app.click(origin + vec2(55., 42.)); // start
    assert!(app.grid.walk.running);
    assert_eq!(
        app.grid.walk.renderer.snapshot().status,
        RenderStatus::Running
    );
}
