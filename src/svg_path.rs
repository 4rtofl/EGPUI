// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! SVG path data (`<path d="…">`) for the components that draw their own pictures in a `gpui::canvas`: every
//! command (`M L H V C S Q T A Z`, absolute or relative) read into the steps of the path, which are fed as they are to
//! GPUI's `PathBuilder` ([`trace`]) or made into lines of points ([`flatten`], [`contours`]).

use std::f32::consts::{PI, TAU};

use gpui::{Hsla, PathBuilder, Pixels, Point, Window, point, px};

use crate::canvas_2d::Mesh;

/// A point, in the path's own units.
pub(crate) type P = (f32, f32);

/// A step of a path, in absolute coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Segment {
    /// `M`: starts a subpath.
    Move(P),
    /// `L`, `H` and `V`.
    Line(P),
    /// `Q` and `T`: the control point, then the end.
    Quad(P, P),
    /// `C` and `S`: the two control points, then the end.
    Cubic(P, P, P),
    /// `A`, with its radii as written (made positive).
    Arc {
        radii: P,
        /// The x axis's turn, in degrees.
        rotation: f32,
        large: bool,
        sweep: bool,
        to: P,
    },
    /// `Z`.
    Close,
}

impl Segment {
    /// Where the segment ends: the point the next one starts from (`None` for [`Segment::Close`], which goes back to
    /// the start of its subpath).
    pub(crate) fn end(&self) -> Option<P> {
        match *self {
            Segment::Move(p) | Segment::Line(p) | Segment::Quad(_, p) | Segment::Cubic(_, _, p) => Some(p),
            Segment::Arc { to, .. } => Some(to),
            Segment::Close => None,
        }
    }
}

