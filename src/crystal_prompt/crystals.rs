// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The pixel crystals along the bottom of a [`CrystalPrompt`](super::CrystalPrompt), which EasyUI draws in a
//! `<canvas>` every frame (`drawCrystalField`): squares 5px apart, lit up to a wave along the bottom, that rise in a
//! spire under the pointer and spray above it.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    Background, Bounds, ContentMask, Pixels, Point, Rgba, Window, fill, linear_color_stop, linear_gradient, point, px,
    size,
};

use crate::canvas_2d::{P, clip_convex, ellipse, fill_even_odd, rounded_rect};

/// The distance between two crystals.
const CELL: f32 = 5.;
/// The corners of the composer (`rounded-[28px]`), which cut the crystals.
const RADIUS: f32 = 28.;
/// How many rings the glow under the spire is drawn as.
const GLOW_RINGS: usize = 28;

/// A color as the canvas mixes them: red, green and blue from 0 to 255.
pub(super) type Rgb = [f32; 3];

/// What the crystals are drawn from.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Look {
    pub listening: bool,
    pub dark: bool,
    pub stops: Rc<[Rgb]>,
    pub intensity: f32,
    pub height: f32,
    pub follow_hover: bool,
}

/// The pointer as the crystals see it: they follow it in a short delay, and rise and sink as it comes and goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Sight {
    pub x: f32,
    pub y: f32,
    pub strength: f32,
    pub velocity: f32,
}

/// What moves the crystals between two frames.
pub(super) struct Crystals {
    /// The palette and whether they move: the wave starts over when one changes, as EasyUI's effect runs again.
    drawn_for: Option<(bool, Rc<[Rgb]>, bool)>,
    start: Instant,
    last: Instant,
    target: P,
    active: bool,
    seen: bool,
    sight: Sight,
    /// Where they were last drawn.
    bounds: Bounds<Pixels>,
}

impl Crystals {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        Self {
            drawn_for: None,
            start: now,
            last: now,
            target: (0., 0.),
            active: false,
            seen: false,
            sight: Sight::default(),
            bounds: Bounds::default(),
        }
    }

    /// `updatePointer`: the pointer is at `position` in the window, over the composer or its model list.
    pub(super) fn point_at_window(&mut self, position: Point<Pixels>) {
        let (width, height) = (f32::from(self.bounds.size.width), f32::from(self.bounds.size.height));
        if width <= 0. || height <= 0. {
            return;
        }
        // From the outside of the 1px border, as `getBoundingClientRect` counts, over the size inside it.
        let x = (f32::from(position.x - self.bounds.left()) + 1.) * width / (width + 2.);
        let y = (f32::from(position.y - self.bounds.top()) + 1.) * height / (height + 2.);
        self.point_at(x.clamp(0., width), y.clamp(0., height));
    }

    fn point_at(&mut self, x: f32, y: f32) {
        let away = !self.active && self.sight.strength < 0.05;
        self.target = (x, y);
        self.active = true;
        if !self.seen || away {
            self.sight.x = x;
            self.sight.y = y;
            self.sight.velocity = 0.;
            self.seen = true;
        }
    }

    /// `releasePointer`: the pointer has left the composer.
    pub(super) fn release(&mut self) {
        self.active = false;
    }

    /// Moves on to `now` (`tick`), and returns where the crystals see the pointer and the time of the wave.
    fn tick(&mut self, look: &Look, moving: bool, now: Instant) -> (Sight, f32) {
        let same = self.drawn_for.as_ref().is_some_and(|(dark, stops, was_moving)| {
            *dark == look.dark && *stops == look.stops && *was_moving == moving
        });
        if !same {
            self.drawn_for = Some((look.dark, look.stops.clone(), moving));
            self.start = now;
            self.last = now;
        }
        if !moving {
            return (self.sight, 0.);
        }
        let dt = now.duration_since(self.last).as_secs_f32().clamp(0.001, 0.05);
        self.last = now;
        self.follow(dt, look.follow_hover);
        (self.sight, now.duration_since(self.start).as_secs_f32())
    }

    fn follow(&mut self, dt: f32, follow_hover: bool) {
        let on = self.active && follow_hover;
        let sight = &mut self.sight;
        if on {
            let step = 1. - (-15. * dt).exp();
            let before = sight.x;
            sight.x += (self.target.0 - sight.x) * step;
            sight.y += (self.target.1 - sight.y) * step;
            let velocity = (sight.x - before) / dt;
            sight.velocity += (velocity - sight.velocity) * (1. - (-10. * dt).exp());
        } else {
            sight.velocity *= (-8. * dt).exp();
        }
        let goal = if on { 1. } else { 0. };
        sight.strength += (goal - sight.strength) * (1. - ((if on { -11. } else { -5.5 }) * dt).exp());
        if sight.strength < 0.002 && !self.active {
            sight.strength = 0.;
        }
    }

    /// Draws a frame over `bounds` (the composer inside its border), and asks for the next one while the crystals
    /// move and are in sight. `frosted` are the panes over them.
    pub(super) fn paint(
        &mut self,
        bounds: Bounds<Pixels>,
        look: &Look,
        paused: bool,
        frosted: &[Pane],
        window: &mut Window,
    ) {
        self.bounds = bounds;
        // EasyUI's `IntersectionObserver` stops the frames 80px out of the window; scrolling back draws this again.
        let sight_of = window.content_mask().bounds.dilate(px(80.));
        if !sight_of.intersects(&bounds) {
            self.tick(look, false, Instant::now());
            return;
        }
        let (sight, t) = self.tick(look, !paused, Instant::now());
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            glow(bounds, look, sight, window);
            let mut pen = Pen::new(bounds, frosted, window);
            facets(
                look,
                sight,
                (f32::from(bounds.size.width), f32::from(bounds.size.height)),
                t,
                |facet| {
                    pen.facet(&facet, window);
                },
            );
            pen.finish(window);
        });
        if !paused {
            window.request_animation_frame();
        }
    }
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// `Math.exp(-(dx * dx) / (2 * spread * spread))`.
fn bell(dx: f32, spread: f32) -> f32 {
    (-(dx * dx) / (2. * spread * spread)).exp()
}

