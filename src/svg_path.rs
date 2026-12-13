//! SVG path data (`<path d="…">`) for the effects that draw their own pictures: read into lines of points, and
//! stroked or filled in a `gpui::canvas`.

use gpui::{FillOptions, Hsla, PathBuilder, PathStyle, Pixels, Point, Window};

use crate::canvas_2d::Mesh;

/// A run of the path from one `M` to the next, with its curves made into short lines.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Subpath {
    pub points: Vec<(f32, f32)>,
    pub closed: bool,
}

/// How many lines make a curve.
const CURVE_STEPS: usize = 12;

struct Lexer<'a> {
    text: &'a [u8],
    at: usize,
}

impl Lexer<'_> {
    fn skip(&mut self) {
        while self
            .text
            .get(self.at)
            .is_some_and(|c| c.is_ascii_whitespace() || *c == b',')
        {
            self.at += 1;
        }
    }

    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.text.get(self.at)?;
        if c.is_ascii_alphabetic() && c != b'e' && c != b'E' {
            self.at += 1;
            Some(c)
        } else {
            None
        }
    }

    fn has_number(&mut self) -> bool {
        self.skip();
        self.text
            .get(self.at)
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.'))
    }

    fn number(&mut self) -> Option<f32> {
        if !self.has_number() {
            return None;
        }
        let start = self.at;
        if matches!(self.text[self.at], b'-' | b'+') {
            self.at += 1;
        }
        let mut dot = false;
        while let Some(&c) = self.text.get(self.at) {
            if c.is_ascii_digit() {
                self.at += 1;
            } else if c == b'.' && !dot {
                dot = true;
                self.at += 1;
            } else if (c == b'e' || c == b'E')
                && self
                    .text
                    .get(self.at + 1)
                    .is_some_and(|n| n.is_ascii_digit() || *n == b'-' || *n == b'+')
            {
                self.at += 2;
                while self.text.get(self.at).is_some_and(u8::is_ascii_digit) {
                    self.at += 1;
                }
                break;
            } else {
                break;
            }
        }
        std::str::from_utf8(&self.text[start..self.at]).ok()?.parse().ok()
    }

    /// An arc's flag, which may be written without a space after it (`a2 2 0 001 1`).
    fn flag(&mut self) -> Option<bool> {
        self.skip();
        let c = *self.text.get(self.at)?;
        self.at += 1;
        match c {
            b'0' => Some(false),
            b'1' => Some(true),
            _ => None,
        }
    }
}

fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1. - t;
    let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

