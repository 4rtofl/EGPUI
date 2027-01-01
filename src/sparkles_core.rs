// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Sparkles Core (<https://easyui.site/components/sparkles-core>): a field of twinkling particles that
//! drift, move away from (or toward) the pointer, and burst where it clicks. It fills its parent; its children are
//! centered over the particles.
//!
//! # Differences from EasyUI
//!
//! - It is drawn by the paint of `gpui::canvas` in place of a `<canvas>`. Circles are quads with rounded corners, and
//!   the stars (4 points joined by quadratic curves) and the crosses are paths cut into triangles.
//! - As in the original, the particles move one step each time they are drawn (on a 120 Hz screen they move twice as
//!   fast as at 60 Hz, and so does the original in Chrome).
//! - `blur` (the canvas's `filter: blur()`) is drawn by making each particle a blurred circle (a GPUI shadow). The
//!   stars and the crosses become circles too.
//! - As in the original, the particles are made anew when the props change and when the size changes (the original
//!   makes them anew each time the parent renders).
//! - Colors are taken as `Hsla` in place of CSS strings, and `background` is taken as one color in place of a CSS
//!   background.
//! - The IntersectionObserver that stops it when it leaves the screen, and stopping under `prefers-reduced-motion`, are
//!   not offered.
//! - The original does not follow a touch whose `pointerType` is `touch`. This distinction is not made (GPUI receives a
//!   touch as the mouse).

use std::f32::consts::PI;

use gpui::{
    AnyElement, App, Bounds, ContentMask, Corners, ElementId, Hsla, IntoElement, ParentElement, Pixels, Point,
    RenderOnce, Rgba, Styled, Window, canvas, div, point, prelude::*, px, size,
};

use crate::canvas_2d::{self, Mesh, Rng, faded};
use crate::motion::{self, Easing, Tween};
use crate::theme;

/// The shape of the particles of [`SparklesCore`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SparkleShape {
    /// Dots.
    #[default]
    Circle,
    /// Four-pointed stars.
    Star,
    /// Thin crosses.
    Cross,
    /// 60% dots, 25% stars and 15% crosses.
    Mixed,
}

/// Which way the particles of [`SparklesCore`] drift.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SparkleDirection {
    /// Each its own slow way.
    #[default]
    None,
    /// Up.
    Top,
    /// Down.
    Bottom,
    /// To the left.
    Left,
    /// To the right.
    Right,
}

/// What the pointer does to the particles of [`SparklesCore`] near it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SparkleCursorMode {
    /// Pushes them away.
    #[default]
    Repulse,
    /// Pulls them in.
    Attract,
    /// Makes them larger and brighter.
    Sparkle,
    /// Nothing.
    None,
}

/// A field of twinkling particles.
///
/// ```no_run
/// use egpui::{SparkleShape, SparklesCore};
/// use gpui::{ParentElement, Styled};
/// # fn view() -> impl gpui::IntoElement {
/// gpui::div().h_96().child(
///     SparklesCore::new("sparkles")
///         .particle_shape(SparkleShape::Mixed)
///         .child("Sparkles Core"),
/// )
/// # }
/// ```
#[derive(IntoElement)]
pub struct SparklesCore {
    id: ElementId,
    config: Config,
    background: Option<Hsla>,
    opacity: f32,
    blur: f32,
    paused: bool,
    children: Vec<AnyElement>,
}

/// What the particles are made from: they are made again when it changes.
#[derive(Clone, PartialEq)]
struct Config {
    particle_size: Option<f32>,
    min_size: f32,
    max_size: f32,
    speed: f32,
    particle_color: Hsla,
    particle_colors: Vec<Hsla>,
    particle_density: f32,
    particle_count: Option<usize>,
    particle_shape: SparkleShape,
    direction: SparkleDirection,
    twinkle: bool,
    twinkle_speed: f32,
    interactive: bool,
    cursor_mode: SparkleCursorMode,
    cursor_radius: f32,
    click_push: usize,
}

/// framer-motion's alias of [`SparklesCore`].
pub type Sparkles = SparklesCore;