/// Reads path data. Reading stops at the first error, keeping the path up to it, as SVG draws a path with an error.
pub(crate) fn parse(data: &str) -> Vec<Segment> {
    let mut reader = Reader {
        bytes: data.as_bytes(),
        at: 0,
    };
    let mut segments = Vec::new();
    let mut command = 0u8;
    let (mut x, mut y) = (0f32, 0f32);
    let (mut start_x, mut start_y) = (0f32, 0f32);
    // The control point a smooth curve (`S`, `T`) mirrors, while the step before it is a curve of its kind.
    let mut last_cubic: Option<P> = None;
    let mut last_quad: Option<P> = None;
    loop {
        reader.skip_separators();
        let Some(&next) = reader.bytes.get(reader.at) else {
            break;
        };
        if next.is_ascii_alphabetic() {
            command = next;
            reader.at += 1;
        } else if command == 0 || command.eq_ignore_ascii_case(&b'z') {
            // Numbers before the first command, or after a `Z`.
            break;
        }
        let relative = command.is_ascii_lowercase();
        let (ox, oy) = if relative { (x, y) } else { (0., 0.) };
        let mut cubic_control = None;
        let mut quad_control = None;
        let segment = match command.to_ascii_uppercase() {
            b'M' => {
                let Some([px_, py_]) = reader.numbers() else { break };
                (start_x, start_y) = (px_ + ox, py_ + oy);
                // Pairs after a move's first are lines.
                command = if relative { b'l' } else { b'L' };
                Segment::Move((start_x, start_y))
            }
            b'L' => {
                let Some([px_, py_]) = reader.numbers() else { break };
                Segment::Line((px_ + ox, py_ + oy))
            }
            b'H' => {
                let Some([px_]) = reader.numbers() else { break };
                Segment::Line((px_ + ox, y))
            }
            b'V' => {
                let Some([py_]) = reader.numbers() else { break };
                Segment::Line((x, py_ + oy))
            }
            b'C' => {
                let Some(v) = reader.numbers::<6>() else { break };
                let c2 = (v[2] + ox, v[3] + oy);
                cubic_control = Some(c2);
                Segment::Cubic((v[0] + ox, v[1] + oy), c2, (v[4] + ox, v[5] + oy))
            }
            b'S' => {
                let Some(v) = reader.numbers::<4>() else { break };
                let c1 = last_cubic.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                let c2 = (v[0] + ox, v[1] + oy);
                cubic_control = Some(c2);
                Segment::Cubic(c1, c2, (v[2] + ox, v[3] + oy))
            }
            b'Q' => {
                let Some(v) = reader.numbers::<4>() else { break };
                let c = (v[0] + ox, v[1] + oy);
                quad_control = Some(c);
                Segment::Quad(c, (v[2] + ox, v[3] + oy))
            }
            b'T' => {
                let Some([px_, py_]) = reader.numbers() else { break };
                let c = last_quad.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                quad_control = Some(c);
                Segment::Quad(c, (px_ + ox, py_ + oy))
            }
            b'A' => {
                let Some([rx, ry, rotation]) = reader.numbers() else {
                    break;
                };
                let (Some(large), Some(sweep)) = (reader.flag(), reader.flag()) else {
                    break;
                };
                let Some([px_, py_]) = reader.numbers() else { break };
                Segment::Arc {
                    radii: (rx.abs(), ry.abs()),
                    rotation,
                    large,
                    sweep,
                    to: (px_ + ox, py_ + oy),
                }
            }
            b'Z' => Segment::Close,
            _ => break,
        };
        (x, y) = segment.end().unwrap_or((start_x, start_y));
        segments.push(segment);
        last_cubic = cubic_control;
        last_quad = quad_control;
    }
    segments
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip_separators(&mut self) {
        while self
            .bytes
            .get(self.at)
            .is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b',')
        {
            self.at += 1;
        }
    }

    /// A number: a sign, digits with at most one dot, and an exponent. A second dot or a sign starts the next number
    /// (`.5.5`, `1-2`).
    fn number(&mut self) -> Option<f32> {
        self.skip_separators();
        let bytes = self.bytes;
        let start = self.at;
        let mut end = start;
        if matches!(bytes.get(end), Some(b'-' | b'+')) {
            end += 1;
        }
        let (mut seen_dot, mut seen_digit) = (false, false);
        while let Some(&byte) = bytes.get(end) {
            if byte.is_ascii_digit() {
                seen_digit = true;
            } else if byte == b'.' && !seen_dot {
                seen_dot = true;
            } else {
                break;
            }
            end += 1;
        }
        if !seen_digit {
            return None;
        }
        if matches!(bytes.get(end), Some(b'e' | b'E')) {
            let mut exponent = end + 1;
            if matches!(bytes.get(exponent), Some(b'-' | b'+')) {
                exponent += 1;
            }
            if bytes.get(exponent).is_some_and(u8::is_ascii_digit) {
                end = exponent;
                while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                    end += 1;
                }
            }
        }
        self.at = end;
        std::str::from_utf8(&bytes[start..end]).ok()?.parse().ok()
    }

    fn numbers<const N: usize>(&mut self) -> Option<[f32; N]> {
        let mut values = [0.; N];
        for value in &mut values {
            *value = self.number()?;
        }
        Some(values)
    }

    /// An arc's flag: one `0` or `1`, which may touch the next number (`a2 2 0 001 1`).
    fn flag(&mut self) -> Option<bool> {
        self.skip_separators();
        let flag = match self.bytes.get(self.at)? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.at += 1;
        Some(flag)
    }
}

/// Feeds `segments` to `builder`, curves and arcs as they are, each point placed by `at`. `at` must scale both axes
/// alike: the arcs' radii are scaled by how far it moves the point (1, 0) from the origin.
pub(crate) fn trace(builder: &mut PathBuilder, segments: &[Segment], at: &impl Fn(P) -> Point<Pixels>) {
    let (origin, unit) = (at((0., 0.)), at((1., 0.)));
    let scale = f32::from(unit.x - origin.x).abs().max(f32::MIN_POSITIVE);
    for segment in segments {
        match *segment {
            Segment::Move(p) => builder.move_to(at(p)),
            Segment::Line(p) => builder.line_to(at(p)),
            Segment::Quad(c, p) => builder.curve_to(at(p), at(c)),
            Segment::Cubic(c1, c2, p) => builder.cubic_bezier_to(at(p), at(c1), at(c2)),
            Segment::Arc {
                radii,
                rotation,
                large,
                sweep,
                to,
            } => builder.arc_to(
                point(px(radii.0 * scale), px(radii.1 * scale)),
                px(rotation),
                large,
                sweep,
                at(to),
            ),
            Segment::Close => builder.close(),
        }
    }
}

