// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The sphere of digits at the top of an [`OtpCard`](super::OtpCard): EasyUI's `<canvas>` simulation, stepped and
//! painted once a frame.

use std::f64::consts::{PI, TAU};
use std::time::Instant;

use gpui::{
    BorderStyle, Bounds, ContentMask, FontWeight, Hsla, LineCap, PathBuilder, PathStyle, Pixels, SharedString,
    StrokeOptions, Window, bounds, font, point, px, quad, size, transparent_black,
};

use super::OtpCardStatus;
use crate::canvas_2d::{self, Ellipse, Gradient, Mix};
use crate::overlay::arc_points;
use crate::vector::{self, Glyph};

/// How far below the middle of the em square the baseline is, in em: canvas's `textBaseline = "middle"` for Geist
/// (`measureText` on easyui.site).
const MIDDLE: f32 = 0.273_125;

/// EasyUI's `createRng`: seeded, so that the digits start at the same places every time.
fn seeded(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(s) / 4_294_967_296.
    }
}

/// A digit of the sphere.
#[derive(Clone, Copy, Debug)]
struct Digit {
    theta: f32,
    phi: f32,
    /// How far from the center it is, in radii.
    shell: f32,
    twist: f32,
    speed: f32,
    size: f32,
    digit: u8,
    /// Seconds until it turns into another digit.
    mutate_in: f32,
}

/// `count` digits on nested shells, wound in spiral arms.
fn digits(count: usize) -> Vec<Digit> {
    let mut rng = seeded(41907);
    let golden = PI * (3. - 5f64.sqrt());
    (0..count)
        .map(|i| {
            let along = (i as f64 + 0.5) / count as f64;
            let arm = (i % 6) as f64;
            let shell = if i % 5 == 0 {
                0.38 + rng() * 0.24
            } else if i % 3 == 0 {
                0.64 + rng() * 0.18
            } else {
                0.8 + rng() * 0.17
            };
            let theta = golden * i as f64 + arm * 0.42 + (rng() - 0.5) * 0.22;
            Digit {
                theta: theta.rem_euclid(TAU) as f32,
                phi: (1. - 2. * along).acos() as f32,
                shell: shell as f32,
                twist: (0.85 + rng() * 0.55) as f32,
                speed: (0.72 + rng() * 0.62) as f32,
                size: (0.82 + rng() * 0.42) as f32,
                digit: (rng() * 10.) as u8,
                mutate_in: (0.25 + rng() * 2.2) as f32,
            }
        })
        .collect()
}

/// What the card shows on the sphere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub(super) status: OtpCardStatus,
    pub(super) dark: bool,
    pub(super) success: Hsla,
    /// The multiplier of the speed (0.2 to 3).
    pub(super) speed: f32,
    /// The diameter, in px (130 to 260).
    pub(super) size: f32,
    /// How many digits (80 to 420).
    pub(super) count: usize,
    pub(super) paused: bool,
}

impl Look {
    /// Whether EasyUI's effect starts its clock again from `self` to `next`: when any of the values the effect depends
    /// on changes. The speed is not one of them.
    fn restarts(&self, next: &Self) -> bool {
        Self {
            speed: next.speed,
            ..*self
        } != *next
    }

    fn tint(&self) -> Hsla {
        match self.status {
            OtpCardStatus::Success => self.success,
            OtpCardStatus::Error => canvas_2d::hex(0xf43f5e),
            _ if self.dark => gpui::white(),
            _ => canvas_2d::hex(0x111113),
        }
    }
}

/// The simulation, kept from one frame to the next.
pub(super) struct Orb {
    digits: Vec<Digit>,
    look: Option<Look>,
    /// When the clock started ([`Look::restarts`]), and the last step.
    started: Instant,
    last: Instant,
    turn: f64,
    /// 1 after a keystroke, dying away.
    impulse: f32,
    /// The impulse as last drawn: a paused sphere is not drawn again for a keystroke.
    drawn_impulse: f32,
    /// Where the pointer is over the card, from -1 to 1 on each axis, and the tilt that follows it.
    pointer: (f32, f32),
    tilt: (f32, f32),
}

/// One picture of the sphere.
pub(super) struct Frame {
    look: Look,
    /// Seconds since the clock started.
    elapsed: f32,
    impulse: f32,
    /// From the back to the front, in radii from the center.
    digits: Vec<Placed>,
}

#[derive(Clone, Copy, Debug)]
struct Placed {
    x: f32,
    y: f32,
    z: f32,
    size: f32,
    digit: u8,
}