/// `sampleSpectrum`: the color `t` (0 to 1) of the way along `stops`.
fn spectrum(stops: &[Rgb], t: f32) -> Rgb {
    let Some(last) = stops.len().checked_sub(1) else {
        return [96., 165., 250.];
    };
    let along = t.clamp(0., 1.) * last as f32;
    let index = along as usize;
    let (a, b) = (stops[index], stops[(index + 1).min(last)]);
    let part = along - index as f32;
    std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * part).round())
}

/// `hashCell`: a number from 0 to 1 that belongs to a cell.
fn hash(col: u32, row: u32) -> f32 {
    let n = col.wrapping_add(374_761_393).wrapping_mul(668_265_263)
        ^ row.wrapping_add(1_274_126_177).wrapping_mul(2_246_822_519);
    let n = (n ^ (n >> 13)).wrapping_mul(3_266_489_917);
    ((n ^ (n >> 16)) as f64 / 4_294_967_296.) as f32
}

fn rgba([r, g, b]: Rgb, a: f32) -> Rgba {
    Rgba {
        r: r / 255.,
        g: g / 255.,
        b: b / 255.,
        a,
    }
}

/// A crystal: a square `side` wide about (`x`, `y`), with a white glint in the middle of some.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Facet {
    x: f32,
    y: f32,
    side: f32,
    color: Rgb,
    alpha: f32,
    glint: f32,
}

