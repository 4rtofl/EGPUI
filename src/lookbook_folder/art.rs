// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The pictures a [`super::LookbookFolder`] is made of: SVG documents with the gradients, blurs and shadows of
//! EasyUI's CSS, rasterized on background threads once for each size of the folder.

use std::fmt::Write;
use std::sync::Arc;

use gpui::{RenderImage, Rgba, SMOOTH_SVG_SCALE_FACTOR, SvgRenderer, SvgSize};

use crate::canvas_2d::{Mix, Stop, gradient_at, rgba_stop};
use crate::photo;

/// How far a picture of the cover or of the back reaches past the folder's box, for their shadows and the clips.
const MARGIN: f32 = 84.;
/// [`MARGIN`] for the page's shadow.
const PAGE_MARGIN: f32 = 36.;
/// The box of the "Out of Order" lettering, before it is scaled.
const WORDMARK: (f32, f32) = (210., 52.);
/// How large the page's lettering is drawn: 30px high, at `scale-75`.
const INK_SCALE: f32 = 30. / WORDMARK.1 * 0.75;

/// A picture and the box it covers, from the top left of the folder (of the page, for the page's): `x`, `y`, `w`, `h`.
#[derive(Clone)]
pub(super) struct Picture {
    pub image: Arc<RenderImage>,
    pub area: (f32, f32, f32, f32),
}

impl Picture {
    /// Its width and height in its own pixels.
    pub fn pixels(&self) -> (u32, u32) {
        let size = self.image.size(0);
        (u32::from(size.width), u32::from(size.height))
    }
}

/// The folder's box and the pixels its pictures are made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sheet {
    pub w: f32,
    pub h: f32,
    /// Pixels to the px.
    pub scale: f32,
    /// The width of the box the lettering is fitted into at the bottom of the cover.
    pub wordmark: f32,
    /// How far the page's lettering is pushed past its place at the right, by the caption beside it on a narrow page.
    pub pushed: f32,
}

impl Sheet {
    /// `x` at the nearest pixel, where a browser draws the edge of a box.
    pub fn snap(&self, x: f32) -> f32 {
        (x * self.scale).round() / self.scale
    }

    /// The page's box in the folder's: left, top, width and height.
    pub fn page(&self) -> (f32, f32, f32, f32) {
        let left = 1. + 0.165 * (self.w - 2.);
        (left, 11., self.w - 11. - left, self.h - 22.)
    }

    /// The back folder and its shadow.
    pub fn base(&self, renderer: &SvgRenderer) -> Option<Picture> {
        let shadow = outer_shadow((self.w, self.h), [8.; 4], 22., 48., -14., 0.5);
        self.document(&format!("{shadow}{}", self.base_body()), renderer)
    }

    fn base_body(&self) -> String {
        let pad = (1., 1., self.w - 2., self.h - 2.);
        let mut out = String::new();
        let stops = [
            rgba_stop(0., 64, 134, 144, 0.92),
            rgba_stop(0.38, 0x09, 0x25, 0x2b, 1.),
            rgba_stop(0.72, 0x06, 0x1c, 0x22, 1.),
            rgba_stop(1., 0x2b, 0x72, 0x7c, 1.),
        ];
        out += &linear("base", 150., pad, &stops);
        out += &clip("base-box", &rounded((0., 0., self.w, self.h), [8.; 4]));
        out += &clip("base-pad", &rounded(pad, [7.; 4]));
        out += &wrapped("base", "base-box", pad);
        out += &border((self.w, self.h), [8.; 4], 0.2);
        out += "<g clip-path=\"url(#base-pad)\">";
        out += &self.spine(
            "base-spine",
            &[
                rgba_stop(0., 220, 245, 248, 0.68),
                rgba_stop(0.18, 114, 174, 182, 0.48),
                rgba_stop(0.34, 21, 66, 73, 0.45),
                rgba_stop(0.54, 188, 232, 237, 0.6),
                rgba_stop(0.74, 20, 58, 64, 0.5),
                rgba_stop(0.9, 162, 218, 225, 0.45),
                rgba_stop(1., 12, 42, 48, 0.45),
            ],
            0.3,
        );
        out += "</g>";
        out
    }

