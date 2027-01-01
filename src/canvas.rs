use crate::colour::*;
use eframe::egui::*;

pub const STEP: f32 = 16.;
pub const DIVISIONS: i32 = 5;
pub const SIZE: Vec2 = vec2(STEP * 40., STEP * 23.);

pub struct Canvas {
    pub pan: Vec2,
    pub zoom: f32,
    pub block: Vec2,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.,
            block: Vec2::ZERO,
        }
    }
}

impl Canvas {
    pub fn centre(&mut self) {
        self.pan = -self.block * self.zoom;
    }
    pub fn zoom_at(&mut self, anchor: Vec2, zoom: f32) {
        let zoom = zoom.clamp(0.6, 2.5);
        self.pan = anchor + (self.pan - anchor) * (zoom / self.zoom);
        self.zoom = zoom;
    }
    pub fn drag_block(&mut self, delta: Vec2) {
        self.block += delta / self.zoom;
    }
    pub fn snapped(&self) -> Vec2 {
        (self.block / STEP).round() * STEP
    }
    pub fn paint(&self, painter: &Painter, area: Rect) -> Pos2 {
        painter.rect_filled(area, 0., PAPER);
        let origin = area.center() + self.pan - SIZE * self.zoom * 0.5;
        let spacing = STEP * self.zoom;
        for axis in 0..2 {
            let start = ((area.min[axis] - origin[axis]) / spacing).ceil() as i32;
            let end = ((area.max[axis] - origin[axis]) / spacing).floor() as i32;
            for i in start..=end {
                let mut line = [area.min, area.max];
                for point in &mut line {
                    point[axis] = origin[axis] + i as f32 * spacing;
                }
                let major = i % DIVISIONS == 0;
                painter.line_segment(line, Stroke::new(1_f32, if major { MAJOR } else { MINOR }));
            }
        }
        origin + self.snapped() * self.zoom
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snaps_both_directions_without_losing_fractional_motion() {
        let mut canvas = Canvas::default();
        canvas.zoom_at(Vec2::ZERO, 2.);
        canvas.drag_block(vec2(15., -15.));
        assert_eq!(canvas.snapped(), Vec2::ZERO);
        canvas.drag_block(vec2(2., -2.));
        assert_eq!(canvas.snapped(), vec2(16., -16.));
    }
    #[test]
    fn zoom_preserves_pointer_and_centre_recovers_module() {
        let mut canvas = Canvas::default();
        let point = vec2(110., -45.);
        canvas.pan = vec2(44., 32.);
        let anchor = point * canvas.zoom + canvas.pan;
        canvas.zoom_at(anchor, 1.5);
        assert!((point * canvas.zoom + canvas.pan - anchor).length() < 0.01);
        canvas.block = vec2(-32., 64.);
        canvas.centre();
        assert_eq!(canvas.block * canvas.zoom + canvas.pan, Vec2::ZERO);
    }
}