/// The crystals of a `width` × `height` composer at `t` seconds, given to `draw` one by one: `drawCrystalField` after
/// its glow.
fn facets(look: &Look, sight: Sight, (width, height): (f32, f32), t: f32, mut draw: impl FnMut(Facet)) {
    if width <= 0. || height <= 0. {
        return;
    }
    let intensity = look.intensity;
    let cols = (width / CELL).ceil() as u32 + 1;
    let rows = (height / CELL).ceil() as u32 + 1;
    let strength = if look.follow_hover { sight.strength } else { 0. };
    let listening = if look.listening { 1. } else { 0.52 };
    // `clamp(…)` as EasyUI writes it: its upper bound wins where a low composer puts it under the lower one.
    let reach = (height - sight.y + 14.).max(look.height * 1.35).min(height * 0.84);
    let rest = look.height * 2.1;
    let scan = height.min(if strength > 0.02 { rest.max(reach + 44.) } else { rest } + 28.);
    let scan_rows = rows.min((scan / CELL).ceil() as u32 + 1);
    let lean = (sight.velocity * 0.022).clamp(-16., 16.);

    for col in 0..cols {
        let x = col as f32 * CELL + CELL * 0.5;
        let nx = x / width.max(1.);
        let edge = smoothstep(0., 4., x) * smoothstep(0., 4., width - x);
        if edge <= 0.01 {
            continue;
        }
        let wave = 0.46
            + 0.26 * (nx * 5.6 - t * 1.45).sin()
            + 0.18 * (nx * 11.8 + t * 2.15).sin()
            + 0.10 * (nx * 20.4 - t * 1.05).cos();
        let ambient = (look.height * listening * wave * intensity).max(6.);

        // The spire under the pointer.
        let (mut core_pull, mut pull, mut shimmer) = (0., 0., 0.);
        if strength > 0.01 {
            let dx = x - sight.x;
            let core = bell(dx, 28.);
            core_pull = core * strength;
            pull = (0.58 * core + 0.28 * bell(dx, 64.) + 0.14 * bell(dx, 135.)) * strength;
            shimmer = (t * 7.4 + col as f32 * 0.65).sin() * 3.5 * core * strength;
        }
        let crest = ambient.max(ambient * (1. - 0.3 * pull) + reach * pull + shimmer);

        for up in 0..scan_rows {
            let row = rows - 1 - up;
            let y = row as f32 * CELL + CELL * 0.5;
            let from_bottom = height - y;
            if from_bottom < 0. {
                continue;
            }
            let high = (from_bottom / height.max(1.)).clamp(0., 1.);
            // The tip leans the way the pointer moves.
            let tip_pull = if strength > 0.01 {
                bell(x - (sight.x + lean * high), 30.) * strength
            } else {
                0.
            };
            let crest = crest + tip_pull * 6.;
            let depth = crest - from_bottom;
            let even = (col + row).is_multiple_of(2);
            let h = hash(col, row);
            let mut energy = 0.;

            if depth >= 0. {
                let deep = (depth / crest.max(1.)).clamp(0., 1.);
                let gate = if even {
                    1.
                } else {
                    0.68 + 0.32 * smoothstep(4., 22., depth)
                };
                if depth > 4. || h < 0.78 || even {
                    energy = (0.36 + 0.64 * deep.powf(0.55)) * gate * (0.45 + 0.55 * smoothstep(0., 12., depth));
                }
            } else {
                // The spray over the crest.
                let above = -depth;
                let range = 12. + 34. * (core_pull + tip_pull * 0.5);
                if above <= range {
                    let far = above / range.max(1.);
                    let twinkle = 0.5 + 0.5 * (t * 3.8 + h * 26. + col as f32 * 0.4).sin();
                    if h > 0.34 + 0.58 * far - 0.16 * core_pull && twinkle > 0.28 {
                        energy = (1. - far) * (0.55 + 0.45 * twinkle);
                    }
                }
            }

            // More of them light up right around the pointer.
            let mut boost = 0.;
            if strength > 0.03 {
                let distance = (x - sight.x).hypot(y - sight.y);
                if distance < 46. {
                    boost = (1. - smoothstep(0., 46., distance)) * strength;
                    if energy == 0. && h > 0.62 - boost * 0.28 && even {
                        energy = boost * 0.72;
                    }
                }
            }
            if energy <= 0.03 {
                continue;
            }

            let color = spectrum(
                &look.stops,
                (nx + 0.04 * (t * 0.8 + high * 2.5).sin() - boost * 0.08).clamp(0., 1.),
            );
            let alpha = (energy * edge * intensity * if look.dark { 0.94 } else { 0.88 } + boost * 0.18).clamp(0., 1.);
            if alpha <= 0.03 {
                continue;
            }
            let glint = if energy + boost > 0.82 && even && h > 0.55 {
                let glint = ((energy + boost - 0.75) * if look.dark { 0.72 } else { 0.45 }).clamp(0., 0.75);
                if look.dark { glint } else { glint * 0.7 }
            } else {
                0.
            };
            draw(Facet {
                x,
                y,
                side: (2.1 + energy * 1.45 + boost * 0.7).clamp(1.8, 4.1),
                color,
                alpha,
                glint,
            });
        }
    }
}