    /// The ribbed spine at the left: a gradient, two ridges, and a `border-r` of black at `edge`.
    fn spine(&self, id: &str, stops: &[Stop], edge: f32) -> String {
        let width = 0.145 * (self.w - 2.);
        let (right, height) = (self.snap(1. + width), self.h - 2.);
        let pad = (1., 1., right - 2., height);
        let mut out = linear(id, 90., pad, stops);
        let _ = write!(
            out,
            "<rect x=\"1\" y=\"1\" width=\"{}\" height=\"{height}\" fill=\"url(#{id})\"/>",
            right - 2.
        );
        // The gradient starts again under the border, as `background-origin: padding-box` repeats it.
        let mut line = |x: f32, color: &str, alpha: f32| {
            let _ = write!(
                out,
                "<rect x=\"{x}\" y=\"1\" width=\"1\" height=\"{height}\" fill=\"{color}\" fill-opacity=\"{alpha}\"/>"
            );
        };
        line(right - 1., &color(stops[0].1), stops[0].1.a);
        line(right - 1., "#000", edge);
        line(self.snap(1. + 0.38 * (width - 1.)), "#fff", 0.3);
        line(self.snap(1. + 0.72 * (width - 1.)), "#000", 0.25);
        out
    }

    /// What `backdrop-filter: blur(9px)` shows through the closed cover: the papers and the back folder, blurred.
    pub fn backdrop(&self, renderer: &SvgRenderer) -> Option<Picture> {
        let (w, h) = (self.w, self.h);
        let mut body = clip("cover-box", &rounded((0., 0., w, h), COVER_RADII));
        body += &blur("frost", 9., (0., 0., w, h));
        let _ = write!(
            body,
            "<g clip-path=\"url(#cover-box)\"><g filter=\"url(#frost)\"><g id=\"behind\">\
             <rect x=\"{}\" y=\"0\" width=\"{}\" height=\"{h}\" fill=\"#E9F0F6\"/>{}</g>",
            0.06 * w,
            0.94 * w,
            self.base_body()
        );
        // A browser mirrors the backdrop at the element's edges before it blurs it.
        for (x, y) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let axis = |side: i32, length: f32| match side {
                0 => (1., 0.),
                1 => (-1., 2. * length),
                _ => (-1., 0.),
            };
            let ((sx, dx), (sy, dy)) = (axis(x, w), axis(y, h));
            let _ = write!(
                body,
                "<use href=\"#behind\" transform=\"matrix({sx} 0 0 {sy} {dx} {dy})\"/>"
            );
        }
        body += "</g></g>";
        // Half the pixels are enough for so blurred a picture.
        let pixels = |length: f32| (length * self.scale / 2.).round();
        draw(&body, (0., 0., w, h), (pixels(w), pixels(h)), renderer)
    }

    /// The cover with its shadow, lettering and clips, without its text and what is seen through it.
    pub fn cover(&self, renderer: &SvgRenderer) -> Option<Picture> {
        let (w, h) = (self.w, self.h);
        let pad = (1., 1., w - 2., h - 2.);
        let inner = COVER_RADII.map(|radius| radius - 1.);
        let mut out = outer_shadow((w, h), COVER_RADII, 22., 44., -14., 0.6);
        out += &clip("cover-box", &rounded((0., 0., w, h), COVER_RADII));
        out += &clip("cover-pad", &rounded(pad, inner));
        out += &linear(
            "glass",
            148.,
            pad,
            &[
                rgba_stop(0., 130, 198, 206, 0.72),
                rgba_stop(0.24, 44, 108, 118, 0.56),
                rgba_stop(0.55, 8, 36, 42, 0.82),
                rgba_stop(0.78, 5, 29, 34, 0.88),
                rgba_stop(1., 124, 202, 210, 0.78),
            ],
        );
        out += &wrapped("glass", "cover-box", pad);
        // `box-shadow`'s three `inset`s, the last one lowest.
        out += &blur("glow", 5., (0., 0., w, h));
        out += "<g clip-path=\"url(#cover-pad)\">";
        for ((dx, dy), color, alpha, filter) in [
            ((0., -2.), "#9AE6EE", 0.28, " filter=\"url(#glow)\""),
            ((-1., 0.), "#fff", 0.28, ""),
            ((0., 1.), "#fff", 0.45, ""),
        ] {
            let hole = rounded((pad.0 + dx, pad.1 + dy, pad.2, pad.3), inner);
            let _ = write!(
                out,
                "<path d=\"{}{hole}\" fill-rule=\"evenodd\" fill=\"{color}\" fill-opacity=\"{alpha}\"{filter}/>",
                around((w, h), 40.)
            );
        }
        out += "</g>";
        out += &border((w, h), COVER_RADII, 0.25);
        out += "<g clip-path=\"url(#cover-pad)\">";

        // The dark sheet under the cover.
        let sheet = (
            1. + 0.19 * pad.2,
            1. + 0.09 * pad.3,
            (1. - 0.19 - 0.07) * pad.2,
            (1. - 0.09 - 0.13) * pad.3,
        );
        out += &radial(
            "dark",
            (sheet.0 + 0.52 * sheet.2, sheet.1 + 0.48 * sheet.3),
            (0.52 * sheet.2, 0.52 * sheet.3),
            &[
                rgba_stop(0., 2, 12, 15, 0.78),
                rgba_stop(0.75, 4, 22, 27, 0.55),
                rgba_stop(1., 0, 0, 0, 0.),
            ],
        );
        out += &blur("soft", 8., sheet);
        let _ = write!(
            out,
            "<path d=\"{}\" fill=\"url(#dark)\" filter=\"url(#soft)\"/>",
            rounded(sheet, [4.; 4])
        );

        // The glare across the cover.
        out += &linear(
            "glare",
            132.,
            pad,
            &[
                rgba_stop(0., 255, 255, 255, 0.22),
                rgba_stop(0.28, 255, 255, 255, 0.06),
                rgba_stop(0.46, 0, 0, 0, 0.),
                rgba_stop(0.76, 165, 232, 240, 0.08),
                rgba_stop(1., 190, 244, 250, 0.24),
            ],
        );
        let _ = write!(
            out,
            "<rect x=\"1\" y=\"1\" width=\"{}\" height=\"{}\" fill=\"url(#glare)\"/>",
            pad.2, pad.3
        );
        out += &self.spine(
            "cover-spine",
            &[
                rgba_stop(0., 220, 245, 248, 0.72),
                rgba_stop(0.18, 114, 174, 182, 0.52),
                rgba_stop(0.34, 21, 66, 73, 0.42),
                rgba_stop(0.54, 188, 232, 237, 0.65),
                rgba_stop(0.74, 20, 58, 64, 0.48),
                rgba_stop(0.9, 162, 218, 225, 0.5),
                rgba_stop(1., 12, 42, 48, 0.45),
            ],
            0.25,
        );

        // The lettering, fitted into its box as `preserveAspectRatio` fits it.
        let fit = (self.wordmark / WORDMARK.0).min(30. / WORDMARK.1);
        let right = 1. + (1. - 0.085) * pad.2;
        let bottom = h - 1. - 0.105 * pad.2 - 2.;
        out += &wordmark(
            (
                right - self.wordmark / 2. - WORDMARK.0 * fit / 2.,
                bottom - 15. - WORDMARK.1 * fit / 2.,
            ),
            fit,
            &CHROME,
        );
        out += "</g>";
        let _ = write!(
            out,
            "<g filter=\"url(#clip-shadow)\"><g transform=\"translate({} -10) scale({})\">{PAPERCLIP}</g></g>",
            0.195 * w + (33. - 36. * 80. / 88.) / 2.,
            80. / 88.
        );
        let _ = write!(
            out,
            "<g filter=\"url(#binder-shadow)\"><g transform=\"translate({} {}) scale({})\">{BINDER}</g></g>",
            w + 14. - 90. + (90. - 92. * 50. / 52.) / 2.,
            0.43 * h,
            50. / 52.
        );
        self.document(&out, renderer)
    }

    /// The ruled page inside the folder, with its shadow and lettering.
    pub fn paper(&self, renderer: &SvgRenderer) -> Option<Picture> {
        let (_, _, w, h) = self.page();
        let (w, h) = (self.snap(w), self.snap(h));
        let pad = (1., 1., w - 2., h - 2.);
        let mut out = outer_shadow((w, h), [4.; 4], 6., 18., 0., 0.3);
        out += &clip("page-pad", &rounded(pad, [3.; 4]));
        let _ = write!(
            out,
            "<path d=\"{}\" fill=\"#EBF4F6\"/><g clip-path=\"url(#page-pad)\">",
            rounded((0., 0., w, h), [4.; 4])
        );
        // A line at the bottom of every 28px of a picture as tall as the page, which starts 26px down and repeats.
        let rows = (pad.3 / 28.).ceil() as i32;
        for line in (0..rows).map(|row| 27. + 28. * row as f32) {
            for y in [26. + line, 26. + line - pad.3] {
                if line < pad.3 && (0.0..pad.3).contains(&y) {
                    let _ = write!(
                        out,
                        "<rect x=\"1\" y=\"{}\" width=\"{}\" height=\"1\" fill=\"#104A54\" fill-opacity=\"0.13\"/>",
                        self.snap(1. + y),
                        pad.2
                    );
                }
            }
        }
        out += &radial(
            "aged",
            (1. + 0.5 * pad.2, 1. + 0.42 * pad.3),
            (0.5 * pad.2, 0.58 * pad.3),
            &[rgba_stop(0.48, 0, 0, 0, 0.), rgba_stop(1., 56, 114, 124, 0.14)],
        );
        let _ = write!(
            out,
            "<rect x=\"1\" y=\"1\" width=\"{0}\" height=\"{1}\" fill=\"url(#aged)\"/>\
             <rect x=\"1\" y=\"1\" width=\"{0}\" height=\"1\" fill=\"#fff\" fill-opacity=\"0.9\"/>\
             <rect x=\"23\" y=\"1\" width=\"1\" height=\"{1}\" fill=\"#0B4F4A\" fill-opacity=\"0.2\"/>",
            pad.2, pad.3
        );
        out += "<g opacity=\"0.8\">";
        out += &wordmark(
            (
                w - 17. - WORDMARK.0 * INK_SCALE + self.pushed,
                h - 13. - WORDMARK.1 * INK_SCALE,
            ),
            INK_SCALE,
            &INK,
        );
        out += "</g></g>";
        out += &border((w, h), [4.; 4], 0.75);
        rasterize(&out, (w, h), PAGE_MARGIN, self.scale, renderer)
    }

    fn document(&self, body: &str, renderer: &SvgRenderer) -> Option<Picture> {
        rasterize(body, (self.w, self.h), MARGIN, self.scale, renderer)
    }
}

