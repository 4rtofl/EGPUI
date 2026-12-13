//! What the effects' `<canvas>` code draws, for GPUI: random numbers as `Math.random()` gives them, a clock that
//! steps a simulation at 60 frames a second, shapes made of triangles, gradients drawn as bands of solid color, and
//! framer-motion's keyframes.
//!
//! GPUI draws a frame from scratch each time and fills a path with one color, so a canvas gradient becomes many
//! thin bands, each a path of one color, and a round-capped line becomes a rectangle and two half discs.

use std::{
    f32::consts::PI,
    sync::Arc,
    sync::atomic::{AtomicU64, Ordering},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use gpui::{
    App, Background, Corners, Hsla, Image, ImageFormat, Path, Pixels, Point, RenderImage, Rgba, Window, fill, point,
    px, size,
};

use crate::motion::Easing;

/// Random numbers in `[0, 1)`, as `Math.random()`.
pub(crate) struct Rng(u64);

impl Rng {
    /// A generator seeded from the clock, different for each one made.
    pub(crate) fn new() -> Self {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0);
        Self(
            time ^ COUNT
                .fetch_add(1, Ordering::Relaxed)
                .wrapping_mul(0x9e37_79b9_7f4a_7c15),
        )
    }

    /// The next number in `[0, 1)`.
    pub(crate) fn next(&mut self) -> f32 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    }

    /// A number in `[from, from + span)`.
    pub(crate) fn span(&mut self, from: f32, span: f32) -> f32 {
        from + self.next() * span
    }

    /// One of `items`, each as likely.
    pub(crate) fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let index = ((self.next() * items.len() as f32) as usize).min(items.len() - 1);
        &items[index]
    }
}

/// The frames of 60 a second that have passed: the canvas effects advance their simulation once a frame of
/// `requestAnimationFrame`, so they are stepped at 60 a second whatever the display's rate.
#[derive(Default)]
pub(crate) struct FrameClock {
    last: Option<Instant>,
    pending: f32,
}

const FRAME: f32 = 1. / 60.;

impl FrameClock {
    /// How many frames to step now: 1 the first time, then as many as have passed since the last call.
    pub(crate) fn advance(&mut self, now: Instant) -> u32 {
        let Some(last) = self.last.replace(now) else {
            return 1;
        };
        let elapsed = now.saturating_duration_since(last).as_secs_f32();
        if elapsed > 0.25 {
            // A browser stops drawing a page that is hidden, and goes on from where it was.
            self.pending = 0.;
            return 1;
        }
        self.pending += elapsed;
        // A frame comes due a quarter early, so that a 60 Hz display's jitter steps once each frame.
        let steps = (self.pending / FRAME + 0.25).floor().max(0.);
        self.pending -= steps * FRAME;
        steps as u32
    }

    /// Starts over: the next call returns 1.
    pub(crate) fn reset(&mut self) {
        self.last = None;
        self.pending = 0.;
    }
}

/// `0xRRGGBB` as a color, with `alpha`.
pub(crate) fn rgba(color: u32, alpha: f32) -> Rgba {
    Rgba {
        r: ((color >> 16) & 0xff) as f32 / 255.,
        g: ((color >> 8) & 0xff) as f32 / 255.,
        b: (color & 0xff) as f32 / 255.,
        a: alpha,
    }
}

/// `color` with its alpha multiplied by `factor` (canvas's `globalAlpha`), clamped to 0 to 1.
pub(crate) fn faded(color: Rgba, factor: f32) -> Hsla {
    Rgba {
        a: (color.a * factor).clamp(0., 1.),
        ..color
    }
    .into()
}

/// A color stop of a gradient: where it is (0 to 1) and its color.
pub(crate) type Stop = (f32, Rgba);