/// The glow behind the spire: canvas's `createRadialGradient` from a small circle at the bottom under the pointer to
/// a large one about it, drawn as rings each of which paints a pixel once.
fn glow(bounds: Bounds<Pixels>, look: &Look, sight: Sight, window: &mut Window) {
    let strength = if look.follow_hover { sight.strength } else { 0. };
    if strength <= 0.03 {
        return;
    }
    let (left, top) = (f32::from(bounds.left()), f32::from(bounds.top()));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let color = spectrum(&look.stops, sight.x / width.max(1.));
    let most = if look.dark { 0.14 } else { 0.06 } * strength * look.intensity;
    let outer = (height * 0.85).max(96.);
    let (from, to) = (height - 4., sight.y.clamp(height * 0.25, height));
    let circle = |t: f32| {
        let center = (left + sight.x, top + from + (to - from) * t);
        let radius = 4. + (outer - 4.) * t;
        ellipse(center, radius, radius, 0., 72)
    };
    let shape = rounded_rect(left, top, width, height, [RADIUS; 4]);
    // A hair inside, so that where two circles meet the edge their cut sides do not lie on each other.
    let inset = rounded_rect(left + 0.02, top + 0.02, width - 0.04, height - 0.04, [RADIUS; 4]);
    for ring in 0..GLOW_RINGS {
        let (inner, outer) = (ring as f32 / GLOW_RINGS as f32, (ring + 1) as f32 / GLOW_RINGS as f32);
        let mut outlines = vec![clip_convex(&circle(outer), &shape)];
        if ring > 0 {
            outlines.push(clip_convex(&circle(inner), &inset));
        }
        fill_even_odd(window, &outlines, rgba(color, most * (1. - (inner + outer) / 2.)));
    }
}

/// A pane of frosted glass over the crystals (`backdrop-blur-md` on a round button or a chip): its place in the window
/// and its corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pane {
    pub bounds: Bounds<Pixels>,
    pub radius: f32,
}

/// The light that the crystals under half of a pane give it: the color times the light, and the light.
#[derive(Clone, Copy, Default)]
struct Light {
    color: Rgb,
    amount: f32,
}

/// A box with round corners, in pixels of the screen from the top left of the crystals.
#[derive(Clone, Copy)]
struct Rounded {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radius: f32,
}

impl Rounded {
    /// How far the corners reach in at the height `y`.
    fn inset(&self, y: f32) -> f32 {
        let into = (self.top + self.radius - y)
            .max(y - (self.bottom - self.radius))
            .max(0.);
        self.radius - (self.radius * self.radius - into * into).max(0.).sqrt()
    }

    /// From where to where it reaches at the height `y`.
    fn span(&self, y: f32) -> Option<(f32, f32)> {
        (y >= self.top && y <= self.bottom).then(|| {
            let inset = self.inset(y);
            (self.left + inset, self.right - inset)
        })
    }

    fn holds(&self, [x0, y0, x1, y1]: [f32; 4]) -> bool {
        [y0, y1]
            .iter()
            .all(|&y| self.span(y).is_some_and(|(left, right)| left <= x0 && x1 <= right))
    }

    fn touches(&self, [x0, y0, x1, y1]: [f32; 4]) -> bool {
        x0 < self.right && x1 > self.left && y0 < self.bottom && y1 > self.top
    }
}

/// Paints the crystals. GPUI moves the edges of a quad to whole pixels of the screen, and canvas draws an edge between
/// two pixels as a fainter pixel: here too, a square is a quad of its whole pixels over a fainter one of all the pixels
/// it touches.
struct Pen {
    origin: P,
    scale: f32,
    shape: Rounded,
    panes: Vec<(Pane, Rounded, [Light; 2])>,
}

