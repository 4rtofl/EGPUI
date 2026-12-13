//! Vector drawing for the motion-effects components (Butterfly, Evil Eye, Glitch Text, Meteors, Morphing Blob, Nimbu
//! Mirchi, Scroll Velocity Text, Text Scramble Decoder, Thinking Orb and Wave Transition): SVG path data, affine
//! transforms, gradients and single glyphs, painted from a `gpui::canvas`.
//!
//! Points are `(x, y)` pairs of `f32`. Shapes are flattened to polygons before they are transformed, so a transform
//! may scale one axis more than the other (a folding wing) and the result is still exact.

use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    Background, Corners, FillOptions, Font, FontId, GlyphId, Hsla, PathBuilder, PathStyle, Pixels, Point, Rgba,
    SharedString, TextRun, Window, bounds, fill, linear_color_stop, linear_gradient, point, px, size,
};

/// A point.
pub(crate) type P = (f32, f32);

/// An affine transform, as SVG's `matrix(a b c d e f)`: `x' = a x + c y + e`, `y' = b x + d y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Affine {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
}

impl Affine {
    pub(crate) const IDENTITY: Self = Self {
        a: 1.,
        b: 0.,
        c: 0.,
        d: 1.,
        e: 0.,
        f: 0.,
    };

    pub(crate) fn translate(x: f32, y: f32) -> Self {
        Self {
            e: x,
            f: y,
            ..Self::IDENTITY
        }
    }

    pub(crate) fn scale(x: f32, y: f32) -> Self {
        Self {
            a: x,
            d: y,
            ..Self::IDENTITY
        }
    }

    /// SVG's `rotate(degrees)`: clockwise on the screen, where y points down.
    pub(crate) fn rotate(degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self {
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            e: 0.,
            f: 0.,
        }
    }

    /// SVG's `rotate(degrees cx cy)`.
    pub(crate) fn rotate_about(degrees: f32, cx: f32, cy: f32) -> Self {
        Self::translate(-cx, -cy)
            .then(Self::rotate(degrees))
            .then(Self::translate(cx, cy))
    }

    /// This transform, then `next`. SVG writes the transforms of nested groups the other way round: the inner
    /// group's transform is `self` and the outer one's is `next`.
    pub(crate) fn then(self, next: Self) -> Self {
        Self {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            e: next.a * self.e + next.c * self.f + next.e,
            f: next.b * self.e + next.d * self.f + next.f,
        }
    }

    pub(crate) fn apply(&self, (x, y): P) -> P {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }

    /// How much an area's side grows on average (the square root of the determinant).
    pub(crate) fn scale_factor(&self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }

    pub(crate) fn apply_all(&self, points: &[P]) -> Vec<P> {
        points.iter().map(|&p| self.apply(p)).collect()
    }
}

/// One subpath of an SVG path, flattened.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Contour {
    pub(crate) points: Vec<P>,
    pub(crate) closed: bool,
}

const CURVE_STEPS: usize = 16;

/// The subpaths of SVG path data (`M`, `L`, `H`, `V`, `C`, `S`, `Q`, `T` and `Z`, absolute or relative), with
/// each curve flattened to line segments.
pub(crate) fn parse_path(data: &str) -> Vec<Contour> {
    let tokens = tokenize(data);
    let mut contours: Vec<Contour> = Vec::new();
    let mut current = Contour::default();
    let (mut x, mut y) = (0f32, 0f32);
    let (mut start_x, mut start_y) = (0f32, 0f32);
    // The control point a smooth curve (`S`, `T`) mirrors.
    let mut last_cubic: Option<P> = None;
    let mut last_quad: Option<P> = None;
    let mut index = 0;
    let mut command = 'M';

    let flush = |current: &mut Contour, contours: &mut Vec<Contour>| {
        if current.points.len() > 1 {
            contours.push(std::mem::take(current));
        } else {
            current.points.clear();
            current.closed = false;
        }
    };

    while index < tokens.len() {
        if let Token::Command(c) = tokens[index] {
            command = c;
            index += 1;
            if c == 'Z' || c == 'z' {
                current.closed = true;
                flush(&mut current, &mut contours);
                x = start_x;
                y = start_y;
                last_cubic = None;
                last_quad = None;
                continue;
            }
        }
        let relative = command.is_ascii_lowercase();
        let arity = match command.to_ascii_uppercase() {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'C' => 6,
            'S' | 'Q' => 4,
            _ => {
                index += 1;
                continue;
            }
        };
        let mut values = [0f32; 6];
        for value in values.iter_mut().take(arity) {
            match tokens.get(index) {
                Some(Token::Number(n)) => *value = *n,
                _ => return contours_with(contours, current),
            }
            index += 1;
        }
        let (ox, oy) = if relative { (x, y) } else { (0., 0.) };
        let at = |i: usize| (values[i] + ox, values[i + 1] + oy);
        match command.to_ascii_uppercase() {
            'M' => {
                flush(&mut current, &mut contours);
                (x, y) = at(0);
                (start_x, start_y) = (x, y);
                current.points.push((x, y));
                // Pairs after a move are lines.
                command = if relative { 'l' } else { 'L' };
                last_cubic = None;
                last_quad = None;
            }
            'L' => {
                (x, y) = at(0);
                current.points.push((x, y));
                last_cubic = None;
                last_quad = None;
            }
            'H' => {
                x = values[0] + ox;
                current.points.push((x, y));
                last_cubic = None;
                last_quad = None;
            }
            'V' => {
                y = values[0] + oy;
                current.points.push((x, y));
                last_cubic = None;
                last_quad = None;
            }
            'C' | 'S' => {
                let (c1, c2, to) = if command.eq_ignore_ascii_case(&'C') {
                    (at(0), at(2), at(4))
                } else {
                    let c1 = last_cubic.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                    (c1, at(0), at(2))
                };
                if current.points.is_empty() {
                    current.points.push((x, y));
                }
                cubic(&mut current.points, (x, y), c1, c2, to);
                (x, y) = to;
                last_cubic = Some(c2);
                last_quad = None;
            }
            'Q' | 'T' => {
                let (c, to) = if command.eq_ignore_ascii_case(&'Q') {
                    (at(0), at(2))
                } else {
                    let c = last_quad.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                    (c, at(0))
                };
                if current.points.is_empty() {
                    current.points.push((x, y));
                }
                quadratic(&mut current.points, (x, y), c, to);
                (x, y) = to;
                last_quad = Some(c);
                last_cubic = None;
            }
            _ => {}
        }
    }
    contours_with(contours, current)
}