/// `rounded-l-[4px] rounded-r-[9px]`
pub(super) const COVER_RADII: [f32; 4] = [4., 9., 9., 4.];

/// The SVG `body`, drawn around a box of `w` × `h` at (0, 0) with `margin` on each side, `scale` pixels to the px.
fn rasterize(body: &str, (w, h): (f32, f32), margin: f32, scale: f32, renderer: &SvgRenderer) -> Option<Picture> {
    let pixels = |length: f32| ((length + 2. * margin) * scale - 0.01).ceil();
    let (width, height) = (pixels(w), pixels(h));
    let area = (-margin, -margin, width / scale, height / scale);
    draw(body, area, (width, height), renderer)
}

/// The box `area` of the SVG `body`, in `width` × `height` pixels.
fn draw(
    body: &str,
    area: (f32, f32, f32, f32),
    (width, height): (f32, f32),
    renderer: &SvgRenderer,
) -> Option<Picture> {
    let (x, y, w, h) = area;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"{x} {y} {w} {h}\" preserveAspectRatio=\"none\"><defs>{SHADOWS}</defs>{body}</svg>"
    );
    let parsed = renderer.parse_svg(svg.as_bytes()).ok()?;
    // As `canvas_2d::svg_image`, which needs the `App`: GPUI rasterizes at this factor times the scale asked for.
    let image = renderer
        .render_parsed(&parsed, SvgSize::ScaleFactor(1. / SMOOTH_SVG_SCALE_FACTOR))
        .ok()?;
    Some(Picture { image, area })
}