impl Pen {
    fn new(bounds: Bounds<Pixels>, frosted: &[Pane], window: &Window) -> Self {
        let scale = window.scale_factor();
        let origin = (
            (f32::from(bounds.left()) * scale).round(),
            (f32::from(bounds.top()) * scale).round(),
        );
        let rounded = |bounds: Bounds<Pixels>, radius: f32| {
            let radius = radius
                .min(f32::from(bounds.size.width) / 2.)
                .min(f32::from(bounds.size.height) / 2.);
            Rounded {
                left: f32::from(bounds.left()) * scale - origin.0,
                top: f32::from(bounds.top()) * scale - origin.1,
                right: f32::from(bounds.right()) * scale - origin.0,
                bottom: f32::from(bounds.bottom()) * scale - origin.1,
                radius: radius * scale,
            }
        };
        Self {
            origin,
            scale,
            shape: rounded(bounds, RADIUS),
            panes: frosted
                .iter()
                .map(|pane| (*pane, rounded(pane.bounds, pane.radius), Default::default()))
                .collect(),
        }
    }

    /// Fills whole pixels of the screen.
    fn pixels(&self, [x0, y0, x1, y1]: [f32; 4], color: Rgba, window: &mut Window) {
        if x1 <= x0 || y1 <= y0 || color.a <= 0. {
            return;
        }
        let at = |x: f32, y: f32| {
            point(
                px((self.origin.0 + x) / self.scale),
                px((self.origin.1 + y) / self.scale),
            )
        };
        window.paint_quad(fill(Bounds::from_corners(at(x0, y0), at(x1, y1)), color));
    }

    /// Fills the square of `half` its side about (`x`, `y`), nothing of it cut.
    fn square(&self, (x, y): P, half: f32, color: Rgba, window: &mut Window) {
        let (x0, y0, x1, y1) = (x - half, y - half, x + half, y + half);
        let whole = [x0.ceil(), y0.ceil(), x1.floor(), y1.floor()];
        let touched = [x0.floor(), y0.floor(), x1.ceil(), y1.ceil()];
        let rims = (touched[2] - touched[0]) - (whole[2] - whole[0]);
        // How much of its rim's pixels it covers, on the average of the two sides.
        let part = if rims > 0. {
            ((x1 - x0) - (whole[2] - whole[0])) / rims
        } else {
            0.
        };
        let rim = color.a * part;
        self.pixels(touched, Rgba { a: rim, ..color }, window);
        let rest = if rim < 1. { (color.a - rim) / (1. - rim) } else { 0. };
        self.pixels(whole, Rgba { a: rest, ..color }, window);
    }

    /// Fills the square of `half` its side about (`x`, `y`) row by row, cut by the composer's corners and the panes.
    fn cut_square(&self, (x, y): P, half: f32, color: Rgba, panes: &[Rounded], window: &mut Window) {
        let (y0, y1) = (y - half, y + half);
        let mut row = y0.floor();
        while row < y1 {
            let covered = (row + 1.).min(y1) - row.max(y0);
            let middle = row + 0.5;
            if let Some((left, right)) = self.shape.span(middle) {
                let mut spans = vec![((x - half).max(left), (x + half).min(right))];
                for (from, to) in panes.iter().filter_map(|pane| pane.span(middle)) {
                    spans = spans
                        .iter()
                        .flat_map(|&(a, b)| [(a, b.min(from)), (a.max(to), b)])
                        .filter(|(a, b)| b > a)
                        .collect();
                }
                for (a, b) in spans {
                    let color = Rgba {
                        a: color.a * covered,
                        ..color
                    };
                    self.pixels([a.round(), row, b.round(), row + 1.], color, window);
                }
            }
            row += 1.;
        }
    }