fn contours_with(mut contours: Vec<Contour>, current: Contour) -> Vec<Contour> {
    if current.points.len() > 1 {
        contours.push(current);
    }
    contours
}

enum Token {
    Command(char),
    Number(f32),
}

fn tokenize(data: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = data.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            tokens.push(Token::Command(c));
            i += 1;
        } else if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' {
            let start = i;
            let mut seen_dot = false;
            let mut seen_exp = false;
            i += 1;
            if c == '.' {
                seen_dot = true;
            }
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() {
                    i += 1;
                } else if d == '.' && !seen_dot && !seen_exp {
                    seen_dot = true;
                    i += 1;
                } else if (d == 'e' || d == 'E') && !seen_exp {
                    seen_exp = true;
                    i += 1;
                    if i < chars.len() && (chars[i] == '-' || chars[i] == '+') {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            let text: String = chars[start..i].iter().collect();
            if let Ok(n) = text.parse::<f32>() {
                tokens.push(Token::Number(n));
            }
        } else {
            i += 1;
        }
    }
    tokens
}

/// Appends a cubic Bézier from `from` (already in `points`) to `to`.
pub(crate) fn cubic(points: &mut Vec<P>, from: P, c1: P, c2: P, to: P) {
    for step in 1..=CURVE_STEPS {
        let t = step as f32 / CURVE_STEPS as f32;
        let u = 1. - t;
        let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
        points.push((
            a * from.0 + b * c1.0 + c * c2.0 + d * to.0,
            a * from.1 + b * c1.1 + c * c2.1 + d * to.1,
        ));
    }
}

fn quadratic(points: &mut Vec<P>, from: P, c: P, to: P) {
    for step in 1..=CURVE_STEPS {
        let t = step as f32 / CURVE_STEPS as f32;
        let u = 1. - t;
        points.push((
            u * u * from.0 + 2. * u * t * c.0 + t * t * to.0,
            u * u * from.1 + 2. * u * t * c.1 + t * t * to.1,
        ));
    }
}

/// A closed Catmull-Rom spline through `points` as cubic Béziers, flattened: the smooth outline that EasyUI's
/// `smoothClosedPath` (Butterfly) and `catmullRomPath` (Morphing Blob) draw.
pub(crate) fn catmull_rom_closed(points: &[P]) -> Vec<P> {
    let n = points.len();
    let mut out = Vec::with_capacity(n * CURVE_STEPS + 1);
    if n < 3 {
        return points.to_vec();
    }
    out.push(points[0]);
    for i in 0..n {
        let p0 = points[(i + n - 1) % n];
        let p1 = points[i];
        let p2 = points[(i + 1) % n];
        let p3 = points[(i + 2) % n];
        let c1 = (p1.0 + (p2.0 - p0.0) / 6., p1.1 + (p2.1 - p0.1) / 6.);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6., p2.1 - (p3.1 - p1.1) / 6.);
        cubic(&mut out, p1, c1, c2, p2);
    }
    out.pop();
    out
}

/// An ellipse as a polygon of `segments` points, clockwise on the screen.
pub(crate) fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, segments: usize) -> Vec<P> {
    (0..segments)
        .map(|i| {
            let angle = i as f32 / segments as f32 * std::f32::consts::TAU;
            (cx + rx * angle.cos(), cy + ry * angle.sin())
        })
        .collect()
}