/// A [`Picture`]'s pixels, read between them.
struct Samples<'a> {
    pixels: &'a [[u8; 4]],
    size: (usize, usize),
    area: (f32, f32, f32, f32),
}

impl<'a> Samples<'a> {
    fn of(picture: &'a Picture) -> Option<Self> {
        let (width, height) = picture.pixels();
        Some(Self {
            pixels: picture.image.as_bytes(0)?.as_chunks::<4>().0,
            size: (width as usize, height as usize),
            area: picture.area,
        })
    }

    /// The blue, green, red and alpha at a point of the folder, the colors multiplied by the alpha: a mix of the four
    /// pixels around it, and nothing outside the picture.
    fn at(&self, (x, y): (f32, f32)) -> [f32; 4] {
        let (width, height) = self.size;
        let u = (x - self.area.0) * width as f32 / self.area.2 - 0.5;
        let v = (y - self.area.1) * height as f32 / self.area.3 - 0.5;
        let (column, row) = (u.floor(), v.floor());
        let (right, below) = (u - column, v - row);
        let mut out = [0.; 4];
        for (dx, dy, share) in [
            (0, 0, (1. - right) * (1. - below)),
            (1, 0, right * (1. - below)),
            (0, 1, (1. - right) * below),
            (1, 1, right * below),
        ] {
            let (column, row) = (column as isize + dx, row as isize + dy);
            if share <= 0. || column < 0 || row < 0 || column >= width as isize || row >= height as isize {
                continue;
            }
            let [b, g, r, a] = self.pixels[row as usize * width + column as usize].map(f32::from);
            let alpha = share * a / 255.;
            for (sum, channel) in out.iter_mut().zip([b, g, r, 255.]) {
                *sum += channel / 255. * alpha;
            }
        }
        out
    }
}