/// The color of a gradient at `t`. Canvas gradients mix the channels as they are; CSS gradients mix them multiplied
/// by alpha (`premultiplied`), so a stop of `transparent` does not darken its neighbour.
pub(crate) fn gradient_at(stops: &[Stop], t: f32, premultiplied: bool) -> Rgba {
    let (first, last) = (stops[0], stops[stops.len() - 1]);
    if t <= first.0 {
        return first.1;
    }
    if t >= last.0 {
        return last.1;
    }
    let index = stops.windows(2).position(|pair| t <= pair[1].0).unwrap_or(0);
    let ((t0, a), (t1, b)) = (stops[index], stops[index + 1]);
    let k = if t1 > t0 { (t - t0) / (t1 - t0) } else { 1. };
    let mix = |x: f32, y: f32| x + (y - x) * k;
    let alpha = mix(a.a, b.a);
    if premultiplied && alpha > 0. {
        let channel = |x: f32, y: f32| mix(x * a.a, y * b.a) / alpha;
        Rgba {
            r: channel(a.r, b.r),
            g: channel(a.g, b.g),
            b: channel(a.b, b.b),
            a: alpha,
        }
    } else {
        Rgba {
            r: mix(a.r, b.r),
            g: mix(a.g, b.g),
            b: mix(a.b, b.b),
            a: alpha,
        }
    }
}

/// A shape made of triangles that do not overlap, filled with one color: overlapping triangles of one path would
/// be blended twice where they meet.
pub(crate) struct Mesh {
    path: Option<Path<Pixels>>,
}

impl Mesh {
    /// An empty shape.
    pub(crate) fn new() -> Self {
        Self { path: None }
    }

    /// Whether nothing has been added.
    pub(crate) fn is_empty(&self) -> bool {
        self.path.is_none()
    }

    /// Adds a triangle.
    pub(crate) fn triangle(&mut self, a: Point<Pixels>, b: Point<Pixels>, c: Point<Pixels>) {
        let solid = point(0., 1.);
        self.path
            .get_or_insert_with(|| Path::new(a))
            .push_triangle((a, b, c), (solid, solid, solid));
    }

    /// Adds a convex polygon (or one that every point of it sees `points[0]` from).
    pub(crate) fn fan(&mut self, points: &[Point<Pixels>]) {
        for pair in points[1..].windows(2) {
            self.triangle(points[0], pair[0], pair[1]);
        }
    }

    /// Adds a disc.
    pub(crate) fn disc(&mut self, center: Point<Pixels>, radius: f32) {
        let segments = segments_for(radius);
        let at = |i: usize| {
            let angle = i as f32 / segments as f32 * 2. * PI;
            point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()))
        };
        for i in 0..segments {
            self.triangle(center, at(i), at(i + 1));
        }
    }

    /// Adds a line from `from` to `to`, `width` wide, with round ends when `round` (canvas's `lineCap = "round"`)
    /// and square ends at the points themselves when not (`"butt"`).
    pub(crate) fn line(&mut self, from: Point<Pixels>, to: Point<Pixels>, width: f32, round: bool) {
        let (dx, dy) = (f32::from(to.x - from.x), f32::from(to.y - from.y));
        let length = (dx * dx + dy * dy).sqrt();
        let half = width / 2.;
        if length < 1e-4 {
            if round {
                self.disc(from, half);
            }
            return;
        }
        let (nx, ny) = (-dy / length * half, dx / length * half);
        let offset = |p: Point<Pixels>, k: f32| point(p.x + px(nx * k), p.y + px(ny * k));
        let (a, b, c, d) = (offset(from, 1.), offset(to, 1.), offset(to, -1.), offset(from, -1.));
        self.triangle(a, b, c);
        self.triangle(a, c, d);
        if round {
            let base = ny.atan2(nx);
            self.half_disc(to, half, base, -1.);
            self.half_disc(from, half, base, 1.);
        }
    }

    /// Half a disc at `center`, from the angle `start` turning by π in the direction `turn` (1 or -1).
    fn half_disc(&mut self, center: Point<Pixels>, radius: f32, start: f32, turn: f32) {
        let segments = (segments_for(radius) / 2).max(3);
        let at = |i: usize| {
            let angle = start + turn * PI * i as f32 / segments as f32;
            point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()))
        };
        for i in 0..segments {
            self.triangle(center, at(i), at(i + 1));
        }
    }

    /// Paints the shape, if any, in `color`.
    pub(crate) fn paint(self, window: &mut Window, color: impl Into<Background>) {
        if let Some(path) = self.path {
            window.paint_path(path, color);
        }
    }
}

/// Enough segments for a circle of `radius` to look round.
fn segments_for(radius: f32) -> usize {
    ((radius.max(0.).sqrt() * 4.).ceil() as usize).clamp(8, 128)
}