/// A rectangle with corners of radius `r`, as a polygon.
pub(crate) fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<P> {
    let r = r.min(w / 2.).min(h / 2.).max(0.);
    if r == 0. {
        return vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
    }
    let corners = [
        (x + w - r, y + r, -90f32),
        (x + w - r, y + h - r, 0.),
        (x + r, y + h - r, 90.),
        (x + r, y + r, 180.),
    ];
    let mut out = Vec::new();
    for (cx, cy, start) in corners {
        for step in 0..=6 {
            let angle = (start + step as f32 * 15.).to_radians();
            out.push((cx + r * angle.cos(), cy + r * angle.sin()));
        }
    }
    out
}

/// One line of `text` with CSS's `letter-spacing`, which GPUI's text has no way to set: the line is shaped whole (so
/// the font's kerning stays) and its glyphs are painted `spacing` apart more, with `spacing` after the last one too,
/// as the browser does. The box is as wide as the spaced line and `line_height` high.
pub(crate) fn tracked(
    window: &mut Window,
    text: &str,
    font: &Font,
    font_size: Pixels,
    line_height: Pixels,
    spacing: Pixels,
    color: Hsla,
) -> impl gpui::IntoElement {
    use gpui::Styled;
    let line = shape(window, text, font, font_size);
    let spacing = f32::from(spacing);
    let width = line.width + spacing * line.glyphs.len() as f32;
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (x, y) = origin_of(bounds);
            let baseline = line.baseline(y, f32::from(bounds.size.height));
            paint_line(window, &line, baseline, font_size, color, |index, at| {
                x + at + spacing * index as f32
            });
        },
    )
    .flex_none()
    .w(px(width.max(0.)))
    .h(line_height)
}

/// The id of a part of the element `id` names.
pub(crate) fn child_id(id: &gpui::ElementId, name: &'static str) -> gpui::ElementId {
    gpui::ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// The top left corner of `bounds`, as a point.
pub(crate) fn origin_of(bounds: gpui::Bounds<Pixels>) -> P {
    (f32::from(bounds.origin.x), f32::from(bounds.origin.y))
}

/// The width and the height of `bounds`.
pub(crate) fn size_of(bounds: gpui::Bounds<Pixels>) -> P {
    (f32::from(bounds.size.width), f32::from(bounds.size.height))
}

fn to_point((x, y): P) -> Point<Pixels> {
    point(px(x), px(y))
}

fn bounds_of(points: impl IntoIterator<Item = P>) -> Option<(P, P)> {
    let mut iter = points.into_iter();
    let first = iter.next()?;
    Some(iter.fold((first, first), |((x0, y0), (x1, y1)), (x, y)| {
        ((x0.min(x), y0.min(y)), (x1.max(x), y1.max(y)))
    }))
}

/// How a shape is colored: one color, or a linear gradient between two points in window coordinates.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Paint<'a> {
    Solid(Hsla),
    Linear { from: P, to: P, stops: &'a [(f32, Hsla)] },
}

impl Paint<'_> {
    /// GPUI's background for a shape whose points are `points` and whose painted area spans `extent` (its
    /// bounds in window coordinates).
    fn background(&self, points: &[P], extent: (P, P), opacity: f32) -> Background {
        match *self {
            Paint::Solid(color) => color.opacity(opacity).into(),
            Paint::Linear { from, to, stops } => linear_background(points, extent, from, to, stops, opacity),
        }
    }
}

/// The color of `stops` (offsets from 0 to 1, ascending) at `t`, mixed in sRGB as SVG and the canvas mix them.
pub(crate) fn color_at(stops: &[(f32, Hsla)], t: f32) -> Hsla {
    let Some(&(first_offset, first)) = stops.first() else {
        return gpui::transparent_black();
    };
    if t <= first_offset {
        return first;
    }
    for pair in stops.windows(2) {
        let ((o0, c0), (o1, c1)) = (pair[0], pair[1]);
        if t <= o1 {
            let k = if o1 > o0 { (t - o0) / (o1 - o0) } else { 1. };
            return mix_srgb(c0, c1, k);
        }
    }
    stops[stops.len() - 1].1
}

/// Two colors mixed channel by channel in sRGB.
pub(crate) fn mix_srgb(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.into(), b.into());
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: lerp(a.r, b.r),
        g: lerp(a.g, b.g),
        b: lerp(a.b, b.b),
        a: lerp(a.a, b.a),
    }
    .into()
}

