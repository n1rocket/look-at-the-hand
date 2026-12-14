use crate::model::{Animation, Effect, Facing, SIZES, Settings};
use resvg::{
    tiny_skia::{Color, FillRule, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform},
    usvg,
};

pub struct Art {
    hand: usvg::Tree,
    accent: [u8; 3],
}

pub struct Frame {
    pub pixels: Pixmap,
    pub hot_x: i32,
    pub hot_y: i32,
}

impl Frame {
    #[cfg(not(target_os = "macos"))]
    pub fn bgra(&self) -> Vec<u8> {
        let mut bytes = self.pixels.data().to_vec();
        for p in bytes.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
        bytes
    }
}

const INK: [u8; 3] = [27, 32, 55];
const WHITE: [u8; 3] = [255, 255, 255];

fn paint([r, g, b]: [u8; 3], alpha: u8) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(r, g, b, alpha));
    paint
}

fn ring(
    canvas: &mut Pixmap,
    center: (f32, f32),
    radius: f32,
    width: f32,
    color: [u8; 3],
    opacity: u8,
) {
    let path = PathBuilder::from_circle(center.0, center.1, radius).unwrap();
    canvas.stroke_path(
        &path,
        &paint(color, opacity),
        &Stroke {
            width,
            ..Default::default()
        },
        Transform::identity(),
        None,
    );
}

// A stationary highlight keeps the same target and lifetime without flashing or bouncing.
fn still_frame(prefs: Settings, phase: Option<Animation>) -> Option<Animation> {
    phase.map(|mut a| {
        if prefs.reduced_motion {
            a.phase = match a.effect {
                Effect::Left => 0.08,
                Effect::Right => 0.25,
                Effect::Attention => 0.0,
            };
        }
        a
    })
}

impl Art {
    pub fn new(color: usize) -> Self {
        let (glint, base, shade, accent) = match color {
            1 => ("#71edbe", "#0bb981", "#007955", [11, 185, 129]),
            2 => ("#8bcaff", "#377dff", "#2253c9", [55, 125, 255]),
            _ => ("#ff9679", "#ff553b", "#cf3229", [255, 85, 59]),
        };
        let svg = include_str!("../assets/hand.svg")
            .replace("#ff9679", glint)
            .replace("#ff553b", base)
            .replace("#cf3229", shade);
        Self {
            hand: usvg::Tree::from_str(&svg, &usvg::Options::default()).expect("SVG integrado"),
            accent,
        }
    }

    // Only the burst needs new pixels on every frame. Normal tracking just moves a native surface.
    pub fn frame(&self, prefs: Settings, facing: Facing, phase: Option<Animation>) -> Frame {
        let scale = SIZES[prefs.size];
        let pad = if phase.is_some() && prefs.wide {
            138
        } else {
            82
        };
        let width = pad + (scale * 350.0) as u32 + 52;
        let height = (pad + (scale * 166.0) as u32 + 62).max(2 * pad);
        let x = if facing.left { width - pad } else { pad };
        let y = if facing.up { height - pad } else { pad };
        let mut pixels = Pixmap::new(width, height).unwrap();
        self.draw(
            &mut pixels,
            (x as f32, y as f32),
            facing,
            scale,
            still_frame(prefs, phase),
            if prefs.wide { 94.0 } else { 39.0 },
        );
        Frame {
            pixels,
            hot_x: x as i32,
            hot_y: y as i32,
        }
    }

    pub fn preview(&self, prefs: Settings, phase: Option<Animation>) -> Pixmap {
        let mut pixels = Pixmap::new(500, 192).unwrap();
        let scale = [0.59, 0.76, 0.88][prefs.size];
        let x = (490.0 - 335.0 * scale) * 0.5;
        let y = 96.0 - scale * 46.0;
        if phase.is_none() {
            let r = if prefs.wide { 35.0 } else { 21.0 };
            ring(&mut pixels, (x, y), r, 2.0, INK, 95);
            self.rays(&mut pixels, (x, y), r + 5.0, 11.0, 255);
        }
        self.draw(
            &mut pixels,
            (x, y),
            Facing::default(),
            scale,
            still_frame(prefs, phase),
            if prefs.wide { 31.0 } else { 15.0 },
        );
        pixels
    }