/// A star of four points `2r` from `center`, each side a quadratic curve bowed to the center (canvas's
/// `quadraticCurveTo` with the center as its control point).
pub(crate) fn star(window: &mut Window, center: Point<Pixels>, r: f32, color: Hsla) {
    let tips = [(0., -2. * r), (2. * r, 0.), (0., 2. * r), (-2. * r, 0.), (0., -2. * r)];
    let mut mesh = Mesh::new();
    const STEPS: usize = 6;
    for pair in tips.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        // With its control point at the center, the curve is (1 - t)² p0 + t² p1 from the center.
        let at = |t: f32| {
            let (a, b) = ((1. - t) * (1. - t), t * t);
            point(center.x + px(a * x0 + b * x1), center.y + px(a * y0 + b * y1))
        };
        for step in 0..STEPS {
            mesh.triangle(
                center,
                at(step as f32 / STEPS as f32),
                at((step + 1) as f32 / STEPS as f32),
            );
        }
    }
    mesh.paint(window, color);
}

/// A disc, as a quad with round corners.
pub(crate) fn circle(window: &mut Window, center: Point<Pixels>, radius: f32, color: impl Into<Background>) {
    if radius <= 0. {
        return;
    }
    let r = px(radius);
    let mut quad = fill(
        gpui::Bounds::new(point(center.x - r, center.y - r), size(r * 2., r * 2.)),
        color,
    );
    quad.corner_radii = Corners::all(r);
    window.paint_quad(quad);
}

/// An ellipse a radial gradient spreads over: canvas's `createRadialGradient` with one center, or CSS's
/// `radial-gradient(ellipse …)`.
#[derive(Clone, Copy)]
pub(crate) struct Ellipse {
    /// Its center.
    pub center: Point<Pixels>,
    /// Its radius along its own x axis, at gradient position 1.
    pub radius_x: f32,
    /// Its radius along its own y axis, at gradient position 1.
    pub radius_y: f32,
    /// How far (radians) its x axis is turned clockwise.
    pub angle: f32,
}

impl Ellipse {
    /// A circle of `radius`.
    pub(crate) fn circle(center: Point<Pixels>, radius: f32) -> Self {
        Self {
            center,
            radius_x: radius,
            radius_y: radius,
            angle: 0.,
        }
    }

    /// The point at the fraction `r` of the radius, at `theta` around the center.
    fn at(&self, r: f32, theta: f32) -> Point<Pixels> {
        let (x, y) = (self.radius_x * r * theta.cos(), self.radius_y * r * theta.sin());
        let (sin, cos) = self.angle.sin_cos();
        point(
            self.center.x + px(x * cos - y * sin),
            self.center.y + px(x * sin + y * cos),
        )
    }
}

/// How a radial gradient is drawn: its stops, in how many rings, mixed as CSS or as a canvas mixes them, and an
/// opacity over it all (canvas's `globalAlpha`).
pub(crate) struct Gradient<'a> {
    pub stops: &'a [Stop],
    pub bands: usize,
    pub premultiplied: bool,
    pub alpha: f32,
}

/// A radial gradient over `ellipse`: position 0 of the gradient at the fraction `from` of the radius, position 1
/// at `to`, in rings of solid color. Inside `from` it is the first stop's color; past `to`, nothing.
pub(crate) fn radial_gradient(window: &mut Window, ellipse: Ellipse, from: f32, to: f32, gradient: Gradient) {
    let Gradient {
        stops,
        bands,
        premultiplied,
        alpha,
    } = gradient;
    let segments = segments_for(ellipse.radius_x.max(ellipse.radius_y) * to);
    let ring = |r: f32| -> Vec<Point<Pixels>> {
        (0..=segments)
            .map(|i| ellipse.at(r, i as f32 / segments as f32 * 2. * PI))
            .collect()
    };
    let first = stops[0].1;
    if from > 0. && first.a * alpha > 0. {
        let mut mesh = Mesh::new();
        let outer = ring(from);
        for pair in outer.windows(2) {
            mesh.triangle(ellipse.center, pair[0], pair[1]);
        }
        mesh.paint(window, faded(first, alpha));
    }
    let mut inner = (from > 0.).then(|| ring(from));
    for band in 0..bands {
        let r = from + (to - from) * (band + 1) as f32 / bands as f32;
        let outer = ring(r);
        let color = gradient_at(stops, (band as f32 + 0.5) / bands as f32, premultiplied);
        if color.a * alpha > 0.002 {
            let mut mesh = Mesh::new();
            match &inner {
                Some(inner) => {
                    for i in 0..segments {
                        mesh.triangle(inner[i], outer[i], outer[i + 1]);
                        mesh.triangle(inner[i], outer[i + 1], inner[i + 1]);
                    }
                }
                None => {
                    for pair in outer.windows(2) {
                        mesh.triangle(ellipse.center, pair[0], pair[1]);
                    }
                }
            }
            mesh.paint(window, faded(color, alpha));
        }
        inner = Some(outer);
    }
}