/// A GPUI gradient that colors a shape as the gradient from `from` to `to` would, between the colors it takes
/// at the two ends of the shape along the gradient (GPUI's gradients have two colors).
fn linear_background(
    points: &[P],
    ((x0, y0), (x1, y1)): (P, P),
    from: P,
    to: P,
    stops: &[(f32, Hsla)],
    opacity: f32,
) -> Background {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length_sq = dx * dx + dy * dy;
    if length_sq <= f32::EPSILON {
        return color_at(stops, 0.).opacity(opacity).into();
    }
    let t_of = |(x, y): P| ((x - from.0) * dx + (y - from.1) * dy) / length_sq;
    let (t_min, t_max) = points
        .iter()
        .map(|&p| t_of(p))
        .fold((f32::MAX, f32::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    let c0 = color_at(stops, t_min).opacity(opacity);
    let c1 = color_at(stops, t_max).opacity(opacity);
    if t_max - t_min <= 1e-4 {
        return c0.into();
    }

    // GPUI's shader projects a point onto the angle's direction squeezed to the bounds' aspect, and measures it
    // along the bounds' longer side: pick the angle whose squeezed direction is the gradient's, and the stop
    // percentages that put t_min and t_max at 0 and 1.
    let (w, h) = ((x1 - x0).max(1e-3), (y1 - y0).max(1e-3));
    let (kx, ky) = if w > h { (1., h / w) } else { (w / h, 1.) };
    let radians = (dy / ky).atan2(dx / kx);
    let angle = radians.to_degrees() + 90.;
    let (dir_x, dir_y) = (radians.cos() * kx, radians.sin() * ky);
    let length = length_sq.sqrt();
    let (ux, uy) = (dx / length, dy / length);
    let (half, side) = if dir_x.abs() > dir_y.abs() {
        (w / 2., w)
    } else {
        (h / 2., h)
    };
    let center = ((x0 + x1) / 2., (y0 + y1) / 2.);
    // The gradient's own start and end within this shape.
    let start = (from.0 + dx * t_min, from.1 + dy * t_min);
    let span = length * (t_max - t_min);
    let k = (center.0 - start.0) * ux + (center.1 - start.1) * uy;
    let p0 = (half - k) / side;
    let p1 = p0 + span / side;
    linear_gradient(
        angle.rem_euclid(360.),
        linear_color_stop(c0, p0),
        linear_color_stop(c1, p1),
    )
}

/// Fills the contours (in window coordinates), nonzero.
pub(crate) fn fill_contours(window: &mut Window, contours: &[Vec<P>], paint: Paint, opacity: f32) {
    paint_fill(window, contours, paint, opacity, false);
}

/// Fills the contours (in window coordinates), even-odd: a contour inside another cuts a hole.
pub(crate) fn fill_even_odd(window: &mut Window, contours: &[Vec<P>], paint: Paint, opacity: f32) {
    paint_fill(window, contours, paint, opacity, true);
}

fn paint_fill(window: &mut Window, contours: &[Vec<P>], paint: Paint, opacity: f32, even_odd: bool) {
    if opacity <= 0. {
        return;
    }
    let all: Vec<P> = contours.iter().flatten().copied().collect();
    let Some(extent) = bounds_of(all.iter().copied()) else {
        return;
    };
    let mut builder = PathBuilder::fill();
    if even_odd {
        builder = builder.with_style(PathStyle::Fill(FillOptions::even_odd()));
    }
    for contour in contours {
        if contour.len() < 3 {
            continue;
        }
        let points: Vec<Point<Pixels>> = contour.iter().map(|&p| to_point(p)).collect();
        builder.add_polygon(&points, true);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, paint.background(&all, extent, opacity));
    }
}

/// Strokes a polyline (in window coordinates) `width` wide.
pub(crate) fn stroke(window: &mut Window, points: &[P], closed: bool, width: f32, paint: Paint, opacity: f32) {
    stroke_dashed(window, points, closed, width, paint, opacity, None);
}

/// [`stroke`] with SVG's `stroke-dasharray`.
pub(crate) fn stroke_dashed(
    window: &mut Window,
    points: &[P],
    closed: bool,
    width: f32,
    paint: Paint,
    opacity: f32,
    dashes: Option<&[f32]>,
) {
    if points.len() < 2 || opacity <= 0. || width <= 0. {
        return;
    }
    let Some(((x0, y0), (x1, y1))) = bounds_of(points.iter().copied()) else {
        return;
    };
    let half = width / 2.;
    let extent = ((x0 - half, y0 - half), (x1 + half, y1 + half));
    let mut builder = PathBuilder::stroke(px(width));
    if let Some(dashes) = dashes {
        let dashes: Vec<Pixels> = dashes.iter().map(|&d| px(d)).collect();
        builder = builder.dash_array(&dashes);
    }
    let gpui_points: Vec<Point<Pixels>> = points.iter().map(|&p| to_point(p)).collect();
    builder.add_polygon(&gpui_points, closed);
    if let Ok(path) = builder.build() {
        window.paint_path(path, paint.background(points, extent, opacity));
    }
}

/// [`stroke`] with round ends (`stroke-linecap: round`), drawn as dots at both ends.
pub(crate) fn stroke_round(window: &mut Window, points: &[P], width: f32, paint: Paint, opacity: f32) {
    stroke(window, points, false, width, paint, opacity);
    if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
        for end in [first, last] {
            let color = match paint {
                Paint::Solid(color) => color,
                Paint::Linear { from, to, stops } => {
                    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                    let length_sq = (dx * dx + dy * dy).max(f32::EPSILON);
                    let t = ((end.0 - from.0) * dx + (end.1 - from.1) * dy) / length_sq;
                    color_at(stops, t)
                }
            };
            dot(window, end, width / 2., color.opacity(opacity));
        }
    }
}