impl Orb {
    pub(super) fn new(now: Instant) -> Self {
        Self {
            digits: Vec::new(),
            look: None,
            started: now,
            last: now,
            turn: 0.,
            impulse: 0.,
            drawn_impulse: 0.,
            pointer: (0., 0.),
            tilt: (0., 0.),
        }
    }

    /// A keystroke pushes the sphere by `by`, up to 1.
    pub(super) fn push(&mut self, by: f32) {
        self.impulse = (self.impulse + by).min(1.);
    }

    /// The pointer is at `to` over the card (-1 to 1 on each axis), or gone (0, 0).
    pub(super) fn point_at(&mut self, to: (f32, f32)) {
        self.pointer = to;
    }

    /// Steps the simulation to `now` and gives the picture to paint.
    pub(super) fn step(&mut self, look: Look, now: Instant) -> Frame {
        if self.digits.len() != look.count {
            self.digits = digits(look.count);
        }
        let restarts = self.look.is_none_or(|was| was.restarts(&look));
        if restarts {
            (self.started, self.last) = (now, now);
        }
        self.look = Some(look);
        let (dt, elapsed) = if look.paused {
            (0., 0.)
        } else {
            let dt = now
                .saturating_duration_since(self.last)
                .as_secs_f32()
                .clamp(0.001, 0.05);
            (dt, now.saturating_duration_since(self.started).as_secs_f32())
        };
        self.last = now;

        let follow = 1. - (-8. * dt).exp();
        self.tilt.0 += (self.pointer.0 - self.tilt.0) * follow;
        self.tilt.1 += (self.pointer.1 - self.tilt.1) * follow;
        self.impulse *= (-4.5 * dt).exp();
        if self.impulse < 0.005 {
            self.impulse = 0.;
        }
        if !look.paused || restarts {
            self.drawn_impulse = self.impulse;
        }
        let impulse = self.drawn_impulse;

        let rate = match look.status {
            OtpCardStatus::Verifying => 2.15,
            OtpCardStatus::Success => 0.28,
            OtpCardStatus::Error => 1.3,
            OtpCardStatus::Idle => 0.62,
        };
        self.turn += f64::from(dt * look.speed * (rate + impulse * 1.45));
        let mutation = if look.status == OtpCardStatus::Verifying {
            2.8
        } else {
            1. + impulse * 2.2
        };
        for digit in &mut self.digits {
            digit.mutate_in -= dt * mutation;
            if digit.mutate_in <= 0. {
                digit.digit = (digit.digit + 1 + (canvas_2d::random() * 7.) as u8) % 10;
                digit.mutate_in = 0.28 + canvas_2d::random() * 1.9;
            }
        }

        let tilt_x = 0.42 + (elapsed * 0.42 * look.speed).sin() * 0.22 + self.tilt.1 * 0.38;
        let tilt_z = (elapsed * 0.28 * look.speed).cos() * 0.24 + self.tilt.0 * 0.3;
        let mut placed: Vec<Placed> = self
            .digits
            .iter()
            .map(|digit| place(digit, self.turn, tilt_x, tilt_z))
            .collect();
        placed.sort_by(|a, b| a.z.total_cmp(&b.z));
        Frame {
            look,
            elapsed,
            impulse,
            digits: placed,
        }
    }
}

/// Where `digit` is seen with the sphere turned by `turn` and tilted by `tilt_x` and `tilt_z` (radians).
fn place(digit: &Digit, turn: f64, tilt_x: f32, tilt_z: f32) -> Placed {
    const FOV: f32 = 2.6;
    let (sin_phi, raw_y) = digit.phi.sin_cos();
    // The turn grows without end: its angle is taken in `f64`, so that it stays exact.
    let swirl = (turn * f64::from(digit.speed)).rem_euclid(TAU) as f32 + raw_y * digit.twist * 1.85;
    let (sin_theta, cos_theta) = (digit.theta + swirl).sin_cos();
    let (sx, sy, sz) = (
        sin_phi * cos_theta * digit.shell,
        raw_y * digit.shell,
        sin_phi * sin_theta * digit.shell,
    );
    let (sin_x, cos_x) = tilt_x.sin_cos();
    let (y1, z1) = (sy * cos_x - sz * sin_x, sy * sin_x + sz * cos_x);
    let (sin_z, cos_z) = tilt_z.sin_cos();
    let (x2, y2) = (sx * cos_z - y1 * sin_z, sx * sin_z + y1 * cos_z);
    let perspective = FOV / (FOV - z1);
    let depth = depth_of(z1);
    Placed {
        x: x2 * 0.94 * perspective,
        y: y2 * 0.94 * perspective,
        z: z1,
        size: (5.4 + depth.powf(1.35) * 6.8) * digit.size,
        digit: digit.digit,
    }
}