/// A line along a canvas linear gradient, with round ends when `round`: it goes from `from` to `to`, which are at
/// the positions `span` of the gradient, in `pieces` pieces of solid color, with `alpha` over it all.
#[allow(clippy::too_many_arguments)]
pub(crate) fn gradient_line(
    window: &mut Window,
    (from, to): (Point<Pixels>, Point<Pixels>),
    span: (f32, f32),
    width: f32,
    stops: &[Stop],
    pieces: usize,
    round: bool,
    alpha: f32,
) {
    let at = |t: f32| point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
    for piece in 0..pieces {
        let (t0, t1) = (piece as f32 / pieces as f32, (piece + 1) as f32 / pieces as f32);
        let color = gradient_at(stops, span.0 + (span.1 - span.0) * (t0 + t1) / 2., false);
        if color.a * alpha <= 0.002 {
            continue;
        }
        let mut mesh = Mesh::new();
        mesh.line(at(t0), at(t1), width, false);
        let half = width / 2.;
        if round && piece == 0 {
            let (dx, dy) = (f32::from(to.x - from.x), f32::from(to.y - from.y));
            mesh.half_disc(from, half, dx.atan2(-dy), 1.);
        }
        if round && piece + 1 == pieces {
            let (dx, dy) = (f32::from(to.x - from.x), f32::from(to.y - from.y));
            mesh.half_disc(to, half, dx.atan2(-dy), -1.);
        }
        mesh.paint(window, faded(color, alpha));
    }
}