/// A filled circle (a quad with round corners, which GPUI smooths at its edge).
pub(crate) fn dot(window: &mut Window, (x, y): P, radius: f32, color: Hsla) {
    if radius <= 0. || color.a <= 0. {
        return;
    }
    window.paint_quad(
        fill(
            bounds(
                point(px(x - radius), px(y - radius)),
                size(px(radius * 2.), px(radius * 2.)),
            ),
            color,
        )
        .corner_radii(Corners::all(px(radius))),
    );
}

/// A blurred circle: the canvas's `shadowBlur` around a dot, or CSS's `box-shadow` of a round element. `blur` is their
/// blur, which blurs with a Gaussian of half its size.
pub(crate) fn glow(window: &mut Window, (x, y): P, radius: f32, blur: f32, color: Hsla) {
    if color.a <= 0. {
        return;
    }
    let radius = radius.max(0.5);
    window.paint_shadows(
        bounds(
            point(px(x - radius), px(y - radius)),
            size(px(radius * 2.), px(radius * 2.)),
        ),
        Corners::all(px(radius)),
        &[crate::theme::shadow(0., 0., blur, 0., color)],
    );
}

/// A radial gradient, as SVG's `radialGradient` and the canvas's `createRadialGradient` with one center: the color
/// at a point is the stop at its distance from `center`, measured in `radius` (one radius per axis).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Radial<'a> {
    pub(crate) center: P,
    pub(crate) radius: (f32, f32),
    pub(crate) stops: &'a [(f32, Hsla)],
}

/// How many rings of one color show the way from `a` to `b` without steps: one for every 2 of 255 in the channel
/// that changes most, from 8 to 64.
fn ring_steps(a: Hsla, b: Hsla) -> usize {
    let (a, b): (Rgba, Rgba) = (a.into(), b.into());
    let change = [a.r - b.r, a.g - b.g, a.b - b.b, a.a - b.a]
        .into_iter()
        .fold(0f32, |most, d| most.max(d.abs()));
    ((change * 255. / 2.).ceil() as usize).clamp(8, 64)
}

/// Fills the convex polygon `shape` (in its own coordinates) with `gradient`, then maps it to the window with
/// `transform`. The gradient is painted as rings of one color each, so a translucent gradient stays translucent.
pub(crate) fn fill_radial(window: &mut Window, shape: &[P], gradient: Radial, transform: &Affine, opacity: f32) {
    if gradient.stops.is_empty() || opacity <= 0. {
        return;
    }
    let (cx, cy) = gradient.center;
    let (rx, ry) = gradient.radius;
    // Ring edges: each interval between two stops in at least eight rings, so a stop near the edge still shows, and
    // in more when its colors are far apart, so that neighboring rings differ by about 2 of 255 and show no steps.
    let mut edges = vec![0f32];
    let mut previous = 0f32;
    for &(offset, color) in gradient.stops {
        let offset = offset.clamp(0., 1.);
        if offset > previous {
            let steps = ring_steps(color_at(gradient.stops, previous), color);
            for step in 1..=steps {
                edges.push(previous + (offset - previous) * step as f32 / steps as f32);
            }
            previous = offset;
        }
    }
    if previous < 1. {
        edges.push(1.);
    }
    let clip = |t: f32| -> Vec<P> {
        if t <= 0. {
            Vec::new()
        } else {
            clip_convex(&ellipse(cx, cy, rx * t, ry * t, 64), shape)
        }
    };
    let to_window = |points: Vec<P>| transform.apply_all(&points);

    // Past the last ring, the last stop's color.
    let outermost = clip(1.);
    let last = gradient.stops[gradient.stops.len() - 1].1;
    let mut contours = vec![to_window(shape.to_vec())];
    if outermost.len() >= 3 {
        contours.push(to_window(outermost.clone()));
    }
    fill_even_odd(window, &contours, Paint::Solid(last), opacity);

    let mut outer = outermost;
    for pair in edges.windows(2).rev() {
        let (t0, t1) = (pair[0], pair[1]);
        let inner = clip(t0);
        if outer.len() >= 3 {
            let color = color_at(gradient.stops, (t0 + t1) / 2.);
            let mut contours = vec![to_window(outer)];
            if inner.len() >= 3 {
                contours.push(to_window(inner.clone()));
            }
            fill_even_odd(window, &contours, Paint::Solid(color), opacity);
        }
        outer = inner;
    }
}