/// From 0 at the back of the sphere to 1 at its front.
fn depth_of(z: f32) -> f32 {
    ((z + 1.) * 0.5).clamp(0., 1.)
}

/// How opaque a digit is: more at the front, and less near the rim.
fn alpha_of(digit: &Placed, dark: bool, impulse: f32) -> f32 {
    let depth = depth_of(digit.z);
    let rim = (1.06 - digit.x.hypot(digit.y).powf(4.2) * 0.45).clamp(0.22, 1.);
    let base = if dark {
        0.14 + depth.powf(1.7) * 0.84
    } else {
        0.14 + depth.powf(1.55) * 0.78
    };
    (base * rim + impulse * depth * 0.16).clamp(0.08, 0.98)
}

/// The figures 0 to 9 of Geist, each with its advance at 1px.
fn figures(window: &mut Window, family: &SharedString, weight: FontWeight) -> Vec<Option<Glyph>> {
    let mut font = font(family.clone());
    font.weight = weight;
    (0..10)
        .map(|digit| {
            let line = vector::shape(window, &digit.to_string(), &font, px(100.));
            line.glyphs.first().map(|&(glyph, _)| Glyph {
                advance: glyph.advance / 100.,
                ..glyph
            })
        })
        .collect()
}

impl Frame {
    /// Paints the sphere at the top of `area`, the card inside its border.
    pub(super) fn paint(&self, area: Bounds<Pixels>, family: &SharedString, window: &mut Window) {
        let Look { status, dark, size, .. } = self.look;
        let (impulse, tint) = (self.impulse, self.look.tint());
        let width = f32::from(area.size.width);
        let radius = (size * 0.5).min(width * 0.34);
        if radius <= 0. {
            return;
        }
        let center = area.origin + point(px(width * 0.5), px(radius + 30.));
        let (cx, cy) = (f32::from(center.x), f32::from(center.y));

        // The glow of the core.
        let stops = if dark {
            [
                (0., tint.alpha(0.075 + impulse * 0.08).into()),
                (0.55, tint.alpha(0.018).into()),
                (1., canvas_2d::rgba(0x000000, 0.26)),
            ]
        } else {
            [
                (0., tint.alpha(0.045 + impulse * 0.05).into()),
                (0.7, canvas_2d::rgba(0xffffff, 0.)),
                (1., tint.alpha(0.06).into()),
            ]
        };
        canvas_2d::radial_gradient(
            window,
            Ellipse::circle(center, radius),
            0.04,
            1.,
            Gradient {
                stops: &stops,
                bands: 40,
                mix: Mix::Straight,
                alpha: 1.,
            },
        );

        let regular = figures(window, family, FontWeight::NORMAL);
        let semibold = figures(window, family, FontWeight::SEMIBOLD);
        for digit in &self.digits {
            let figures = if digit.z > 0.25 { &semibold } else { &regular };
            let Some(glyph) = figures[digit.digit as usize] else {
                continue;
            };
            let size = (digit.size * 10.).round() / 10.;
            let (x, y) = (cx + digit.x * radius, cy + digit.y * radius);
            let origin = (x - glyph.advance * size / 2., y + MIDDLE * size);
            let color = tint.alpha(alpha_of(digit, dark, impulse));
            let paint = |window: &mut Window| vector::paint_glyph(window, glyph, origin, px(size), color);
            // A figure is about 0.7 em high and 0.6 em wide.
            let reach = size * 0.5;
            if digit.x.hypot(digit.y) * radius + reach <= radius {
                paint(window);
            } else {
                for strip in chords((cx, cy), radius, (y - reach, y + reach)) {
                    window.with_content_mask(Some(ContentMask { bounds: strip }), |window| paint(window));
                }
            }
        }

        // The dot in the middle.
        let pulse = 0.85 + 0.2 * (self.elapsed * 2.8).sin();
        let dot = tint.alpha(if dark { 0.92 } else { 0.78 });
        canvas_2d::circle(window, center, (1.9 + impulse * 1.1) * pulse, dot);

        // The rim.
        let line = match status {
            OtpCardStatus::Verifying | OtpCardStatus::Success => 1.5,
            _ => 1.,
        };
        let alpha = match status {
            OtpCardStatus::Success | OtpCardStatus::Error => 0.9,
            _ if dark => 0.68 + impulse * 0.25,
            _ => 0.28 + impulse * 0.22,
        };
        let outer = px(radius + line / 2.);
        window.paint_quad(quad(
            bounds(center - point(outer, outer), gpui::size(outer * 2., outer * 2.)),
            outer,
            transparent_black(),
            px(line),
            tint.alpha(alpha.min(1.)),
            BorderStyle::Solid,
        ));

        // The arc that goes round it while the code is checked.
        if status == OtpCardStatus::Verifying && !self.look.paused {
            let sweep = arc_points(
                center,
                px(radius + 3.5),
                self.elapsed * 3.4,
                std::f32::consts::PI * 0.55,
            );
            let mut arc = PathBuilder::stroke(px(1.6)).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: 1.6,
                line_cap: LineCap::Round,
                ..Default::default()
            }));
            arc.add_polygon(&sweep, false);
            if let Ok(arc) = arc.build() {
                window.paint_path(arc, tint.alpha(if dark { 0.9 } else { 0.75 }));
            }
        }
    }
}