/// The points of an arc from `from` to `to`, as SVG's `A` gives it (`F.6.5` of SVG 1.1), without `from`.
fn arc(
    from: (f32, f32),
    (rx, ry): (f32, f32),
    rotation: f32,
    large: bool,
    sweep: bool,
    to: (f32, f32),
) -> Vec<(f32, f32)> {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0. || ry == 0. || from == to {
        return vec![to];
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (dx, dy) = ((from.0 - to.0) / 2., (from.1 - to.1) / 2.);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1. {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let numerator = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let denominator = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut root = (numerator / denominator).max(0.).sqrt();
    if large == sweep {
        root = -root;
    }
    let (cx1, cy1) = (root * rx * y1 / ry, -root * ry * x1 / rx);
    let (cx, cy) = (
        cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.,
        sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.,
    );
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| {
        let sign = if ux * vy - uy * vx < 0. { -1. } else { 1. };
        let dot = (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt());
        sign * dot.clamp(-1., 1.).acos()
    };
    let start = angle(1., 0., (x1 - cx1) / rx, (y1 - cy1) / ry);
    let mut delta = angle((x1 - cx1) / rx, (y1 - cy1) / ry, (-x1 - cx1) / rx, (-y1 - cy1) / ry);
    if !sweep && delta > 0. {
        delta -= std::f32::consts::TAU;
    } else if sweep && delta < 0. {
        delta += std::f32::consts::TAU;
    }
    let steps = ((delta.abs() / (std::f32::consts::PI / 16.)).ceil() as usize).max(2);
    (1..=steps)
        .map(|step| {
            if step == steps {
                return to;
            }
            let theta = start + delta * step as f32 / steps as f32;
            let (x, y) = (rx * theta.cos(), ry * theta.sin());
            (cos * x - sin * y + cx, sin * x + cos * y + cy)
        })
        .collect()
}

/// Reads path data: `M`, `L`, `H`, `V`, `C`, `S`, `Q`, `T`, `A` and `Z`, absolute and relative.
pub(crate) fn parse(d: &str) -> Vec<Subpath> {
    let mut lexer = Lexer {
        text: d.as_bytes(),
        at: 0,
    };
    let mut paths: Vec<Subpath> = Vec::new();
    let mut command = 0u8;
    let (mut x, mut y) = (0f32, 0f32);
    let (mut start_x, mut start_y) = (0f32, 0f32);
    // The last control point, for `S` and `T`.
    let mut last_cubic: Option<(f32, f32)> = None;
    let mut last_quad: Option<(f32, f32)> = None;

    loop {
        if let Some(next) = lexer.command() {
            command = next;
        } else if !lexer.has_number() || command == 0 || command.eq_ignore_ascii_case(&b'z') {
            break;
        }
        let relative = command.is_ascii_lowercase();
        let (ox, oy) = if relative { (x, y) } else { (0., 0.) };
        let point = |lexer: &mut Lexer| -> Option<(f32, f32)> {
            let px = lexer.number()?;
            let py = lexer.number()?;
            Some((px + ox, py + oy))
        };
        let mut cubic_control = None;
        let mut quad_control = None;
        match command.to_ascii_uppercase() {
            b'M' => {
                let Some(to) = point(&mut lexer) else { break };
                (x, y) = to;
                (start_x, start_y) = to;
                paths.push(Subpath {
                    points: vec![to],
                    closed: false,
                });
                // Pairs after the first are lines.
                command = if relative { b'l' } else { b'L' };
            }
            b'L' => {
                let Some(to) = point(&mut lexer) else { break };
                (x, y) = to;
                push(&mut paths, to, (start_x, start_y));
            }
            b'H' => {
                let Some(to) = lexer.number() else { break };
                x = to + ox;
                push(&mut paths, (x, y), (start_x, start_y));
            }
            b'V' => {
                let Some(to) = lexer.number() else { break };
                y = to + oy;
                push(&mut paths, (x, y), (start_x, start_y));
            }
            b'C' | b'S' => {
                let c1 = if command.eq_ignore_ascii_case(&b'C') {
                    let Some(c1) = point(&mut lexer) else { break };
                    c1
                } else {
                    last_cubic.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy))
                };
                let (Some(c2), Some(to)) = (point(&mut lexer), point(&mut lexer)) else {
                    break;
                };
                let from = (x, y);
                for step in 1..=CURVE_STEPS {
                    let at = cubic(from, c1, c2, to, step as f32 / CURVE_STEPS as f32);
                    push(&mut paths, at, (start_x, start_y));
                }
                (x, y) = to;
                cubic_control = Some(c2);
            }
            b'Q' | b'T' => {
                let c = if command.eq_ignore_ascii_case(&b'Q') {
                    let Some(c) = point(&mut lexer) else { break };
                    c
                } else {
                    last_quad.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy))
                };
                let Some(to) = point(&mut lexer) else { break };
                let from = (x, y);
                for step in 1..=CURVE_STEPS {
                    let t = step as f32 / CURVE_STEPS as f32;
                    let u = 1. - t;
                    let at = (
                        u * u * from.0 + 2. * u * t * c.0 + t * t * to.0,
                        u * u * from.1 + 2. * u * t * c.1 + t * t * to.1,
                    );
                    push(&mut paths, at, (start_x, start_y));
                }
                (x, y) = to;
                quad_control = Some(c);
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(rotation)) = (lexer.number(), lexer.number(), lexer.number()) else {
                    break;
                };
                let (Some(large), Some(sweep)) = (lexer.flag(), lexer.flag()) else {
                    break;
                };
                let Some(to) = point(&mut lexer) else { break };
                for at in arc((x, y), (rx, ry), rotation, large, sweep, to) {
                    push(&mut paths, at, (start_x, start_y));
                }
                (x, y) = to;
            }
            b'Z' => {
                if let Some(path) = paths.last_mut() {
                    path.closed = true;
                }
                (x, y) = (start_x, start_y);
            }
            _ => break,
        }
        last_cubic = cubic_control;
        last_quad = quad_control;
    }
    paths
}