impl SparklesCore {
    /// White dots from 0.6px to 2.4px, 120 to each 400×400px, that move away from the pointer.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            config: Config {
                particle_size: None,
                min_size: 0.6,
                max_size: 2.4,
                speed: 1.,
                particle_color: gpui::white(),
                particle_colors: Vec::new(),
                particle_density: 120.,
                particle_count: None,
                particle_shape: SparkleShape::Circle,
                direction: SparkleDirection::None,
                twinkle: true,
                twinkle_speed: 1.,
                interactive: true,
                cursor_mode: SparkleCursorMode::Repulse,
                cursor_radius: 140.,
                click_push: 6,
            },
            background: None,
            opacity: 1.,
            blur: 0.,
            paused: false,
            children: Vec::new(),
        }
    }

    /// The color behind the particles (transparent by default).
    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// One size for every particle, instead of [`SparklesCore::min_size`] to [`SparklesCore::max_size`].
    pub fn particle_size(mut self, size: f32) -> Self {
        self.config.particle_size = Some(size);
        self
    }

    /// The smallest radius (px) of a particle.
    pub fn min_size(mut self, size: f32) -> Self {
        self.config.min_size = size;
        self
    }

    /// The largest radius (px) of a particle.
    pub fn max_size(mut self, size: f32) -> Self {
        self.config.max_size = size;
        self
    }

    /// How fast the particles move (1 is EasyUI's pace).
    pub fn speed(mut self, speed: f32) -> Self {
        self.config.speed = speed;
        self
    }

    /// The color of the particles when [`SparklesCore::particle_colors`] gives none.
    pub fn particle_color(mut self, color: impl Into<Hsla>) -> Self {
        self.config.particle_color = color.into();
        self
    }

    /// Colors for the particles, each picked at random.
    pub fn particle_colors(mut self, colors: impl IntoIterator<Item = impl Into<Hsla>>) -> Self {
        self.config.particle_colors = colors.into_iter().map(Into::into).collect();
        self
    }

    /// How many particles there are to each 400×400px (at least 12 in all).
    pub fn particle_density(mut self, density: f32) -> Self {
        self.config.particle_density = density;
        self
    }

    /// How many particles there are, whatever the size.
    pub fn particle_count(mut self, count: usize) -> Self {
        self.config.particle_count = Some(count);
        self
    }

    /// The shape of the particles.
    pub fn particle_shape(mut self, shape: SparkleShape) -> Self {
        self.config.particle_shape = shape;
        self
    }

    /// Which way the particles drift.
    pub fn direction(mut self, direction: SparkleDirection) -> Self {
        self.config.direction = direction;
        self
    }

    /// Whether the particles brighten and dim.
    pub fn twinkle(mut self, twinkle: bool) -> Self {
        self.config.twinkle = twinkle;
        self
    }

    /// How fast the particles twinkle (1 is EasyUI's pace).
    pub fn twinkle_speed(mut self, speed: f32) -> Self {
        self.config.twinkle_speed = speed;
        self
    }

    /// Whether the pointer moves the particles and a click bursts them.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.config.interactive = interactive;
        self
    }

    /// What the pointer does to the particles near it.
    pub fn cursor_mode(mut self, mode: SparkleCursorMode) -> Self {
        self.config.cursor_mode = mode;
        self
    }

    /// How near (px) the pointer has to be to move a particle.
    pub fn cursor_radius(mut self, radius: f32) -> Self {
        self.config.cursor_radius = radius;
        self
    }

    /// How many particles a click throws.
    pub fn click_push(mut self, count: usize) -> Self {
        self.config.click_push = count;
        self
    }

    /// The opacity of every particle, 0 to 1.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// How much (px) to blur the particles.
    pub fn blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }

    /// Stops the particles where they are.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }
}

impl ParentElement for SparklesCore {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Circle,
    Star,
    Cross,
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    base_size: f32,
    current_size: f32,
    color: Rgba,
    opacity: f32,
    min_opacity: f32,
    max_opacity: f32,
    twinkle_phase: f32,
    twinkle_freq: f32,
    shape: Shape,
    /// For the particles of a click: their age and how long they last, in frames.
    burst: Option<(f32, f32)>,
}

struct Field {
    particles: Vec<Particle>,
    made_for: Option<(Config, f32, f32)>,
    /// Where the pointer is, from the field's top left corner, while it is over the field.
    pointer: Option<Point<Pixels>>,
    bounds: Bounds<Pixels>,
    rng: Rng,
}

impl Config {
    fn palette(&self) -> Vec<Rgba> {
        if self.particle_colors.is_empty() {
            vec![self.particle_color.into()]
        } else {
            self.particle_colors.iter().map(|&color| color.into()).collect()
        }
    }

