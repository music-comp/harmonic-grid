//! OKLCH in, display-ready sRGB out. Keep lightness and hue while fitting chroma.
use eframe::egui::Color32;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub hue: f32,
    pub lightness: f32,
    pub chroma: f32,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            hue: 18.,
            lightness: 0.79,
            chroma: 0.16,
        }
    }
}

impl Palette {
    pub fn colour(self, index: usize) -> Color32 {
        let angle = self.hue + 30. * index as f32;
        oklch(self.lightness, self.chroma, angle)
    }
}

fn linear(lightness: f32, a: f32, b: f32) -> [f32; 3] {
    let l = (lightness + 0.39633778 * a + 0.21580376 * b).powi(3);
    let m = (lightness - 0.105561346 * a - 0.06385417 * b).powi(3);
    let s = (lightness - 0.08948418 * a - 1.2914855 * b).powi(3);
    [
        4.0767417 * l - 3.3077116 * m + 0.23096994 * s,
        -1.268438 * l + 2.6097574 * m - 0.34131938 * s,
        -0.0041960863 * l - 0.7034186 * m + 1.7076147 * s,
    ]
}

pub fn oklch(lightness: f32, chroma: f32, hue: f32) -> Color32 {
    let (sin, cos) = hue.to_radians().sin_cos();
    let rgb = |c| linear(lightness, cos * c, sin * c);
    let mut low = 0.;
    let mut high = chroma;
    let mut c = chroma;
    // Stop at the sRGB boundary instead of clipping individual channels.
    for _ in 0..14 {
        if rgb(c).iter().all(|v| (0.0..=1.0).contains(v)) {
            low = c;
            if low == high {
                break;
            }
        } else {
            high = c;
        }
        c = (low + high) * 0.5;
    }
    let [r, g, b] = rgb(low).map(|v| {
        let encoded = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        };
        (encoded * 255.).round() as u8
    });
    Color32::from_rgb(r, g, b)
}

pub const PAPER: Color32 = Color32::from_rgb(14, 17, 24);
pub const MINOR: Color32 = Color32::from_rgb(24, 29, 39);
pub const MAJOR: Color32 = Color32::from_rgb(36, 43, 56);
pub const PANEL: Color32 = Color32::from_rgb(29, 35, 47);
pub const HEAD: Color32 = Color32::from_rgb(39, 46, 61);
pub const BORDER: Color32 = Color32::from_rgb(111, 125, 148);
pub const INK: Color32 = Color32::from_rgb(239, 243, 251);
pub const SOFT: Color32 = Color32::from_rgb(176, 189, 210);

#[cfg(test)]
mod tests {
    use super::*;
    fn luminance(c: Color32) -> f32 {
        let [r, g, b] = [c.r(), c.g(), c.b()].map(|x| {
            let x = x as f32 / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        });
        r * 0.2126 + g * 0.7152 + b * 0.0722
    }
    #[test]
    fn check_contrast() {
        let ratio = |fg, bg| (luminance(fg) + 0.05) / (luminance(bg) + 0.05);
        for (fg, bg, limit) in [
            (SOFT, HEAD, 4.5),
            (INK, HEAD, 4.5),
            (BORDER, MAJOR, 3.),
            (BORDER, PANEL, 3.),
        ] {
            println!("{fg:?} on {bg:?} {:.2}", ratio(fg, bg));
            assert!(ratio(fg, bg) >= limit);
        }
        let mut minimum = f32::INFINITY;
        for h in 0..360 {
            for l in 70..=90 {
                for c in [0.0, 0.05, 0.10, 0.15, 0.20, 0.25] {
                    let colour = oklch(l as f32 / 100., c, h as f32);
                    minimum = minimum.min(ratio(colour, PANEL));
                }
            }
        }
        println!("Minimum sampled accent on panel {minimum:.2}");
        assert!(minimum >= 4.5);
    }
    #[test]
    fn reference_colours() {
        assert_eq!(oklch(0., 0., 0.), Color32::BLACK);
        assert_eq!(oklch(1., 0., 0.), Color32::WHITE);
        assert_eq!(oklch(0.627955, 0.257683, 29.234), Color32::RED);
        assert_eq!(Palette::default().colour(0), Palette::default().colour(12));
    }
}