/// One subpath, from a move to the next, with its curves and arcs made into short lines.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Contour {
    pub(crate) points: Vec<P>,
    /// Whether it ends with `Z`: a line back to its first point closes it.
    pub(crate) closed: bool,
}

/// How finely [`flatten`] makes curves into lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flatness {
    /// The lines of each Bézier curve, at even steps of its parameter.
    pub(crate) curve_steps: usize,
    /// The angle (radians) that one line of an arc may turn at most.
    pub(crate) arc_step: f32,
}

impl Flatness {
    /// 16 lines a curve, and a line every 7.5° of an arc.
    pub(crate) const DEFAULT: Self = Self {
        curve_steps: 16,
        arc_step: PI / 24.,
    };
}

/// Reads path data ([`parse`]) and makes it into lines ([`flatten`]) at [`Flatness::DEFAULT`].
pub(crate) fn contours(data: &str) -> Vec<Contour> {
    flatten(&parse(data), Flatness::DEFAULT)
}

/// The subpaths of `segments` as lines of points. A subpath of one point (a move and nothing after it) is left out;
/// one that goes on after a `Z` without a move starts where the closed one started, as SVG has it.
pub(crate) fn flatten(segments: &[Segment], flatness: Flatness) -> Vec<Contour> {
    let mut contours = Vec::new();
    let mut current = Contour::default();
    let (mut at, mut start) = ((0f32, 0f32), (0f32, 0f32));
    let flush = |current: &mut Contour, contours: &mut Vec<Contour>| {
        let contour = std::mem::take(current);
        if contour.points.len() > 1 {
            contours.push(contour);
        }
    };
    for segment in segments {
        if current.points.is_empty() && !matches!(segment, Segment::Move(_) | Segment::Close) {
            current.points.push(at);
        }
        match *segment {
            Segment::Move(p) => {
                flush(&mut current, &mut contours);
                current.points.push(p);
                start = p;
            }
            Segment::Line(p) => current.points.push(p),
            Segment::Quad(c, p) => current.points.extend(quadratic(at, c, p, flatness.curve_steps)),
            Segment::Cubic(c1, c2, p) => current.points.extend(cubic(at, c1, c2, p, flatness.curve_steps)),
            Segment::Arc {
                radii,
                rotation,
                large,
                sweep,
                to,
            } => arc(
                &mut current.points,
                at,
                radii,
                rotation,
                large,
                sweep,
                to,
                flatness.arc_step,
            ),
            Segment::Close => {
                current.closed = true;
                flush(&mut current, &mut contours);
            }
        }
        at = segment.end().unwrap_or(start);
    }
    flush(&mut current, &mut contours);
    contours
}

/// The points of the cubic Bézier curve from `from` to `to` at `steps` even steps of its parameter, `from` left out.
pub(crate) fn cubic(from: P, c1: P, c2: P, to: P, steps: usize) -> impl Iterator<Item = P> {
    (1..=steps).map(move |step| {
        let t = step as f32 / steps as f32;
        let u = 1. - t;
        let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
        (
            a * from.0 + b * c1.0 + c * c2.0 + d * to.0,
            a * from.1 + b * c1.1 + c * c2.1 + d * to.1,
        )
    })
}

/// The points of the quadratic Bézier curve from `from` to `to` at `steps` even steps of its parameter, `from` left
/// out.
pub(crate) fn quadratic(from: P, control: P, to: P, steps: usize) -> impl Iterator<Item = P> {
    (1..=steps).map(move |step| {
        let t = step as f32 / steps as f32;
        let u = 1. - t;
        let (a, b, c) = (u * u, 2. * u * t, t * t);
        (
            a * from.0 + b * control.0 + c * to.0,
            a * from.1 + b * control.1 + c * to.1,
        )
    })
}