/// `cover` over `backdrop` as `from` shows them turned: for each pixel of a picture as large as the cover's, `from`
/// gives the `x` of the cover it shows and the scale there, given its own `x`. `middle` is the height that stays.
pub(super) fn tilted(
    cover: &Picture,
    backdrop: &Picture,
    middle: f32,
    from: impl Fn(f32) -> (f32, f32),
) -> Option<Picture> {
    let ((width, height), (left, top, w, h)) = (cover.pixels(), cover.area);
    let (across, down) = (w / width as f32, h / height as f32);
    let columns: Vec<(f32, f32)> = (0..width)
        .map(|column| from(left + (column as f32 + 0.5) * across))
        .collect();
    let (cover, backdrop) = (Samples::of(cover)?, Samples::of(backdrop)?);
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for row in 0..height {
        let y = top + (row as f32 + 0.5) * down - middle;
        for &(x, scale) in &columns {
            let at = (x, middle + y / scale);
            let (over, under) = (cover.at(at), backdrop.at(at));
            let color = [0, 1, 2, 3].map(|channel| over[channel] + under[channel] * (1. - over[3]));
            let alpha = color[3];
            let straight = |channel: f32| if alpha > 0. { channel / alpha } else { 0. };
            pixels.extend([color[0], color[1], color[2]].map(|channel| (straight(channel) * 255.).round() as u8));
            pixels.push((alpha * 255.).round() as u8);
        }
    }
    Some(Picture {
        image: photo::picture(width, height, pixels)?,
        area: (left, top, w, h),
    })
}

/* ------------------------------------ CSS as SVG ------------------------------------ */