/// A linear gradient with any number of stops, from `from` (offset 0) to `to` (offset 1): SVG's `linearGradient`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Linear<'a> {
    pub(crate) from: P,
    pub(crate) to: P,
    pub(crate) stops: &'a [(f32, Hsla)],
}

/// Fills the polygon `shape` (in its own coordinates) with `gradient`, then maps it to the window with `transform`.
/// GPUI's gradients have two colors, so the shape is cut into one band per pair of neighboring stops.
pub(crate) fn fill_linear(window: &mut Window, shape: &[P], gradient: Linear, transform: &Affine, opacity: f32) {
    let Linear { from, to, stops } = gradient;
    if shape.len() < 3 || stops.is_empty() || opacity <= 0. {
        return;
    }
    let paint = Paint::Linear {
        from: transform.apply(from),
        to: transform.apply(to),
        stops,
    };
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = (dx * dx + dy * dy).sqrt();
    let Some(((x0, y0), (x1, y1))) = bounds_of(shape.iter().copied()) else {
        return;
    };
    if length <= 1e-4 {
        let color = color_at(stops, 0.);
        fill_contours(window, &[transform.apply_all(shape)], Paint::Solid(color), opacity);
        return;
    }
    let (ux, uy) = (dx / length, dy / length);
    let t_of = |(x, y): P| ((x - from.0) * ux + (y - from.1) * uy) / length;
    let (t_min, t_max) = shape
        .iter()
        .map(|&p| t_of(p))
        .fold((f32::MAX, f32::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    let mut edges = vec![t_min];
    edges.extend(stops.iter().map(|&(t, _)| t).filter(|&t| t > t_min && t < t_max));
    edges.push(t_max);
    if edges.len() == 2 {
        fill_contours(window, &[transform.apply_all(shape)], paint, opacity);
        return;
    }
    let center = ((x0 + x1) / 2., (y0 + y1) / 2.);
    let reach = (x1 - x0).hypot(y1 - y0) + (center.0 - from.0).hypot(center.1 - from.1) + 1.;
    // Opaque bands overlap by half a pixel, so their smoothed edges leave no seam.
    let opaque = opacity >= 1. && stops.iter().all(|&(_, color)| color.a >= 1.);
    let overlap = if opaque {
        0.5 / (length * transform.scale_factor()).max(1e-3)
    } else {
        0.
    };
    let at = |t: f32, side: f32| (from.0 + dx * t - uy * reach * side, from.1 + dy * t + ux * reach * side);
    for pair in edges.windows(2) {
        let (a, b) = (pair[0] - overlap, pair[1] + overlap);
        let band = [at(a, -1.), at(b, -1.), at(b, 1.), at(a, 1.)];
        let piece = clip_convex(shape, &band);
        if piece.len() >= 3 {
            fill_contours(window, &[transform.apply_all(&piece)], paint, opacity);
        }
    }
}

/// Strokes the polyline `points` (in window coordinates) `width` wide with `gradient` (in window coordinates) of any
/// number of stops: the line is cut where it crosses a stop, so each piece's two-color gradient is exact.
pub(crate) fn stroke_linear(
    window: &mut Window,
    points: &[P],
    closed: bool,
    width: f32,
    gradient: Linear,
    opacity: f32,
) {
    let Linear { from, to, stops } = gradient;
    if points.len() < 2 || stops.is_empty() {
        return;
    }
    let paint = Paint::Linear { from, to, stops };
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length_sq = dx * dx + dy * dy;
    if length_sq <= f32::EPSILON {
        stroke(window, points, closed, width, paint, opacity);
        return;
    }
    let t_of = |(x, y): P| ((x - from.0) * dx + (y - from.1) * dy) / length_sq;
    let mut line = points.to_vec();
    if closed {
        line.push(points[0]);
    }
    let mut pieces: Vec<Vec<P>> = vec![vec![line[0]]];
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (ta, tb) = (t_of(a), t_of(b));
        let mut crossings: Vec<f32> = stops
            .iter()
            .map(|&(t, _)| t)
            .filter(|&t| t > ta.min(tb) && t < ta.max(tb))
            .collect();
        crossings.sort_by(|x, y| if ta < tb { x.total_cmp(y) } else { y.total_cmp(x) });
        for t in crossings {
            let k = (t - ta) / (tb - ta);
            let cut = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
            if let Some(piece) = pieces.last_mut() {
                piece.push(cut);
            }
            pieces.push(vec![cut]);
        }
        if let Some(piece) = pieces.last_mut() {
            piece.push(b);
        }
    }
    if pieces.len() == 1 {
        stroke(window, points, closed, width, paint, opacity);
        return;
    }
    for piece in pieces {
        stroke(window, &piece, false, width, paint, opacity);
    }
}

/// The outline of the polyline `points` stroked `width` wide with round ends, as polygons to fill: the body, then
/// a disc at each end. For strokes painted with [`fill_linear`].
pub(crate) fn stroke_outline(points: &[P], width: f32) -> Vec<Vec<P>> {
    if points.len() < 2 {
        return Vec::new();
    }
    let half = width / 2.;
    let normal = |a: P, b: P| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy).max(1e-6);
        (-dy / length, dx / length)
    };
    let last = points.len() - 1;
    let normals: Vec<P> = (0..points.len())
        .map(|i| {
            let before = normal(points[i.saturating_sub(1)], points[i.max(1).min(last)]);
            let after = normal(points[i.min(last - 1)], points[(i + 1).min(last)]);
            let (x, y) = (before.0 + after.0, before.1 + after.1);
            let length = x.hypot(y).max(1e-6);
            (x / length, y / length)
        })
        .collect();
    let left = points
        .iter()
        .zip(&normals)
        .map(|(&(x, y), &(nx, ny))| (x + nx * half, y + ny * half));
    let right = points
        .iter()
        .zip(&normals)
        .map(|(&(x, y), &(nx, ny))| (x - nx * half, y - ny * half));
    let mut body: Vec<P> = left.collect();
    body.extend(right.rev());
    let (start, end) = (points[0], points[last]);
    vec![
        body,
        ellipse(start.0, start.1, half, half, 16),
        ellipse(end.0, end.1, half, half, 16),
    ]
}