    fn facet(&mut self, facet: &Facet, window: &mut Window) {
        let center = (facet.x * self.scale, facet.y * self.scale);
        let half = facet.side * 0.5 * self.scale;
        let around = [center.0 - half, center.1 - half, center.0 + half, center.1 + half];
        let mut over = Vec::new();
        for (_, pane, light) in self.panes.iter_mut().filter(|(_, pane, _)| pane.touches(around)) {
            let lit = &mut light[usize::from(center.1 > (pane.top + pane.bottom) / 2.)];
            let amount = facet.alpha * half * half * 4.;
            lit.amount += amount;
            for (sum, channel) in lit.color.iter_mut().zip(facet.color) {
                *sum += channel * amount;
            }
            if pane.holds(around) {
                return;
            }
            over.push(*pane);
        }
        let color = rgba(facet.color, facet.alpha);
        if over.is_empty() && self.shape.holds(around) {
            self.square(center, half, color, window);
        } else {
            self.cut_square(center, half, color, &over, window);
        }
        if facet.glint > 0. {
            let glint = rgba([255.; 3], facet.glint);
            if over.is_empty() && self.shape.holds(around) {
                self.square(center, 0.6 * self.scale, glint, window);
            } else {
                self.cut_square(center, 0.6 * self.scale, glint, &over, window);
            }
        }
    }

    /// The panes, each lit by what lies under it: GPUI does not blur what is behind an element, so a pane takes the
    /// average color of its upper and lower halves, one running into the other.
    fn finish(self, window: &mut Window) {
        for (pane, rounded, lights) in self.panes {
            if lights.iter().all(|light| light.amount <= 0.) {
                continue;
            }
            let area = (rounded.right - rounded.left) * (rounded.bottom - rounded.top) / 2.;
            let [upper, lower] = lights.map(|light| {
                let color = light
                    .color
                    .map(|sum| if light.amount > 0. { sum / light.amount } else { 0. });
                (color, (light.amount / area.max(1.)).min(1.))
            });
            // A half without any light keeps the other's color, so that the gradient does not run through black.
            let upper = if upper.1 > 0. { upper } else { (lower.0, 0.) };
            let lower = if lower.1 > 0. { lower } else { (upper.0, 0.) };
            let background: Background = linear_gradient(
                180.,
                linear_color_stop(rgba(upper.0, upper.1), 0.),
                linear_color_stop(rgba(lower.0, lower.1), 1.),
            );
            let radius = px(rounded.radius / self.scale);
            window.paint_quad(
                fill(
                    Bounds::new(
                        pane.bounds.origin,
                        size(pane.bounds.size.width, pane.bounds.size.height),
                    ),
                    background,
                )
                .corner_radii(radius),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRISM: [Rgb; 7] = [
        [255., 70., 58.],
        [255., 159., 46.],
        [250., 204., 21.],
        [52., 211., 153.],
        [56., 189., 248.],
        [129., 140., 248.],
        [232., 121., 249.],
    ];

    fn look() -> Look {
        Look {
            listening: true,
            dark: true,
            stops: Rc::new(PRISM),
            intensity: 1.,
            height: 26.,
            follow_hover: true,
        }
    }

    fn drawn(look: &Look, sight: Sight, t: f32) -> Vec<Facet> {
        let mut all = Vec::new();
        facets(look, sight, (618., 142.), t, |facet| all.push(facet));
        all
    }

    // The numbers are what EasyUI's `drawCrystalField` gives for the same frame, run in JavaScript.
    #[test]
    fn the_crystals_are_easyuis() {
        let hover = Sight {
            x: 300.,
            y: 60.,
            strength: 0.9,
            velocity: 400.,
        };
        let light = Look {
            listening: false,
            dark: false,
            ..look()
        };
        for (look, sight, t, count, alpha, side, glint, red) in [
            (look(), Sight::default(), 0., 335, 157.91, 947.95, 1.838, 58932.),
            (light, Sight::default(), 3.7, 182, 59.79, 481.32, 0., 31631.),
            (look(), hover, 1.25, 843, 525.30, 2610.02, 15.758, 97726.),
        ] {
            let all = drawn(&look, sight, t);
            let sum = |of: fn(&Facet) -> f32| all.iter().map(of).sum::<f32>();
            assert_eq!(all.len(), count);
            assert!((sum(|facet| facet.alpha) - alpha).abs() < 0.1);
            assert!((sum(|facet| facet.side) - side).abs() < 0.1);
            assert!((sum(|facet| facet.glint) - glint).abs() < 0.01);
            assert!((sum(|facet| facet.color[0]) - red).abs() < 20.);
        }
    }
}