/// Adds `to` to the current run, starting one at `start` after a `Z`.
fn push(paths: &mut Vec<Subpath>, to: (f32, f32), start: (f32, f32)) {
    match paths.last_mut() {
        Some(path) if !path.closed => path.points.push(to),
        _ => paths.push(Subpath {
            points: vec![start, to],
            closed: false,
        }),
    }
}

/// Strokes `paths` with round ends and joins (`stroke-linecap` and `stroke-linejoin` `round`), each point placed
/// by `place`.
pub(crate) fn stroke(
    window: &mut Window,
    paths: &[Subpath],
    place: impl Fn((f32, f32)) -> Point<Pixels>,
    width: f32,
    color: Hsla,
) {
    let mut mesh = Mesh::new();
    for path in paths {
        let points: Vec<Point<Pixels>> = path.points.iter().map(|&p| place(p)).collect();
        for pair in points.windows(2) {
            mesh.line(pair[0], pair[1], width, true);
        }
        if path.closed && points.len() > 2 {
            mesh.line(points[points.len() - 1], points[0], width, true);
        }
    }
    mesh.paint(window, color);
}

/// Fills `paths` by SVG's default `fill-rule: nonzero`, each point placed by `place`.
pub(crate) fn fill(
    window: &mut Window,
    paths: &[Subpath],
    place: impl Fn((f32, f32)) -> Point<Pixels>,
    color: impl Into<gpui::Background>,
) {
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions::non_zero()));
    for path in paths {
        let points: Vec<Point<Pixels>> = path.points.iter().map(|&p| place(p)).collect();
        if points.len() > 2 {
            builder.add_polygon(&points, true);
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
    }

    #[test]
    fn reads_relative_lines_and_closes() {
        // The particle delete's chip: a square from (7, 7), then an inner one.
        let paths = parse("M7 7h10v10H7ZM10 10h4v4h-4Z");
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].points, vec![(7., 7.), (17., 7.), (17., 17.), (7., 17.)]);
        assert!(paths[0].closed);
        assert_eq!(paths[1].points, vec![(10., 10.), (14., 10.), (14., 14.), (10., 14.)]);
    }

    #[test]
    fn reads_numbers_run_together() {
        // "m12 3 9 5-9 5-9-5Z": implicit lines after `m`, signs as separators.
        let paths = parse("m12 3 9 5-9 5-9-5Z");
        assert_eq!(paths[0].points, vec![(12., 3.), (21., 8.), (12., 13.), (3., 8.)]);
    }

    #[test]
    fn smooth_curve_mirrors_the_last_control_point() {
        let paths = parse("M0 0C0 10 10 10 10 0S20 -10 20 0");
        let points = &paths[0].points;
        assert!(near(points[CURVE_STEPS], (10., 0.)));
        assert!(near(*points.last().unwrap(), (20., 0.)));
        // The mirrored control point (10, -10) bends the second curve upward.
        assert!(points[CURVE_STEPS + CURVE_STEPS / 2].1 < 0.);
    }

    #[test]
    fn arc_ends_where_it_is_told_and_keeps_its_radius() {
        // A half circle of radius 9 around (12, 12), from (3, 12) the short way through the top.
        let paths = parse("M3 12a9 9 0 0 1 18 0");
        let points = &paths[0].points;
        assert!(near(*points.last().unwrap(), (21., 12.)));
        for &(x, y) in points {
            assert!(((x - 12.).hypot(y - 12.) - 9.).abs() < 1e-2);
            assert!(y <= 12.001);
        }
    }
}