/// framer-motion's keyframes: the value at `progress` (0 to 1) of moving through `values`, reached at `times`
/// (spaced evenly when `None`), each step along `easing`.
pub(crate) fn keyframes(values: &[f32], times: Option<&[f32]>, easing: Easing, progress: f32) -> f32 {
    let last = values.len() - 1;
    if last == 0 {
        return values[0];
    }
    let progress = progress.clamp(0., 1.);
    let time = |i: usize| times.map_or(i as f32 / last as f32, |times| times[i]);
    let index = (1..=last).find(|&i| progress <= time(i)).unwrap_or(last);
    let (t0, t1) = (time(index - 1), time(index));
    let k = if t1 > t0 { (progress - t0) / (t1 - t0) } else { 1. };
    values[index - 1] + (values[index] - values[index - 1]) * easing.apply(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframes_pass_through_each_value_at_its_time() {
        let values = [0., 0., -6.5, -4.55, 1.5, 0.];
        let times = [0., 0.22, 0.48, 0.70, 0.88, 1.];
        for (value, time) in values.iter().zip(times) {
            let at = keyframes(&values, Some(&times), Easing::EASE_IN_OUT, time);
            assert!((at - value).abs() < 1e-4, "{time}: {at}");
        }
        // Halfway between two keyframes, an ease-in-out step is halfway between their values.
        let mid = keyframes(&[0., 10.], None, Easing::EASE_IN_OUT, 0.5);
        assert!((mid - 5.).abs() < 1e-2);
    }

    #[test]
    fn gradients_hold_their_ends_and_mix_between_stops() {
        let stops = [
            (0., rgba(0xff0000, 1.)),
            (0.5, rgba(0x00ff00, 1.)),
            (1., rgba(0x0000ff, 0.)),
        ];
        assert_eq!(gradient_at(&stops, -1., false).r, 1.);
        let quarter = gradient_at(&stops, 0.25, false);
        assert!((quarter.r - 0.5).abs() < 1e-5 && (quarter.g - 0.5).abs() < 1e-5);
        // Toward a transparent stop, a premultiplied mix keeps the color; a plain one moves to the stop's channels.
        let fading = gradient_at(&stops, 0.75, true);
        assert!((fading.g - 1.).abs() < 1e-5 && (fading.a - 0.5).abs() < 1e-5);
        assert!((gradient_at(&stops, 0.75, false).g - 0.5).abs() < 1e-5);
    }

    #[test]
    fn a_60_hz_clock_steps_once_a_frame_and_a_120_hz_one_every_other_frame() {
        let start = Instant::now();
        let mut clock = FrameClock::default();
        assert_eq!(clock.advance(start), 1);
        let at = |ms: f32| start + std::time::Duration::from_secs_f32(ms / 1000.);
        let steps: Vec<u32> = (1..=6)
            .map(|i| clock.advance(at(i as f32 * 16.7 + if i % 2 == 0 { 2. } else { -2. })))
            .collect();
        assert_eq!(steps, [1; 6]);
        let mut clock = FrameClock::default();
        clock.advance(start);
        let total: u32 = (1..=120).map(|i| clock.advance(at(i as f32 * 1000. / 120.))).sum();
        assert!((59..=61).contains(&total), "{total}");
    }
}

/// The size of a BMP's headers: the file's, and a `BITMAPV4HEADER`.
pub(crate) const BMP_HEADER: usize = 14 + 108;

/// Starts a 32-bit BMP of `width` × `height` pixels in `out` and gives its pixels, all transparent: from the top row
/// down, each pixel its blue, green, red and alpha bytes, the colors not premultiplied by the alpha.
pub(crate) fn bmp(out: &mut Vec<u8>, width: usize, height: usize) -> &mut [u8] {
    let data = width * height * 4;
    out.clear();
    out.reserve(BMP_HEADER + data);
    out.extend(b"BM");
    out.extend(((BMP_HEADER + data) as u32).to_le_bytes());
    out.extend([0; 4]);
    out.extend((BMP_HEADER as u32).to_le_bytes());
    out.extend(108u32.to_le_bytes());
    out.extend((width as i32).to_le_bytes());
    // A negative height: the rows go from the top down.
    out.extend((-(height as i32)).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    // BI_BITFIELDS, so that the masks below give the alpha channel.
    out.extend(3u32.to_le_bytes());
    out.extend((data as u32).to_le_bytes());
    out.extend(2835u32.to_le_bytes());
    out.extend(2835u32.to_le_bytes());
    out.extend([0; 8]);
    for mask in [0x00ff_0000u32, 0x0000_ff00, 0x0000_00ff, 0xff00_0000] {
        out.extend(mask.to_le_bytes());
    }
    out.extend(b"BGRs");
    out.extend([0; 48]);
    out.resize(BMP_HEADER + data, 0);
    &mut out[BMP_HEADER..]
}

/// The picture of a BMP that [`bmp`] made, for `window.paint_image`.
pub(crate) fn bmp_image(bytes: Vec<u8>, cx: &App) -> Option<Arc<RenderImage>> {
    Image::from_bytes(ImageFormat::Bmp, bytes)
        .to_image_data(cx.svg_renderer())
        .ok()
}

/// The picture of an SVG document, at the size its `width` and `height` give in pixels. `scratch` keeps the memory
/// for the next one.
pub(crate) fn svg_image(svg: &str, cx: &App, scratch: &mut Vec<u8>) -> Option<Arc<RenderImage>> {
    let rendered = Image::from_bytes(ImageFormat::Svg, svg.as_bytes().to_vec())
        .to_image_data(cx.svg_renderer())
        .ok()?;
    let source = rendered.as_bytes(0)?;
    let size = rendered.size(0);
    // GPUI gives an SVG's pixels as resvg makes them, premultiplied RGBA, but draws an image's as straight BGRA: a
    // BMP of straight colors comes out right.
    let pixels = bmp(scratch, size.width.0 as usize, size.height.0 as usize);
    for (pixel, rgba) in pixels.chunks_exact_mut(4).zip(source.chunks_exact(4)) {
        let a = rgba[3];
        if a > 0 {
            let straight = |c: u8| ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
            pixel.copy_from_slice(&[straight(rgba[2]), straight(rgba[1]), straight(rgba[0]), a]);
        }
    }
    bmp_image(scratch.clone(), cx)
}
