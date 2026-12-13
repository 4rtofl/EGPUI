//! Icons drawn from SVG path data, for the inline `<svg>`s of Prompt Input, Model Picker and Command Menu (EasyUI's
//! `Ico`, `ModelBrandGlyph` and `GithubIcon`): GPUI's `svg` element only draws files of the asset source.
//!
//! A [`PathIcon`] paints its paths in a `canvas`, scaled from their view box to its size: stroked with round ends and
//! joins (`stroke-linecap="round"`, `stroke-linejoin="round"`), or filled (nonzero, SVG's default).

use gpui::{
    App, FillOptions, Hsla, IntoElement, PathBuilder, PathStyle, Pixels, Point, RenderOnce, Styled, Window, canvas,
    fill, point, px, size,
};

/// How a [`PathIcon`] paints its paths.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Paint {
    /// `fill="none" stroke="currentColor"`, this wide in view box units.
    Stroke(f32),
    /// `fill="currentColor"`.
    #[allow(dead_code)]
    Fill,
}

/// An icon of SVG path data. See the [module](self).
#[derive(IntoElement)]
pub(crate) struct PathIcon {
    paths: &'static [&'static str],
    view_box: f32,
    size: Pixels,
    color: Hsla,
    paint: Paint,
    length: f32,
}

impl PathIcon {
    /// `paths` stroked `width` wide (in units of the 24 by 24 view box), in `color`, `size` wide and high.
    pub(crate) fn stroked(paths: &'static [&'static str], width: f32, size: Pixels, color: Hsla) -> Self {
        Self {
            paths,
            view_box: 24.,
            size,
            color,
            paint: Paint::Stroke(width),
            length: 1.,
        }
    }

    /// `paths` filled in `color`, `size` wide and high (a 24 by 24 view box).
    #[allow(dead_code)]
    pub(crate) fn filled(paths: &'static [&'static str], size: Pixels, color: Hsla) -> Self {
        Self {
            paths,
            view_box: 24.,
            size,
            color,
            paint: Paint::Fill,
            length: 1.,
        }
    }

    /// framer-motion's `pathLength`: the part of each stroked path drawn, from its start (0 to 1).
    #[allow(dead_code)]
    pub(crate) fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }
}

impl RenderOnce for PathIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            paths,
            view_box,
            size: side,
            color,
            paint,
            length,
        } = self;
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                if color.a <= 0. {
                    return;
                }
                let scale = f32::from(side) / view_box;
                let origin = bounds.origin;
                let at = |(x, y): (f32, f32)| point(origin.x + px(x * scale), origin.y + px(y * scale));
                for data in paths {
                    let segments = parse(data);
                    match paint {
                        Paint::Fill => {
                            let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions::non_zero()));
                            trace(&mut builder, &segments, &at);
                            if let Ok(path) = builder.build() {
                                window.paint_path(path, color);
                            }
                        }
                        Paint::Stroke(width) => {
                            let width = width * scale;
                            if length >= 1. {
                                let mut builder = PathBuilder::stroke(px(width));
                                trace(&mut builder, &segments, &at);
                                if let Ok(path) = builder.build() {
                                    window.paint_path(path, color);
                                }
                                for vertex in vertices(&segments) {
                                    round_dot(window, at(vertex), width, color);
                                }
                            } else if length > 0. {
                                for line in polylines(&segments) {
                                    let line = cut(&line, length);
                                    let points: Vec<Point<Pixels>> = line.iter().map(|&p| at(p)).collect();
                                    if points.len() > 1 {
                                        let mut builder = PathBuilder::stroke(px(width));
                                        builder.add_polygon(&points, false);
                                        if let Ok(path) = builder.build() {
                                            window.paint_path(path, color);
                                        }
                                    }
                                    for point in points {
                                        round_dot(window, point, width, color);
                                    }
                                }
                            }
                        }
                    }
                }
            },
        )
        .flex_none()
        .size(side)
    }
}

/// A round dot as wide as a line: its round end, or a round join.
fn round_dot(window: &mut Window, center: Point<Pixels>, width: f32, color: Hsla) {
    let radius = px(width / 2.);
    window.paint_quad(
        fill(
            gpui::bounds(
                point(center.x - radius, center.y - radius),
                size(radius * 2., radius * 2.),
            ),
            color,
        )
        .corner_radii(radius),
    );
}

type P = (f32, f32);

/// A step of a path, in absolute coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Segment {
    Move(P),
    Line(P),
    Quad(P, P),
    Cubic(P, P, P),
    Arc {
        radii: P,
        rotation: f32,
        large: bool,
        sweep: bool,
        to: P,
    },
    Close,
}