/// The circle of `radius` around `center` between the heights `from` and `to`, as strips 1px high: what a figure at
/// the rim is cut to, as canvas's `clip()` cuts it (GPUI cuts to rectangles only).
fn chords(center: (f32, f32), radius: f32, (from, to): (f32, f32)) -> impl Iterator<Item = Bounds<Pixels>> {
    let (first, last) = (from.floor() as i32, to.ceil() as i32);
    (first..last).filter_map(move |top| {
        let down = top as f32 + 0.5 - center.1;
        let half = (radius * radius - down * down).sqrt();
        (half > 0.).then(|| bounds(point(px(center.0 - half), px(top as f32)), size(px(half * 2.), px(1.))))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // The first two and the last of `buildOrbDigits(260)` in JavaScript.
    #[test]
    fn the_digits_start_where_easyuis_do() {
        let digits = digits(260);
        let near = |a: f32, b: f64| (f64::from(a) - b).abs() < 1e-4;
        for (at, theta, phi, shell, twist, speed, size, digit, mutate_in) in [
            (
                0,
                -0.021_724_2,
                0.087_733_9,
                0.494_534_6,
                1.339_006_5,
                1.285_882_1,
                1.233_927_5,
                9,
                2.037_802_8,
            ),
            (
                1,
                2.761_195_5,
                0.152_057_4,
                0.946_574_9,
                0.891_699_2,
                0.768_031_8,
                0.887_688_7,
                9,
                1.803_701_7,
            ),
            (
                259,
                622.058_080_1,
                3.053_858_7,
                0.950_748_5,
                1.271_202_8,
                0.937_569_7,
                1.058_262_2,
                1,
                1.307_883_4,
            ),
        ] {
            let is = digits[at];
            assert!(near(is.theta, f64::rem_euclid(theta, TAU)), "{at}: {is:?}");
            assert!(near(is.phi, phi) && near(is.shell, shell), "{at}: {is:?}");
            assert!(
                near(is.twist, twist) && near(is.speed, speed) && near(is.size, size),
                "{at}: {is:?}"
            );
            assert!(is.digit == digit && near(is.mutate_in, mutate_in), "{at}: {is:?}");
        }
    }

    // `place` against the same formulas in JavaScript, for the second digit after some turning.
    #[test]
    fn a_digit_is_seen_where_easyui_draws_it() {
        let digit = digits(260)[1];
        let placed = place(&digit, 1.7, 0.5, 0.2);
        assert!(
            (placed.x + 0.058_961_4).abs() < 1e-4
                && (placed.y - 0.952_655_2).abs() < 1e-4
                && (placed.z - 0.379_017_8).abs() < 1e-4,
            "{placed:?}"
        );
        assert!((placed.size - 8.447_77).abs() < 1e-3, "{placed:?}");
    }

    #[test]
    fn a_figure_at_the_rim_is_cut_to_the_circle() {
        let strips: Vec<_> = chords((100., 100.), 50., (48., 53.)).collect();
        // Nothing above the circle, whose top is at 50.
        assert_eq!(strips.len(), 3);
        assert_eq!(strips[0].origin.y, px(50.));
        assert!((f32::from(strips[2].size.width) - 2. * (2500f32 - 47.5 * 47.5).sqrt()).abs() < 1e-3);
    }
}