fn color(color: Rgba) -> String {
    let byte = |channel: f32| (channel * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(color.r), byte(color.g), byte(color.b))
}

/// The `<stop>`s of a CSS gradient. SVG mixes each channel as it is and CSS multiplied by the alpha, so where the
/// alpha changes, the colors between are given too.
fn svg_stops(stops: &[Stop]) -> String {
    const BETWEEN: usize = 8;
    let mut out = String::new();
    let mut put = |t: f32| {
        let at = gradient_at(stops, t, Mix::Premultiplied);
        let _ = write!(
            out,
            "<stop offset=\"{t}\" stop-color=\"{}\" stop-opacity=\"{}\"/>",
            color(at),
            at.a
        );
    };
    put(stops[0].0);
    for pair in stops.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        let steps = if a.a == b.a { 1 } else { BETWEEN };
        for step in 1..=steps {
            put(t0 + (t1 - t0) * step as f32 / steps as f32);
        }
    }
    out
}

/// CSS's `linear-gradient(angle, stops)` over the box `(x, y, w, h)`.
fn linear(id: &str, angle: f32, (x, y, w, h): (f32, f32, f32, f32), stops: &[Stop]) -> String {
    let (sin, cos) = angle.to_radians().sin_cos();
    let half = ((w * sin).abs() + (h * cos).abs()) / 2.;
    let (cx, cy) = (x + w / 2., y + h / 2.);
    format!(
        "<linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">{}\
         </linearGradient>",
        cx - sin * half,
        cy + cos * half,
        cx + sin * half,
        cy - cos * half,
        svg_stops(stops)
    )
}

/// CSS's `radial-gradient(ellipse at center, stops)`, `side` being how far the farthest sides are: its ellipse
/// reaches the farthest corner.
fn radial(id: &str, center: (f32, f32), side: (f32, f32), stops: &[Stop]) -> String {
    let reach = std::f32::consts::SQRT_2;
    format!(
        "<radialGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" cx=\"0\" cy=\"0\" r=\"1\" \
         gradientTransform=\"translate({} {}) scale({} {})\">{}</radialGradient>",
        center.0,
        center.1,
        side.0 * reach,
        side.1 * reach,
        svg_stops(stops)
    )
}

/// The outline of a box with corner `radii` (top left, top right, bottom right, bottom left).
fn rounded((x, y, w, h): (f32, f32, f32, f32), radii: [f32; 4]) -> String {
    let [tl, tr, br, bl] = radii.map(|radius| radius.max(0.));
    let (r, b) = (x + w, y + h);
    format!(
        "M{} {y}H{}A{tr} {tr} 0 0 1 {r} {}V{}A{br} {br} 0 0 1 {} {b}H{}A{bl} {bl} 0 0 1 {x} {}V{}A{tl} {tl} 0 0 1 {} {y}Z",
        x + tl,
        r - tr,
        y + tr,
        b - br,
        r - br,
        x + bl,
        b - bl,
        y + tl,
        x + tl
    )
}

/// A box `margin` larger on each side than one of `w` × `h`, to cut a hole in.
fn around((w, h): (f32, f32), margin: f32) -> String {
    format!("M-{margin} -{margin}H{}V{}H-{margin}Z", w + margin, h + margin)
}

fn clip(id: &str, path: &str) -> String {
    format!("<clipPath id=\"{id}\"><path d=\"{path}\"/></clipPath>")
}

fn blur(id: &str, sigma: f32, (x, y, w, h): (f32, f32, f32, f32)) -> String {
    let reach = 3. * sigma;
    format!(
        "<filter id=\"{id}\" filterUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" \
         color-interpolation-filters=\"sRGB\"><feGaussianBlur stdDeviation=\"{sigma}\"/></filter>",
        x - reach,
        y - reach,
        w + 2. * reach,
        h + 2. * reach
    )
}

