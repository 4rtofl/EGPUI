// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Gravity Particle Burst (<https://easyui.site/components/gravity-particle-burst>): a button that throws
//! a ring of particles from where it is pressed, which fall back under gravity.
//!
//! # Differences from EasyUI
//!
//! - Instead of a `<canvas>`, the particles are drawn as quads with rounded corners in the paint of `gpui::canvas`. As
//!   in the original, the particles move in the screen's pixels (units of CSS px multiplied by devicePixelRatio). That
//!   only gravity (0.16 per frame) is not multiplied by that ratio is kept the same too.
//! - As in the original, the particles move one step each time they are drawn (on a 120 Hz screen they move twice as
//!   fast as at 60 Hz, and so does the original in Chrome).
//! - The particles come out when the left button is pressed (the original uses `pointerdown`, so any button does it).
//! - There is no `active:scale-[0.97]`, which shrinks it to 0.97 while pressed, and no 150ms change of the hover color
//!   (`transition`).
//! - The particles are not held back under `prefers-reduced-motion` (GPUI does not read this setting).

use gpui::{
    AnyElement, App, ContentMask, ElementId, FontWeight, IntoElement, MouseButton, ParentElement, Pixels, Point,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::*, px, rgb,
};

use crate::canvas_2d::{self, Rng, rgba};
use crate::focus::{focus_ring, is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::pressable::child_id;
use crate::tailwind::AMBER_300;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

const PALETTE: [u32; 5] = [0xffffff, 0xf4f4f5, 0xe4e4e7, 0xfde047, 0x93c5fd];

/// The room the particles have around the button, as the canvas's `-inset-20`.
const ROOM: f32 = 80.;

/// A button that bursts into particles where it is pressed.
///
/// ```no_run
/// use egpui::GravityParticleBurst;
/// use gpui::ParentElement;
/// # fn view() -> impl gpui::IntoElement {
/// GravityParticleBurst::new("release").child("Commit release")
/// # }
/// ```
#[derive(IntoElement)]
pub struct GravityParticleBurst {
    id: ElementId,
    label: SharedString,
    particle_count: usize,
    children: Vec<AnyElement>,
}

impl GravityParticleBurst {
    /// A button reading "Create particle burst" that throws 36 particles.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Create particle burst".into(),
            particle_count: 36,
            children: Vec::new(),
        }
    }

    /// The text on the button when it has no children.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// How many particles a press throws.
    pub fn particle_count(mut self, count: usize) -> Self {
        self.particle_count = count;
        self
    }
}

impl ParentElement for GravityParticleBurst {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A particle, in the canvas's device pixels.
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    age: f32,
    size: f32,
    color: u32,
}

#[derive(Default)]
struct Burst {
    particles: Vec<Particle>,
    /// Where the canvas is in the window.
    origin: Point<Pixels>,
}

impl Burst {
    fn throw(&mut self, at: Point<Pixels>, count: usize, scale: f32, rng: &mut Rng) {
        let x = f32::from(at.x - self.origin.x) * scale;
        let y = f32::from(at.y - self.origin.y) * scale;
        self.particles.extend((0..count).map(|index| {
            let angle =
                -std::f32::consts::PI + std::f32::consts::TAU * index as f32 / count as f32 + (rng.next() - 0.5) * 0.4;
            let force = (2.4 + rng.next() * 4.2) * scale;
            Particle {
                x,
                y,
                vx: angle.cos() * force,
                vy: angle.sin() * force - 1.8 * scale,
                life: 42. + rng.next() * 32.,
                age: 0.,
                size: (1.5 + rng.next() * 2.2) * scale,
                color: *rng.pick(&PALETTE),
            }
        }));
    }

    fn step(&mut self) {
        for particle in &mut self.particles {
            particle.x += particle.vx;
            particle.y += particle.vy;
            particle.vx *= 0.98;
            particle.vy = particle.vy * 0.98 + 0.16;
            particle.age += 1.;
        }
        self.particles.retain(|particle| particle.age < particle.life);
    }
}

impl RenderOnce for GravityParticleBurst {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let burst = window.use_keyed_state(self.id.clone(), cx, |_, _| Burst::default());
        // The `<button>`: a tab stop. It has no click handler: the particles come on `pointerdown` only.
        let focus = keyed_focus(window, cx, child_id(&self.id, "focus"), true);
        let focus_visible = is_focus_visible(&focus, window, cx);
        let theme = cx.theme();
        let count = self.particle_count;
        let content: Vec<AnyElement> = if self.children.is_empty() {
            vec![self.label.into_any_element()]
        } else {
            self.children
        };

        let particles = canvas(|_, _, _| {}, {
            let burst = burst.clone();
            move |bounds, _, window, cx| {
                let scale = window.scale_factor();
                let busy = burst.update(cx, |burst, _| {
                    burst.origin = bounds.origin;
                    if burst.particles.is_empty() {
                        return false;
                    }
                    burst.step();
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        for particle in &burst.particles {
                            let progress = particle.age / particle.life;
                            let center = point(
                                bounds.origin.x + px(particle.x / scale),
                                bounds.origin.y + px(particle.y / scale),
                            );
                            let radius = particle.size * (1. - progress * 0.3) / scale;
                            canvas_2d::circle(
                                window,
                                center,
                                radius,
                                canvas_2d::faded(rgba(particle.color, 1.), 1. - progress),
                            );
                        }
                    });
                    !burst.particles.is_empty()
                });
                if busy {
                    window.request_animation_frame();
                }
            }
        })
        .absolute()
        .top(px(-ROOM))
        .left(px(-ROOM))
        .right(px(-ROOM))
        .bottom(px(-ROOM));

        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .rounded(theme.rounded_xl())
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let scale = window.scale_factor();
                burst.update(cx, |burst, cx| {
                    burst.throw(event.position, count, scale, &mut Rng::new());
                    cx.notify();
                });
            })
            .child(
                div()
                    .id("button")
                    .relative()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(theme.rounded_xl())
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.surface)
                    .px_5()
                    .py_3()
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .cursor_pointer()
                    .hover(|button| button.border_color(theme.border_hover).bg(theme.surface_raised))
                    .track_focus(&focus)
                    .child(Icon::new(IconName::Sparkles).color(rgb(AMBER_300)))
                    .child(div().children(content))
                    // `.focus-ring:focus-visible`
                    .when(focus_visible, |button| {
                        button.child(focus_ring(theme.rounded_xl(), theme.accent_ring))
                    }),
            )
            .child(particles)
    }
}