    fn particle(&self, rng: &mut Rng, width: f32, height: f32, burst_at: Option<(f32, f32)>) -> Particle {
        let (min, max) = (
            self.particle_size.unwrap_or(self.min_size),
            self.particle_size.unwrap_or(self.max_size),
        );
        let size = min + rng.next() * (max - min);
        let color = *rng.pick(&self.palette());
        let base = 0.4 * self.speed.max(0.1);
        let (vx, vy) = if burst_at.is_some() {
            let angle = rng.next() * PI * 2.;
            let push = (1. + rng.next() * 3.) * base;
            (angle.cos() * push, angle.sin() * push)
        } else {
            let across = |rng: &mut Rng| (rng.next() - 0.5) * 0.2 * base;
            let along = |rng: &mut Rng| (0.5 + rng.next() * 0.8) * base;
            match self.direction {
                SparkleDirection::Top => (across(rng), -along(rng)),
                SparkleDirection::Bottom => (across(rng), along(rng)),
                SparkleDirection::Left => {
                    let vx = -along(rng);
                    (vx, across(rng))
                }
                SparkleDirection::Right => {
                    let vx = along(rng);
                    (vx, across(rng))
                }
                _ => {
                    let vx = (rng.next() - 0.5) * 0.5 * base;
                    (vx, (rng.next() - 0.5) * 0.5 * base)
                }
            }
        };
        let shape = match self.particle_shape {
            SparkleShape::Star => Shape::Star,
            SparkleShape::Cross => Shape::Cross,
            SparkleShape::Mixed => match rng.next() {
                r if r < 0.6 => Shape::Circle,
                r if r < 0.85 => Shape::Star,
                _ => Shape::Cross,
            },
            _ => Shape::Circle,
        };
        let min_opacity = 0.1 + rng.next() * 0.3;
        let max_opacity = 0.7 + rng.next() * 0.3;
        let (x, y) = match burst_at {
            Some(at) => at,
            None => {
                let x = rng.next() * width;
                (x, rng.next() * height)
            }
        };
        Particle {
            x,
            y,
            vx,
            vy,
            base_size: size,
            current_size: size,
            color,
            opacity: min_opacity + rng.next() * (max_opacity - min_opacity),
            min_opacity,
            max_opacity,
            twinkle_phase: rng.next() * PI * 2.,
            twinkle_freq: (0.02 + rng.next() * 0.05) * self.twinkle_speed.max(0.2),
            shape,
            burst: burst_at.map(|_| (0., 45. + rng.next() * 35.)),
        }
    }
}

impl Field {
    fn make(&mut self, config: &Config, width: f32, height: f32) {
        let count = config
            .particle_count
            .unwrap_or_else(|| ((width * height / (400. * 400.) * config.particle_density).floor() as usize).max(12));
        self.particles = (0..count)
            .map(|_| config.particle(&mut self.rng, width, height, None))
            .collect();
    }

    fn step(&mut self, config: &Config, width: f32, height: f32) {
        self.particles.retain_mut(|particle| match &mut particle.burst {
            Some((life, max_life)) => {
                *life += 1.;
                *life < *max_life
            }
            None => true,
        });
        let pointer = self
            .pointer
            .filter(|_| config.interactive)
            .map(|at| (f32::from(at.x), f32::from(at.y)));
        for p in &mut self.particles {
            p.x += p.vx;
            p.y += p.vy;
            if config.twinkle {
                p.twinkle_phase += p.twinkle_freq;
                let sine = (p.twinkle_phase.sin() + 1.) / 2.;
                p.opacity = p.min_opacity + sine * (p.max_opacity - p.min_opacity);
            }
            if let Some((mx, my)) = pointer {
                let (dx, dy) = (p.x - mx, p.y - my);
                let dist = dx.hypot(dy);
                if dist < config.cursor_radius && dist > 0.001 {
                    let force = (1. - dist / config.cursor_radius) * 2.;
                    let angle = dy.atan2(dx);
                    match config.cursor_mode {
                        SparkleCursorMode::Repulse => {
                            p.x += angle.cos() * force * 1.8;
                            p.y += angle.sin() * force * 1.8;
                        }
                        SparkleCursorMode::Attract => {
                            p.x -= angle.cos() * force * 1.2;
                            p.y -= angle.sin() * force * 1.2;
                        }
                        SparkleCursorMode::Sparkle => {
                            p.opacity = (p.opacity + 0.3).min(1.);
                            p.current_size = p.base_size * 1.6;
                        }
                        SparkleCursorMode::None => {}
                    }
                } else {
                    p.current_size = p.base_size;
                }
            }
            if p.x < -10. {
                p.x = width + 10.;
            } else if p.x > width + 10. {
                p.x = -10.;
            }
            if p.y < -10. {
                p.y = height + 10.;
            } else if p.y > height + 10. {
                p.y = -10.;
            }
        }
    }