/// The gradient `fill` over the padding box `pad`, repeated under the border as far as the clip `outline`.
fn wrapped(fill: &str, outline: &str, (x, y, w, h): (f32, f32, f32, f32)) -> String {
    let mut out = format!("<g clip-path=\"url(#{outline})\">");
    for (column, row) in [(0., 0.), (-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
        let _ = write!(
            out,
            "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"url(#{fill})\" \
             transform=\"translate({} {})\"/>",
            column * w,
            row * h
        );
    }
    out + "</g>"
}

/// A white border of 1px at `alpha` inside a box of `w` × `h` at (0, 0).
fn border((w, h): (f32, f32), radii: [f32; 4], alpha: f32) -> String {
    format!(
        "<path d=\"{}{}\" fill-rule=\"evenodd\" fill=\"#fff\" fill-opacity=\"{alpha}\"/>",
        rounded((0., 0., w, h), radii),
        rounded((1., 1., w - 2., h - 2.), radii.map(|radius| radius - 1.))
    )
}

/// A black `box-shadow` of a box of `w` × `h` at (0, 0), only outside it, as CSS paints it.
fn outer_shadow((w, h): (f32, f32), radii: [f32; 4], y: f32, blurred: f32, spread: f32, alpha: f32) -> String {
    let shadow = (-spread, y - spread, w + 2. * spread, h + 2. * spread);
    let shape = rounded(shadow, radii.map(|radius| radius + spread));
    format!(
        "<clipPath id=\"outside\"><path clip-rule=\"evenodd\" d=\"{}{}\"/></clipPath>{}\
         <g clip-path=\"url(#outside)\"><path d=\"{shape}\" fill-opacity=\"{alpha}\" filter=\"url(#shade)\"/></g>",
        around((w, h), MARGIN),
        rounded((0., 0., w, h), radii),
        blur("shade", blurred / 2., shadow)
    )
}

/// The lettering at `at`, drawn `scale` times its size.
fn wordmark((x, y): (f32, f32), scale: f32, tone: &Tone) -> String {
    let stops: String = tone
        .stops
        .iter()
        .map(|(offset, color)| format!("<stop offset=\"{offset}\" stop-color=\"{color}\"/>"))
        .collect();
    format!(
        "<linearGradient id=\"type\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">{stops}</linearGradient>\
         <g transform=\"translate({x} {y}) scale({scale})\" fill=\"none\" stroke=\"url(#type)\" \
         stroke-linecap=\"round\" stroke-linejoin=\"round\">{OUT_OF_ORDER}\
         <circle cx=\"94\" cy=\"42\" r=\"1.8\" fill=\"{}\" stroke=\"none\"/>\
         <circle cx=\"195\" cy=\"39\" r=\"1.6\" fill=\"{}\" stroke=\"none\"/></g>",
        tone.dots.0, tone.dots.1
    )
}

/// The colors of the lettering: its gradient and its two dots.
struct Tone {
    stops: &'static [(f32, &'static str)],
    dots: (&'static str, &'static str),
}

const CHROME: Tone = Tone {
    stops: &[
        (0., "#F8FAFC"),
        (0.3, "#94A3B8"),
        (0.52, "#E2E8F0"),
        (0.76, "#475569"),
        (1., "#CBD5E1"),
    ],
    dots: ("#CBD5E1", "#E2E8F0"),
};
const INK: Tone = Tone {
    stops: &[(0., "#1B464F"), (0.4, "#4F7982"), (0.7, "#0E2E35"), (1., "#356069")],
    dots: ("#2A555E", "#1B464F"),
};