/// The part of convex polygon `subject` inside convex polygon `clip` (Sutherland–Hodgman).
pub(crate) fn clip_convex(subject: &[P], clip: &[P]) -> Vec<P> {
    if clip.len() < 3 {
        return Vec::new();
    }
    let area: f32 = clip
        .iter()
        .zip(clip.iter().cycle().skip(1))
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum();
    let sign = if area >= 0. { 1. } else { -1. };
    let mut output = subject.to_vec();
    for i in 0..clip.len() {
        if output.is_empty() {
            break;
        }
        let a = clip[i];
        let b = clip[(i + 1) % clip.len()];
        let inside = |p: P| sign * ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)) >= 0.;
        let intersect = |p: P, q: P| {
            let (ex, ey) = (b.0 - a.0, b.1 - a.1);
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let denominator = ex * dy - ey * dx;
            if denominator.abs() < 1e-9 {
                return p;
            }
            let t = (ex * (a.1 - p.1) - ey * (a.0 - p.0)) / denominator;
            (p.0 + dx * t, p.1 + dy * t)
        };
        let input = std::mem::take(&mut output);
        for j in 0..input.len() {
            let current = input[j];
            let previous = input[(j + input.len() - 1) % input.len()];
            match (inside(previous), inside(current)) {
                (true, true) => output.push(current),
                (true, false) => output.push(intersect(previous, current)),
                (false, true) => {
                    output.push(intersect(previous, current));
                    output.push(current);
                }
                (false, false) => {}
            }
        }
    }
    output
}

/// A glyph shaped once, to paint many times.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Glyph {
    pub(crate) font_id: FontId,
    pub(crate) id: GlyphId,
    pub(crate) advance: f32,
}

/// A line of text shaped once, to paint many times.
#[derive(Clone, Debug, Default)]
pub(crate) struct Line {
    /// Each glyph, and its x from the start of the line.
    pub(crate) glyphs: Vec<(Glyph, f32)>,
    pub(crate) width: f32,
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
}

impl Line {
    /// The baseline's y in a line box `height` high that starts at `top`, as GPUI places text.
    pub(crate) fn baseline(&self, top: f32, height: f32) -> f32 {
        top + (height - self.ascent - self.descent) / 2. + self.ascent
    }
}

/// Shapes `text` in `font` at `font_size`.
pub(crate) fn shape(window: &mut Window, text: &str, font: &Font, font_size: Pixels) -> Line {
    if text.is_empty() {
        return Line::default();
    }
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(SharedString::from(text.to_string()), font_size, &[run], None);
    let mut glyphs: Vec<(FontId, GlyphId, f32)> = Vec::new();
    for run in &line.runs {
        for glyph in &run.glyphs {
            glyphs.push((run.font_id, glyph.id, f32::from(glyph.position.x)));
        }
    }
    let width = f32::from(line.width);
    let mut out = Vec::with_capacity(glyphs.len());
    for (i, &(font_id, id, x)) in glyphs.iter().enumerate() {
        let next = glyphs.get(i + 1).map_or(width, |g| g.2);
        out.push((
            Glyph {
                font_id,
                id,
                advance: next - x,
            },
            x,
        ));
    }
    Line {
        glyphs: out,
        width,
        ascent: f32::from(line.ascent),
        descent: f32::from(line.descent),
    }
}