/// Appends SVG's elliptical arc from `from` (already in `points`) to `to`, by the endpoint-to-center conversion of SVG
/// 1.1's F.6.5, in lines that turn at most `step` radians each (two at the least). An arc that ends where it starts
/// is left out; one with a radius of zero is a line.
#[allow(clippy::too_many_arguments)]
pub(crate) fn arc(points: &mut Vec<P>, from: P, radii: P, rotation: f32, large: bool, sweep: bool, to: P, step: f32) {
    if from == to {
        return;
    }
    let (mut rx, mut ry) = (radii.0.abs(), radii.1.abs());
    if rx == 0. || ry == 0. {
        points.push(to);
        return;
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (dx, dy) = ((from.0 - to.0) / 2., (from.1 - to.1) / 2.);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    // Radii too small to reach are grown until they do.
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1. {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let numerator = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let denominator = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let sign = if large == sweep { -1. } else { 1. };
    let coefficient = sign * (numerator / denominator).max(0.).sqrt();
    let (cx1, cy1) = (coefficient * rx * y1 / ry, -coefficient * ry * x1 / rx);
    let center = (
        cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.,
        sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.,
    );
    let angle = |u: P, v: P| (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
    let start_vector = ((x1 - cx1) / rx, (y1 - cy1) / ry);
    let end_vector = ((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let start = angle((1., 0.), start_vector);
    let mut sweep_angle = angle(start_vector, end_vector);
    if !sweep && sweep_angle > 0. {
        sweep_angle -= TAU;
    } else if sweep && sweep_angle < 0. {
        sweep_angle += TAU;
    }
    let steps = ((sweep_angle.abs() / step).ceil() as usize).max(2);
    for i in 1..steps {
        let (ts, tc) = (start + sweep_angle * i as f32 / steps as f32).sin_cos();
        points.push((
            center.0 + rx * tc * cos - ry * ts * sin,
            center.1 + rx * tc * sin + ry * ts * cos,
        ));
    }
    points.push(to);
}

/// The first `fraction` (0 to 1) of the line `points` by its length: framer-motion's `pathLength`, which draws a path
/// as a dash.
pub(crate) fn partial(points: &[P], fraction: f32) -> Vec<P> {
    if fraction >= 1. || points.len() < 2 {
        return points.to_vec();
    }
    let distance = |a: P, b: P| (b.0 - a.0).hypot(b.1 - a.1);
    let total: f32 = points.windows(2).map(|pair| distance(pair[0], pair[1])).sum();
    let mut left = total * fraction.max(0.);
    let mut out = vec![points[0]];
    for pair in points.windows(2) {
        let length = distance(pair[0], pair[1]);
        if length >= left {
            let k = if length > 0. { left / length } else { 0. };
            out.push((
                pair[0].0 + (pair[1].0 - pair[0].0) * k,
                pair[0].1 + (pair[1].1 - pair[0].1) * k,
            ));
            break;
        }
        left -= length;
        out.push(pair[1]);
    }
    out
}

/// Strokes `contours` with round ends and joins (`stroke-linecap` and `stroke-linejoin` `round`), each point placed
/// by `place`.
pub(crate) fn stroke(
    window: &mut Window,
    contours: &[Contour],
    place: impl Fn(P) -> Point<Pixels>,
    width: f32,
    color: Hsla,
) {
    let mut mesh = Mesh::new();
    for contour in contours {
        let points: Vec<Point<Pixels>> = contour.points.iter().map(|&p| place(p)).collect();
        for pair in points.windows(2) {
            mesh.line(pair[0], pair[1], width, true);
        }
        if contour.closed && points.len() > 2 {
            mesh.line(points[points.len() - 1], points[0], width, true);
        }
    }
    mesh.paint(window, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: P, b: P) -> bool {
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
    }

    // Packed numbers and flags are easy to misread, and a misread path still draws something.
    #[test]
    fn reads_packed_numbers_relative_steps_and_arc_flags() {
        let segments = parse("M4.709 15.955l4.72-2.647.08-.23a2.97 2.97 0 01-.104-.729z");
        assert_eq!(segments.len(), 5);
        assert_eq!(segments[0], Segment::Move((4.709, 15.955)));
        let Segment::Line(line) = segments[1] else {
            panic!("a line");
        };
        assert!(near(line, (9.429, 13.308)));
        let Segment::Line(line) = segments[2] else {
            panic!("a line");
        };
        assert!(near(line, (9.509, 13.078)));
        let Segment::Arc { large, sweep, to, .. } = segments[3] else {
            panic!("an arc");
        };
        assert!(!large && sweep);
        assert!(near(to, (9.405, 12.349)));
        assert_eq!(segments[4], Segment::Close);
    }

    #[test]
    fn reads_implicit_lines_and_numbers_run_together() {
        // Pairs after `m` are lines; signs and a second dot start the next number.
        let contours = contours("m12 3 9 5-9 5-9-5Z");
        assert_eq!(contours[0].points, vec![(12., 3.), (21., 8.), (12., 13.), (3., 8.)]);
        assert!(contours[0].closed);
        assert_eq!(parse("M.5.5L1e1-2")[1], Segment::Line((10., -2.)));
    }

    #[test]
    fn subpaths_split_at_moves_and_closes() {
        let contours = contours("M7 7h10v10H7ZM10 10h4v4h-4Z");
        assert_eq!(contours.len(), 2);
        assert_eq!(contours[0].points, vec![(7., 7.), (17., 7.), (17., 17.), (7., 17.)]);
        assert_eq!(contours[1].points, vec![(10., 10.), (14., 10.), (14., 14.), (10., 14.)]);
        // A line after `Z` starts where the closed subpath started.
        let contours = super::contours("M1 1h2v2zl5 0");
        assert_eq!(contours[1].points, vec![(1., 1.), (6., 1.)]);
    }

    #[test]
    fn smooth_curves_mirror_the_last_control_point() {
        let segments = parse("M0 0C0 10 10 10 10 0S20 -10 20 0Q25 5 30 0T40 0");
        assert_eq!(segments[2], Segment::Cubic((10., -10.), (20., -10.), (20., 0.)));
        assert_eq!(segments[4], Segment::Quad((35., -5.), (40., 0.)));
        // Not after another kind of step: the control point is the current point.
        assert_eq!(
            parse("M0 0L5 5S9 9 10 10")[2],
            Segment::Cubic((5., 5.), (9., 9.), (10., 10.))
        );
    }

    #[test]
    fn arcs_go_round_the_right_way_and_keep_their_radius() {
        // A half circle of radius 9 around (12, 12), from (3, 12) the short way through the top.
        let contours = contours("M3 12a9 9 0 0 1 18 0");
        let points = &contours[0].points;
        assert!(near(*points.last().unwrap(), (21., 12.)));
        for &(x, y) in points {
            assert!(((x - 12.).hypot(y - 12.) - 9.).abs() < 1e-2);
            assert!(y <= 12.001);
        }
        // 180° in lines of at most 7.5° (24, or 25 when rounding makes the half turn a little more).
        assert!((25..=26).contains(&points.len()), "{}", points.len());
        // Compact flags, and relative commands after an arc.
        let thumbs = super::contours("M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4Z");
        assert_eq!(thumbs.len(), 1);
        assert!(thumbs[0].closed);
        assert!(near(*thumbs[0].points.last().unwrap(), (4., 22.)));
        // Radii too small are grown to reach: a half circle through the bottom.
        let contours = super::contours("M0 0A0.5 0.5 0 0 0 2 0");
        assert!(contours[0].points.iter().all(|&(_, y)| y >= -1e-4));
        assert!(contours[0].points.iter().any(|&(_, y)| y > 0.99));
    }

    #[test]
    fn partial_stops_at_the_fraction_of_the_length() {
        let line = [(0., 0.), (10., 0.), (10., 10.)];
        assert_eq!(partial(&line, 0.75), vec![(0., 0.), (10., 0.), (10., 5.)]);
        assert_eq!(partial(&line, 0.25), vec![(0., 0.), (5., 0.)]);
        assert_eq!(partial(&line, 1.), line.to_vec());
    }
}
