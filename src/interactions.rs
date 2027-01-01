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
        self.ctx.run(input, |ctx| self.grid.show(ctx))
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