    fn rays(&self, pixels: &mut Pixmap, (x, y): (f32, f32), radius: f32, length: f32, opacity: u8) {
        let mut path = PathBuilder::new();
        for i in 0..10 {
            let angle = i as f32 * std::f32::consts::TAU / 10.0 - 0.28;
            let (s, c) = angle.sin_cos();
            let outer = radius + length * if i % 2 == 0 { 0.65 } else { 1.0 };
            path.move_to(x + radius * c, y + radius * s);
            path.line_to(x + outer * c, y + outer * s);
        }
        let path = path.finish().unwrap();
        for (color, width) in [(WHITE, 6.3), (INK, 3.8)] {
            pixels.stroke_path(
                &path,
                &paint(color, opacity),
                &Stroke {
                    width,
                    line_cap: LineCap::Round,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
    }

    fn brackets(&self, pixels: &mut Pixmap, (x, y): (f32, f32), spread: f32, t: f32) {
        let r = 13.0
            + spread
                * (0.50
                    + 0.45 * (1.0 - t).powi(5)
                    + 0.12 * (std::f32::consts::TAU * 2.0 * t).cos());
        let mut path = PathBuilder::new();
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                path.move_to(x + a * r * 0.43, y + b * r);
                path.line_to(x + a * r, y + b * r);
                path.line_to(x + a * r, y + b * r * 0.43);
            }
        }
        let path = path.finish().unwrap();
        let opacity = ((1.0 - t) * 950.0).min(255.0) as u8;
        for (color, width) in [(WHITE, 10.0), (INK, 7.0), ([164, 103, 255], 4.0)] {
            pixels.stroke_path(
                &path,
                &paint(color, opacity),
                &Stroke {
                    width,
                    line_cap: LineCap::Round,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
    }

    fn impact(&self, pixels: &mut Pixmap, (x, y): (f32, f32), spread: f32, step: f32) {
        let flash = (1.0 - 2.5 * step).max(0.0);
        if flash == 0.0 {
            return;
        }
        let radius = 12.0 + spread * (1.0 - 0.46 * flash);
        let mut star = PathBuilder::new();
        for i in 0..20 {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 20.0).sin_cos();
            let r = if i % 2 == 0 { radius } else { radius * 0.57 };
            if i == 0 {
                star.move_to(x + r * c, y + r * s);
            } else {
                star.line_to(x + r * c, y + r * s);
            }
        }
        star.close();
        let star = star.finish().unwrap();
        for (color, width) in [(WHITE, 6.0), (INK, 3.5)] {
            pixels.stroke_path(
                &star,
                &paint(color, (245.0 * flash) as u8),
                &Stroke {
                    width,
                    line_join: resvg::tiny_skia::LineJoin::Round,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
        pixels.fill_path(
            &star,
            &paint([255, 202, 39], (240.0 * flash) as u8),
            FillRule::EvenOdd,
            Transform::identity(),
            None,
        );
        self.rays(pixels, (x, y), radius + 5.0, 12.0, (255.0 * flash) as u8);
    }

    fn draw(
        &self,
        pixels: &mut Pixmap,
        center: (f32, f32),
        facing: Facing,
        scale: f32,
        phase: Option<Animation>,
        spread: f32,
    ) {
        let (x, y) = center;
        let mut pull = 0.0;
        let mut lift = 0.0;
        let mut tilt = 0.0;
        if let Some(Animation { effect, phase: t }) = phase {
            match effect {
                Effect::Right => {
                    self.brackets(pixels, center, spread, t);
                    tilt = -0.15 * (t * std::f32::consts::TAU * 2.0).sin().abs() * (1.0 - t);
                }
                Effect::Attention => {
                    let step = (t * 6.0).fract();
                    // Gravity-like arc between successive contacts. Finish at rest.
                    let arc = 4.0 * step * (1.0 - step);
                    lift = arc * if spread < 39.0 { 31.0 } else { 51.0 };
                    tilt = 0.085 * arc;
                    pull = -5.0 * (1.0 - arc);
                    self.impact(pixels, center, spread, step);
                }
                Effect::Left => {
                    let step = (t * 3.0).fract();
                    let fade = (1.0 - step).powf(0.65);
                    let r = 15.0 + (1.0 - (1.0 - step).powi(2)) * spread;
                    ring(pixels, center, r, 9.0, WHITE, (242.0 * fade) as u8);
                    ring(pixels, center, r, 6.0, INK, (255.0 * fade) as u8);
                    ring(pixels, center, r, 3.6, self.accent, (255.0 * fade) as u8);
                    self.rays(pixels, center, r + 8.0, 17.0, (255.0 * fade) as u8);
                    pull = 20.0 * (std::f32::consts::PI * step).sin().powi(2);
                }
            }
        }
        ring(pixels, center, 8.0, 6.0, WHITE, 240);
        ring(pixels, center, 8.0, 3.2, INK, 255);
        let dot = PathBuilder::from_circle(x, y, 4.0).unwrap();
        pixels.fill_path(
            &dot,
            &paint(self.accent, 255),
            FillRule::Winding,
            Transform::identity(),
            None,
        );

        // Align the end of the index finger in the SVG with the target, keeping the hit point clear.
        let sx = if facing.left { -1.0 } else { 1.0 };
        let sy = if facing.up { -1.0 } else { 1.0 };
        let (s, c) = (0.353_f32 + pull * 0.0015 + tilt).sin_cos();
        let tx = x + sx * ((16.0 + pull) * c - scale * (7.0 * c - 53.0 * s));
        let ty = y + sy * (-lift + (16.0 + pull) * s - scale * (7.0 * s + 53.0 * c));
        let transform = Transform::from_row(
            sx * scale * c,
            sy * scale * s,
            -sx * scale * s,
            sy * scale * c,
            tx,
            ty,
        );
        resvg::render(&self.hand, transform, &mut pixels.as_mut());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reduced_motion_has_identical_pixels_at_different_times() {
        let art = Art::new(0);
        let prefs = Settings {
            reduced_motion: true,
            ..Settings::default()
        };
        for effect in [Effect::Left, Effect::Right, Effect::Attention] {
            let frame = |phase| art.preview(prefs, Some(Animation { effect, phase }));
            assert_eq!(frame(0.01).data(), frame(0.78).data());
            assert_ne!(frame(0.01).data(), art.preview(prefs, None).data());
        }
    }

    #[test]
    fn hotspot_and_transparency_survive_all_flips_and_sizes() {
        for size in 0..3 {
            let art = Art::new(size);
            for (left, up) in [(false, false), (false, true), (true, false), (true, true)] {
                for phase in [
                    None,
                    Some(Animation {
                        effect: Effect::Left,
                        phase: 0.16,
                    }),
                    Some(Animation {
                        effect: Effect::Right,
                        phase: 0.0,
                    }),
                    Some(Animation {
                        effect: Effect::Attention,
                        phase: 0.0,
                    }),
                    Some(Animation {
                        effect: Effect::Attention,
                        phase: 1.0 / 12.0,
                    }),
                ] {
                    let frame = art.frame(
                        Settings {
                            size,
                            color: size,
                            wide: true,
                            ..Settings::default()
                        },
                        Facing { left, up },
                        phase,
                    );
                    let p = frame.pixels;
                    let tip = p.pixel(frame.hot_x as u32, frame.hot_y as u32).unwrap();
                    assert_eq!(tip.alpha(), 255);
                    assert_eq!(p.pixel(0, 0).unwrap().alpha(), 0);
                    assert!(p.pixels().iter().filter(|px| px.alpha() > 200).count() > 4000);
                    let w = p.width() as usize;
                    assert!(
                        p.pixels()[..w]
                            .iter()
                            .chain(&p.pixels()[p.pixels().len() - w..])
                            .all(|p| p.alpha() == 0)
                    );
                    for row in p.pixels().chunks_exact(p.width() as usize) {
                        assert_eq!(row[0].alpha() + row[row.len() - 1].alpha(), 0);
                    }
                }
            }
        }
    }
}
