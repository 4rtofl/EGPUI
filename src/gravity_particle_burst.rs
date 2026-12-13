//! EasyUI's Gravity Particle Burst (<https://easyui.site/components/gravity-particle-burst>): a button that throws
//! a ring of particles from where it is pressed, which fall back under gravity.
//!
//! # EasyUI との違い
//!
//! - `<canvas>` の代わりに、`gpui::canvas` の paint で、粒を角の丸い quad で描く。粒は、元と同じく画面の画素（CSS の px に
//!   devicePixelRatio を掛けた単位）で動かす。重力（1 フレームに 0.16）にだけ倍率を掛けないことも同じにしてある
//! - 粒は、元と同じく 1 フレームに 1 歩進める。GPUI の 1 フレームの長さは画面によって違うので、1/60 秒ごとに 1 歩進める
//! - 粒を出すのは左のボタンを押したとき（元は `pointerdown` なので、どのボタンでも出る）
//! - 押している間に 0.97 倍に縮む `active:scale-[0.97]` と、hover の色の 150ms の変化（`transition`）は無い
//! - `prefers-reduced-motion` で粒を出さない働きは無い（GPUI はこの設定を読まない）

use std::time::Instant;

use gpui::{
    AnyElement, App, ContentMask, ElementId, FontWeight, IntoElement, MouseButton, ParentElement, Pixels, Point,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::*, px, rgb,
};

use crate::canvas_2d::{self, FrameClock, Rng, rgba};
use crate::focus::{focus_ring, is_focus_visible};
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
    clock: FrameClock,
}

impl Burst {
    fn throw(&mut self, at: Point<Pixels>, count: usize, scale: f32, rng: &mut Rng) {
        if self.particles.is_empty() {
            self.clock.reset();
        }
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
        let focus = window
            .use_keyed_state(child_id(&self.id, "focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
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
                    for _ in 0..burst.clock.advance(Instant::now()) {
                        burst.step();
                    }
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