    fn paint(&self, bounds: Bounds<Pixels>, opacity: f32, blur: f32, window: &mut Window) {
        for p in &self.particles {
            let mut alpha = p.opacity;
            if let Some((life, max_life)) = p.burst {
                alpha *= 1. - life / max_life;
            }
            let color = faded(p.color, (alpha * opacity).clamp(0., 1.));
            let center = point(bounds.origin.x + px(p.x), bounds.origin.y + px(p.y));
            if blur > 0. {
                let r = px(p.current_size);
                window.paint_drop_shadows(
                    Bounds::new(point(center.x - r, center.y - r), size(r * 2., r * 2.)),
                    Corners::all(r),
                    // `filter: blur(blur)` blurs with a Gaussian of standard deviation `blur`.
                    &[theme::gaussian_shadow(0., 0., blur, 0., color)],
                );
                continue;
            }
            match p.shape {
                Shape::Circle => canvas_2d::circle(window, center, p.current_size, color),
                Shape::Star => canvas_2d::star(window, center, p.current_size * 1.2, color),
                Shape::Cross => cross(window, center, p.current_size * 1.2, color),
            }
        }
    }
}

/// A plus sign `3.2r` wide, its arms `0.6r` thick.
fn cross(window: &mut Window, center: Point<Pixels>, r: f32, color: Hsla) {
    let at = |x: f32, y: f32| point(center.x + px(x), center.y + px(y));
    let mut mesh = Mesh::new();
    let rect = |mesh: &mut Mesh, x0: f32, y0: f32, x1: f32, y1: f32| {
        mesh.triangle(at(x0, y0), at(x1, y0), at(x1, y1));
        mesh.triangle(at(x0, y0), at(x1, y1), at(x0, y1));
    };
    let (half, arm) = (r * 0.3, r * 1.6);
    // The two bars as three rectangles that do not overlap: a canvas fills their union once.
    rect(&mut mesh, -half, -arm, half, arm);
    rect(&mut mesh, -arm, -half, -half, half);
    rect(&mut mesh, half, -half, arm, half);
    mesh.paint(window, color);
}

impl RenderOnce for SparklesCore {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = window.use_keyed_state(self.id.clone(), cx, |_, _| Field {
            particles: Vec::new(),
            made_for: None,
            pointer: None,
            bounds: Bounds::default(),
            rng: Rng::new(),
        });
        let shown = motion::animate_from(
            window,
            cx,
            (self.id.clone(), "ready"),
            0.,
            1.,
            Tween::new(0.8, Easing::EASE_OUT),
        );
        let Self {
            config,
            opacity,
            blur,
            paused,
            ..
        } = self;
        let interactive = config.interactive;
        let click_push = config.click_push;

        let particles = canvas(|_, _, _| {}, {
            let (field, config) = (field.clone(), config.clone());
            move |bounds, _, window, cx| {
                let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                if width <= 0. || height <= 0. {
                    return;
                }
                field.update(cx, |field, _| {
                    field.bounds = bounds;
                    let made_for = (config.clone(), width, height);
                    if field.made_for.as_ref() != Some(&made_for) {
                        field.make(&config, width, height);
                        field.made_for = Some(made_for);
                    }
                    if !paused {
                        field.step(&config, width, height);
                    }
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        field.paint(bounds, opacity, blur, window)
                    });
                });
                if !paused {
                    window.request_animation_frame();
                }
            }
        })
        .absolute()
        .inset_0()
        .size_full();

        div()
            .id(self.id)
            .relative()
            .size_full()
            .overflow_hidden()
            .opacity(shown)
            .when_some(self.background, |root, background| root.bg(background))
            .on_mouse_move({
                let field = field.clone();
                move |event, _, cx| {
                    if interactive {
                        field.update(cx, |field, _| {
                            field.pointer = Some(event.position - field.bounds.origin);
                        });
                    }
                }
            })
            .on_hover({
                let field = field.clone();
                move |hovered, _, cx| {
                    if !hovered {
                        field.update(cx, |field, _| field.pointer = None);
                    }
                }
            })
            .on_click(move |event, _, cx| {
                if !interactive || click_push == 0 {
                    return;
                }
                field.update(cx, |field, _| {
                    let at = event.position() - field.bounds.origin;
                    let (width, height) = (f32::from(field.bounds.size.width), f32::from(field.bounds.size.height));
                    let burst_at = Some((f32::from(at.x), f32::from(at.y)));
                    for _ in 0..click_push {
                        let particle = config.particle(&mut field.rng, width, height, burst_at);
                        field.particles.push(particle);
                    }
                });
            })
            .child(particles)
            .when(!self.children.is_empty(), |root| {
                root.child(
                    div()
                        .relative()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(self.children),
                )
            })
    }
}