const OUT_OF_ORDER: &str = r##"<path d="M 18 28 C 12 20, 22 10, 34 15 C 44 19, 41 34, 30 37 C 21 39, 14 33, 18 28 Z" stroke-width="4.2"/>
<path d="M 45 24 C 45 36, 56 36, 56 23 M 62 12 V 36 M 57 20 H 67" stroke-width="3.4"/>
<path d="M 78 26 C 74 20, 86 19, 86 27 C 86 35, 74 35, 78 26 Z" stroke-width="3.2"/>
<path d="M 96 15 C 93 11, 90 15, 92 38 M 88 24 H 99" stroke-width="3.2"/>
<path d="M 114 25 C 110 14, 126 11, 134 18 C 141 25, 133 38, 121 37 C 113 36, 110 29, 114 25 Z" stroke-width="4"/>
<path d="M 141 22 C 143 28, 143 35, 142 36 C 143 26, 149 20, 154 23 M 166 12 V 36 M 166 26 C 158 21, 155 34, 165 34" stroke-width="3.3"/>
<path d="M 173 27 C 179 25, 183 22, 178 20 C 171 18, 170 35, 181 33 M 189 22 C 190 27, 190 34, 189 36 C 191 26, 196 20, 202 22" stroke-width="3.2"/>
<path d="M 28 38 C 34 44, 52 40, 62 36" stroke-width="1.8" opacity="0.85"/>
<path d="M 122 37 C 134 43, 158 41, 186 35" stroke-width="1.8" opacity="0.85"/>"##;

/// The `drop-shadow()`s of the two clips. The third length of `drop-shadow()` is the standard deviation, unlike
/// `box-shadow`'s.
const SHADOWS: &str = r##"<filter id="clip-shadow" x="-50%" y="-50%" width="200%" height="200%" color-interpolation-filters="sRGB"><feDropShadow dx="1" dy="3" stdDeviation="3" flood-color="#000" flood-opacity="0.45"/></filter>
<filter id="binder-shadow" x="-50%" y="-50%" width="200%" height="200%" color-interpolation-filters="sRGB"><feDropShadow dx="-2" dy="4" stdDeviation="5" flood-color="#000" flood-opacity="0.5"/></filter>"##;

const PAPERCLIP: &str = r##"<linearGradient id="chrome" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#F8FAFC"/><stop offset="0.28" stop-color="#94A3B8"/><stop offset="0.56" stop-color="#FFFFFF"/><stop offset="0.82" stop-color="#475569"/><stop offset="1" stop-color="#E2E8F0"/></linearGradient>
<path d="M 10 18 V 11 A 7.5 7.5 0 0 1 25 11 V 19" fill="none" stroke="url(#chrome)" stroke-width="2.8" stroke-linecap="round" opacity="0.88"/>
<path d="M 10 17 V 67 A 7.5 7.5 0 0 0 25 67 V 18 A 5.2 5.2 0 0 0 14.6 18 V 58 A 2.6 2.6 0 0 0 19.8 58 V 24" fill="none" stroke="url(#chrome)" stroke-width="2.9" stroke-linecap="round" stroke-linejoin="round"/>"##;

const BINDER: &str = r##"<linearGradient id="wire" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#E2E8F0"/><stop offset="0.32" stop-color="#64748B"/><stop offset="0.68" stop-color="#F8FAFC"/><stop offset="1" stop-color="#334155"/></linearGradient>
<linearGradient id="clamp" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3A3D42"/><stop offset="0.28" stop-color="#141518"/><stop offset="0.6" stop-color="#090A0C"/><stop offset="0.74" stop-color="#52565E"/><stop offset="1" stop-color="#0A0B0D"/></linearGradient>
<path d="M 60 19 L 28 21 C 14 22, 10 11, 16 10 C 21 9, 24 18, 25 26 C 24 34, 21 43, 16 42 C 10 41, 14 30, 28 31 L 60 33" fill="none" stroke="url(#wire)" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>
<path d="M 55 10 L 82 7 C 84.5 7, 86 9, 86 12 V 40 C 86 43, 84.5 45, 82 45 L 55 42 C 53 41.5, 52 39, 52 36 V 16 C 52 13, 53 10.5, 55 10 Z" fill="url(#clamp)"/>
<rect x="75" y="7" width="11" height="38" rx="3" fill="#0B0C0E"/>
<line x1="75" y1="8.5" x2="75" y2="43.5" stroke="#94A3B8" stroke-opacity="0.45" stroke-width="1"/>
<circle cx="58" cy="18" r="2.2" fill="#475569" opacity="0.7"/>
<circle cx="58" cy="34" r="2.2" fill="#475569" opacity="0.7"/>"##;
