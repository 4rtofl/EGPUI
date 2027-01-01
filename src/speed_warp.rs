// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Speed Warp (<https://easyui.site/components/speed-warp>): stars rushing at the viewer, drawn as streaks
//! from the center out. Without children it fills its parent as a background; with children it is a box of its
//! parent's size with the children over the stars.
//!
//! # Differences from EasyUI
//!
//! - In place of a `<canvas>`, the paint of `gpui::canvas` draws the streak of each star as a path of its own (a
//!   rectangle and a half circle at each end).
//! - As in the original (once per `requestAnimationFrame`), the stars move one step each time they are drawn (on a 120
//!   Hz screen they move twice as fast as at 60 Hz, and so does the original in Chrome).
//! - The original's `<canvas>` sets its size without multiplying by devicePixelRatio, so it is blurry on a Retina
//!   screen. Here it is drawn at the screen's resolution.
//! - The IntersectionObserver that stops it when it leaves the screen is not offered.

use crate::canvas_2d::{Mesh, Rng, rgba};
use gpui::{
    AnyElement, App, Bounds, ContentMask, ElementId, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled,
    Window, canvas, div, point, prelude::*, px,
};

/// Stars rushing at the viewer.
///
/// ```no_run
/// use egpui::SpeedWarp;
/// use gpui::{ParentElement, Styled};
/// # fn view() -> impl gpui::IntoElement {
/// gpui::div().relative().h_96().child(SpeedWarp::new("warp").speed(28.).star_count(650))
/// # }
/// ```
#[derive(IntoElement)]
pub struct SpeedWarp {
    id: ElementId,
    speed: f32,
    star_count: usize,
    paused: bool,
    children: Vec<AnyElement>,
}

impl SpeedWarp {
    /// 600 stars at speed 25.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            speed: 25.,
            star_count: 600,
            paused: false,
            children: Vec::new(),
        }
    }

    /// How far (px) a star comes closer each frame.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// How many stars there are.
    pub fn star_count(mut self, count: usize) -> Self {
        self.star_count = count;
        self
    }

    /// Stops the stars where they are.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }
}

impl ParentElement for SpeedWarp {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

struct Star {
    x: f32,
    y: f32,
    z: f32,
    prev_z: f32,
}

/// The stars, and what they were made for: EasyUI makes new ones when a prop changes.
struct Field {
    stars: Vec<Star>,
    made_for: Option<(f32, usize, bool)>,
    /// Whether to step once though paused: EasyUI draws one frame when it starts.
    step_once: bool,
    rng: Rng,
}

impl Field {
    fn make(&mut self, width: f32, height: f32, count: usize) {
        let rng = &mut self.rng;
        self.stars = (0..count)
            .map(|_| Star {
                x: (rng.next() - 0.5) * width * 2.,
                y: (rng.next() - 0.5) * height * 2.,
                z: rng.next() * width,
                prev_z: 0.,
            })
            .collect();
        self.step_once = true;
    }

    fn step(&mut self, width: f32, height: f32, speed: f32) {
        for star in &mut self.stars {
            star.prev_z = star.z;
            star.z -= speed;
            if star.z <= 0. {
                star.z = width;
                star.prev_z = width;
                star.x = (self.rng.next() - 0.5) * width * 2.;
                star.y = (self.rng.next() - 0.5) * height * 2.;
            }
        }
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let (cx, cy) = (width / 2., height / 2.);
        const FOCAL_LENGTH: f32 = 250.;
        let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
        for star in &self.stars {
            let sx = star.x / star.z * FOCAL_LENGTH + cx;
            let sy = star.y / star.z * FOCAL_LENGTH + cy;
            if !(0. ..=width).contains(&sx) || !(0. ..=height).contains(&sy) {
                continue;
            }
            let prev_x = star.x / star.prev_z * FOCAL_LENGTH + cx;
            let prev_y = star.y / star.prev_z * FOCAL_LENGTH + cy;
            let depth = 1. - star.z / width;
            let mut mesh = Mesh::new();
            mesh.line(at(prev_x, prev_y), at(sx, sy), depth * 2.5 + 0.5, true);
            mesh.paint(window, Hsla::from(rgba(0xffffff, depth.clamp(0.1, 1.))));
        }
    }
}

impl RenderOnce for SpeedWarp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = window.use_keyed_state(self.id.clone(), cx, |_, _| Field {
            stars: Vec::new(),
            made_for: None,
            step_once: false,
            rng: Rng::new(),
        });
        let (speed, count, paused) = (self.speed, self.star_count, self.paused);
        let stars = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                if width <= 0. || height <= 0. {
                    return;
                }
                field.update(cx, |field, _| {
                    if field.made_for != Some((speed, count, paused)) {
                        field.made_for = Some((speed, count, paused));
                        field.make(width, height, count);
                    }
                    let steps = if paused {
                        u32::from(std::mem::take(&mut field.step_once))
                    } else {
                        field.step_once = false;
                        1
                    };
                    for _ in 0..steps {
                        field.step(width, height, speed);
                    }
                    window.with_content_mask(Some(ContentMask { bounds }), |window| field.paint(bounds, window));
                });
                if !paused {
                    window.request_animation_frame();
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        if self.children.is_empty() {
            div().id(self.id).absolute().inset_0().size_full().child(stars)
        } else {
            div()
                .id(self.id)
                .relative()
                .size_full()
                .overflow_hidden()
                .child(stars)
                .child(div().relative().size_full().children(self.children))
        }
    }
}