/// Feeds `segments` to `builder`, each point placed by `at`.
fn trace(builder: &mut PathBuilder, segments: &[Segment], at: &impl Fn(P) -> Point<Pixels>) {
    let mut scale = 1.;
    // The view box's scale, for the arcs' radii: `at` of (1, 0) less `at` of the origin.
    {
        let (o, x) = (at((0., 0.)), at((1., 0.)));
        let unit = f32::from(x.x - o.x);
        if unit > 0. {
            scale = unit;
        }
    }
    for segment in segments {
        match *segment {
            // A move ends the open subpath, as in SVG.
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

/// The points where the segments of `segments` start and end: where a round end or join is drawn.
fn vertices(segments: &[Segment]) -> Vec<P> {
    segments
        .iter()
        .filter_map(|segment| match *segment {
            Segment::Move(p) | Segment::Line(p) | Segment::Quad(_, p) | Segment::Cubic(_, _, p) => Some(p),
            Segment::Arc { to, .. } => Some(to),
            Segment::Close => None,
        })
        .collect()
}

/// The subpaths as polylines: curves sampled, arcs as their chord (for [`PathIcon::length`] on lines).
fn polylines(segments: &[Segment]) -> Vec<Vec<P>> {
    let mut lines: Vec<Vec<P>> = Vec::new();
    let mut current: Vec<P> = Vec::new();
    for segment in segments {
        let last = current.last().copied().unwrap_or((0., 0.));
        match *segment {
            Segment::Move(p) => {
                if current.len() > 1 {
                    lines.push(std::mem::take(&mut current));
                }
                current = vec![p];
            }
            Segment::Line(p) | Segment::Arc { to: p, .. } => current.push(p),
            Segment::Quad(c, p) => {
                for step in 1..=8 {
                    let t = step as f32 / 8.;
                    let u = 1. - t;
                    current.push((
                        u * u * last.0 + 2. * u * t * c.0 + t * t * p.0,
                        u * u * last.1 + 2. * u * t * c.1 + t * t * p.1,
                    ));
                }
            }
            Segment::Cubic(c1, c2, p) => {
                for step in 1..=12 {
                    let t = step as f32 / 12.;
                    let u = 1. - t;
                    current.push((
                        u * u * u * last.0 + 3. * u * u * t * c1.0 + 3. * u * t * t * c2.0 + t * t * t * p.0,
                        u * u * u * last.1 + 3. * u * u * t * c1.1 + 3. * u * t * t * c2.1 + t * t * t * p.1,
                    ));
                }
            }
            Segment::Close => {
                if let Some(&first) = current.first() {
                    current.push(first);
                }
            }
        }
    }
    if current.len() > 1 {
        lines.push(current);
    }
    lines
}

/// The start of `line` up to `fraction` of its length.
fn cut(line: &[P], fraction: f32) -> Vec<P> {
    let length: f32 = line.windows(2).map(|pair| distance(pair[0], pair[1])).sum();
    let mut left = length * fraction.clamp(0., 1.);
    let mut out = vec![line[0]];
    for pair in line.windows(2) {
        let step = distance(pair[0], pair[1]);
        if step >= left {
            let t = if step > 0. { left / step } else { 0. };
            out.push((
                pair[0].0 + (pair[1].0 - pair[0].0) * t,
                pair[0].1 + (pair[1].1 - pair[0].1) * t,
            ));
            return out;
        }
        left -= step;
        out.push(pair[1]);
    }
    out
}

fn distance(a: P, b: P) -> f32 {
    ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()
}

/// Reads SVG path data: every command, absolute or relative, arcs included.
fn parse(data: &str) -> Vec<Segment> {
    let mut reader = Reader {
        bytes: data.as_bytes(),
        at: 0,
    };
    let mut segments = Vec::new();
    let (mut x, mut y) = (0f32, 0f32);
    let (mut start_x, mut start_y) = (0f32, 0f32);
    let mut last_cubic: Option<P> = None;
    let mut last_quad: Option<P> = None;
    let mut command = b'M';
    loop {
        reader.skip_separators();
        let Some(&next) = reader.bytes.get(reader.at) else {
            break;
        };
        if next.is_ascii_alphabetic() {
            command = next;
            reader.at += 1;
        } else if command == b'M' {
            // Coordinates after a moveto's first pair are linetos.
            command = b'L';
        } else if command == b'm' {
            command = b'l';
        }
        let relative = command.is_ascii_lowercase();
        let (ox, oy) = if relative { (x, y) } else { (0., 0.) };
        let mut was_cubic = false;
        let mut was_quad = false;
        match command.to_ascii_uppercase() {
            b'Z' => {
                segments.push(Segment::Close);
                x = start_x;
                y = start_y;
            }
            b'M' => {
                let (Some(px_), Some(py_)) = (reader.number(), reader.number()) else {
                    break;
                };
                x = ox + px_;
                y = oy + py_;
                start_x = x;
                start_y = y;
                segments.push(Segment::Move((x, y)));
            }
            b'L' => {
                let (Some(px_), Some(py_)) = (reader.number(), reader.number()) else {
                    break;
                };
                x = ox + px_;
                y = oy + py_;
                segments.push(Segment::Line((x, y)));
            }
            b'H' => {
                let Some(px_) = reader.number() else {
                    break;
                };
                x = ox + px_;
                segments.push(Segment::Line((x, y)));
            }
            b'V' => {
                let Some(py_) = reader.number() else {
                    break;
                };
                y = if relative { y + py_ } else { py_ };
                segments.push(Segment::Line((x, y)));
            }
            b'C' => {
                let values: Option<Vec<f32>> = (0..6).map(|_| reader.number()).collect();
                let Some(v) = values else {
                    break;
                };
                let c1 = (ox + v[0], oy + v[1]);
                let c2 = (ox + v[2], oy + v[3]);
                x = ox + v[4];
                y = oy + v[5];
                segments.push(Segment::Cubic(c1, c2, (x, y)));
                last_cubic = Some(c2);
                was_cubic = true;
            }
            b'S' => {
                let values: Option<Vec<f32>> = (0..4).map(|_| reader.number()).collect();
                let Some(v) = values else {
                    break;
                };
                let c1 = last_cubic.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                let c2 = (ox + v[0], oy + v[1]);
                x = ox + v[2];
                y = oy + v[3];
                segments.push(Segment::Cubic(c1, c2, (x, y)));
                last_cubic = Some(c2);
                was_cubic = true;
            }
            b'Q' => {
                let values: Option<Vec<f32>> = (0..4).map(|_| reader.number()).collect();
                let Some(v) = values else {
                    break;
                };
                let c = (ox + v[0], oy + v[1]);
                x = ox + v[2];
                y = oy + v[3];
                segments.push(Segment::Quad(c, (x, y)));
                last_quad = Some(c);
                was_quad = true;
            }
            b'T' => {
                let (Some(px_), Some(py_)) = (reader.number(), reader.number()) else {
                    break;
                };
                let c = last_quad.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                x = ox + px_;
                y = oy + py_;
                segments.push(Segment::Quad(c, (x, y)));
                last_quad = Some(c);
                was_quad = true;
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(rotation), Some(large), Some(sweep), Some(px_), Some(py_)) = (
                    reader.number(),
                    reader.number(),
                    reader.number(),
                    reader.flag(),
                    reader.flag(),
                    reader.number(),
                    reader.number(),
                ) else {
                    break;
                };
                x = ox + px_;
                y = oy + py_;
                segments.push(Segment::Arc {
                    radii: (rx.abs(), ry.abs()),
                    rotation,
                    large,
                    sweep,
                    to: (x, y),
                });
            }
            _ => break,
        }
        if !was_cubic {
            last_cubic = None;
        }
        if !was_quad {
            last_quad = None;
        }
    }
    segments
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip_separators(&mut self) {
        while let Some(&byte) = self.bytes.get(self.at) {
            if byte == b',' || byte.is_ascii_whitespace() {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    /// An arc's flag: one `0` or `1`, which may touch the next number (`0 01-.1`).
    fn flag(&mut self) -> Option<bool> {
        self.skip_separators();
        let byte = *self.bytes.get(self.at)?;
        self.at += 1;
        match byte {
            b'0' => Some(false),
            b'1' => Some(true),
            _ => None,
        }
    }

    fn number(&mut self) -> Option<f32> {
        self.skip_separators();
        let start = self.at;
        let mut end = start;
        let bytes = self.bytes;
        if matches!(bytes.get(end), Some(b'-' | b'+')) {
            end += 1;
        }
        let mut seen_dot = false;
        let mut seen_digit = false;
        while let Some(&byte) = bytes.get(end) {
            if byte.is_ascii_digit() {
                seen_digit = true;
                end += 1;
            } else if byte == b'.' && !seen_dot {
                seen_dot = true;
                end += 1;
            } else {
                break;
            }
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
        if !seen_digit {
            return None;
        }
        self.at = end;
        std::str::from_utf8(&bytes[start..end]).ok()?.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Packed numbers and flags are easy to misread, and a misread path still draws something.
    #[test]
    fn reads_packed_numbers_relative_steps_and_arc_flags() {
        let segments = parse("M4.709 15.955l4.72-2.647.08-.23a2.97 2.97 0 01-.104-.729z");
        assert_eq!(segments.len(), 5);
        assert_eq!(segments[0], Segment::Move((4.709, 15.955)));
        let Segment::Line((x, y)) = segments[1] else {
            panic!("a line");
        };
        assert!((x - 9.429).abs() < 1e-4 && (y - 13.308).abs() < 1e-4);
        let Segment::Line((x, y)) = segments[2] else {
            panic!("a line");
        };
        assert!((x - 9.509).abs() < 1e-4 && (y - 13.078).abs() < 1e-4);
        let Segment::Arc { large, sweep, to, .. } = segments[3] else {
            panic!("an arc");
        };
        assert!(!large && sweep);
        assert!((to.0 - 9.405).abs() < 1e-4 && (to.1 - 12.349).abs() < 1e-4);
        assert_eq!(segments[4], Segment::Close);
    }

    #[test]
    fn a_path_cut_at_half_its_length_stops_halfway() {
        let line = [(0., 0.), (10., 0.), (10., 10.)];
        assert_eq!(cut(&line, 0.5), vec![(0., 0.), (10., 0.)]);
        assert_eq!(cut(&line, 0.25), vec![(0., 0.), (5., 0.)]);
        assert_eq!(cut(&line, 1.), vec![(0., 0.), (10., 0.), (10., 10.)]);
    }
}