/// Paints `line` with its baseline at `baseline`, each glyph at the x `place` gives for its index and its x in the
/// line.
pub(crate) fn paint_line(
    window: &mut Window,
    line: &Line,
    baseline: f32,
    font_size: Pixels,
    color: Hsla,
    place: impl Fn(usize, f32) -> f32,
) {
    if color.a <= 0. {
        return;
    }
    for (index, &(glyph, x)) in line.glyphs.iter().enumerate() {
        paint_glyph(window, glyph, (place(index, x), baseline), font_size, color);
    }
}

/// Paints `glyph` with its baseline's start at `origin`.
pub(crate) fn paint_glyph(window: &mut Window, glyph: Glyph, origin: P, font_size: Pixels, color: Hsla) {
    if color.a <= 0. {
        return;
    }
    let _ = window.paint_glyph(to_point(origin), glyph.font_id, glyph.id, font_size, color);
}

thread_local! {
    static SEED: Cell<u64> = Cell::new(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0x2545_f491_4f6c_dd1d, |d| d.as_nanos() as u64)
            | 1,
    );
}

/// A random number from 0 (included) to 1 (excluded), as `Math.random()`.
pub(crate) fn random() -> f32 {
    SEED.with(|seed| {
        // xorshift64*
        let mut x = seed.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        seed.set(x);
        ((x.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32) / (1u64 << 24) as f32
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_straight_stroke_outlines_a_rectangle_with_round_ends() {
        let outline = stroke_outline(&[(0., 0.), (5., 0.), (10., 0.)], 4.);
        assert_eq!(outline.len(), 3);
        let body = &outline[0];
        let expected = [(0., 2.), (5., 2.), (10., 2.), (10., -2.), (5., -2.), (0., -2.)];
        for (point, expected) in body.iter().zip(expected) {
            assert!(
                (point.0 - expected.0).abs() < 1e-5 && (point.1 - expected.1).abs() < 1e-5,
                "{body:?}"
            );
        }
        assert!(outline[2].iter().all(|&(x, y)| ((x - 10.).hypot(y) - 2.).abs() < 1e-4));
    }

    #[test]
    fn affine_then_applies_the_inner_transform_first() {
        // SVG's `translate(100 0) scale(-1 1) translate(-100 0)` mirrors about x = 100.
        let mirror = Affine::translate(-100., 0.)
            .then(Affine::scale(-1., 1.))
            .then(Affine::translate(100., 0.));
        let (x, y) = mirror.apply((130., 7.));
        assert!((x - 70.).abs() < 1e-4 && (y - 7.).abs() < 1e-4);
        let (x, y) = Affine::rotate_about(90., 10., 10.).apply((20., 10.));
        assert!((x - 10.).abs() < 1e-4 && (y - 20.).abs() < 1e-4, "{x} {y}");
    }

    #[test]
    fn parse_path_reads_relative_and_implicit_commands() {
        let contours = parse_path("M254 332 q 6 -2 10 4 q -2 8 -10 6 z");
        assert_eq!(contours.len(), 1);
        assert!(contours[0].closed);
        let last = *contours[0].points.last().unwrap();
        assert!((last.0 - 254.).abs() < 1e-3 && (last.1 - 342.).abs() < 1e-3, "{last:?}");

        let contours = parse_path("M100 115V164");
        assert_eq!(contours[0].points, vec![(100., 115.), (100., 164.)]);

        let contours = parse_path("M 1,2 3,4 5,6");
        assert_eq!(contours[0].points, vec![(1., 2.), (3., 4.), (5., 6.)]);
    }

    #[test]
    fn clip_convex_keeps_the_overlap() {
        let square = [(0., 0.), (10., 0.), (10., 10.), (0., 10.)];
        let shifted = [(5., 5.), (15., 5.), (15., 15.), (5., 15.)];
        let overlap = clip_convex(&shifted, &square);
        let ((x0, y0), (x1, y1)) = bounds_of(overlap.iter().copied()).unwrap();
        assert!((x0 - 5.).abs() < 1e-4 && (y0 - 5.).abs() < 1e-4);
        assert!((x1 - 10.).abs() < 1e-4 && (y1 - 10.).abs() < 1e-4);
        // The other way round the polygon is, the same overlap.
        let reversed: Vec<P> = square.iter().rev().copied().collect();
        assert_eq!(clip_convex(&shifted, &reversed).len(), overlap.len());
    }

    #[test]
    fn color_at_mixes_between_stops_and_holds_past_the_ends() {
        let red: Hsla = gpui::rgb(0xff0000).into();
        let blue: Hsla = gpui::rgb(0x0000ff).into();
        let stops = [(0.2, red), (0.8, blue)];
        let mid: Rgba = color_at(&stops, 0.5).into();
        assert!((mid.r - 0.5).abs() < 1e-3 && (mid.b - 0.5).abs() < 1e-3);
        let end: Rgba = color_at(&stops, 1.).into();
        assert!(end.b > 0.99 && end.r < 0.01);
    }
}
