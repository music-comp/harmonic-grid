// Exercise real egui input, hit regions, and snapping without opening a window.
use super::*;

#[derive(Default)]
struct Session {
    ctx: Context,
    grid: Grid,
}

impl Session {
    fn frame(&mut self, events: Vec<Event>) -> FullOutput {
        let input = RawInput {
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
    a.click(pos2(504., 485.));
    b.click(pos2(625., 27.));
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
    app.click(pos2(702., 27.));
    assert!(app.grid.study == Study::Palette);
    app.click(pos2(430., 27.));
    assert!(app.grid.study == Study::Recipe);
    assert_eq!(classes(&app), [1, 5, 7, 11]);
}

#[test]
fn neighbours_filter_rejects_out_of_catalogue_moves() {
    let mut app = Session::default();
    app.click(pos2(530., 27.));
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
    app.click(pos2(625., 27.));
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
