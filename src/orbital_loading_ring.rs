// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Orbital Loading Ring (<https://easyui.site/components/orbital-loading-ring>): a loading mark of glowing
//! dots circling a pulsing core, the outer one clockwise and the inner one the other way.
//!
//! # Differences from EasyUI
//!
//! - The orbits are not turned `div`s: each dot is placed on its circle by its angle at the moment. The two faint
//!   tracks (dashed outside, solid inside) are drawn with `canvas`.
//! - The core's `scale` (0.96 to 1.04) is drawn by changing its size around its middle.
//! - It keeps moving when the system asks for reduced motion: GPUI does not read `prefers-reduced-motion`.
//! - `label` is kept for screen readers in EasyUI (`sr-only`, `role="status"`); EGPUI fills no accessibility tree, so
//!   it is not drawn.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Div, ElementId, Hsla, IntoElement, PathBuilder, Pixels, Refineable, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, canvas, div, prelude::*, px, rgb,
};

use crate::motion::Easing;
use crate::motion::{self};
use crate::overlay::{arc_points, child_id};
use crate::tailwind::{WHITE, ZINC_300, ZINC_400};
use crate::theme::{ActiveTheme, shadow};

/// Which dots an [`OrbitalLoadingRing`] has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OrbitalVariant {
    /// A bright and a faint dot outside, one dot inside.
    #[default]
    Default,
    /// Two dots on each orbit.
    Dense,
    /// One dot on each orbit.
    Minimal,
}

/// A loading mark of orbiting dots. See the [module](self).
#[derive(IntoElement)]
pub struct OrbitalLoadingRing {
    id: ElementId,
    size: Pixels,
    speed: f32,
    variant: OrbitalVariant,
    label: SharedString,
    style: StyleRefinement,
}

impl OrbitalLoadingRing {
    /// A 72px ring at its usual speed. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: px(72.),
            speed: 1.,
            variant: OrbitalVariant::default(),
            label: "Loading".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Its width and height (72px).
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// How many times faster than usual it moves (1: the outer orbit takes 2.4s a turn, the inner 1.6s, the core
    /// pulses every 1.2s).
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Which dots it has.
    pub fn variant(mut self, variant: OrbitalVariant) -> Self {
        self.variant = variant;
        self
    }

    /// What it says to screen readers ("Loading"; not drawn).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl Styled for OrbitalLoadingRing {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// A dot `diameter` wide whose middle is `radius` from `center`, at `angle` radians clockwise from the right.
fn satellite(center: Pixels, radius: Pixels, angle: f32, diameter: Pixels, color: Hsla) -> Div {
    div()
        .absolute()
        .left(center + radius * angle.cos() - diameter / 2.)
        .top(center + radius * angle.sin() - diameter / 2.)
        .size(diameter)
        .rounded_full()
        .bg(color)
}

fn repeat(seconds: f32) -> Animation {
    Animation::new(Duration::from_secs_f32(seconds)).repeat()
}

impl RenderOnce for OrbitalLoadingRing {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let size = self.size;
        let half = size / 2.;
        let variant = self.variant;
        let speed = self.speed.max(0.001);
        let id = self.id.clone();

        // The `viewBox="0 0 100 100"` tracks.
        let tracks = canvas(
            |_, _, _| {},
            |bounds, _, window, _| {
                let unit = bounds.size.width / 100.;
                let center = bounds.center();
                let mut outer = PathBuilder::stroke(unit * 1.5).dash_array(&[unit * 3., unit * 3.]);
                outer.add_polygon(&arc_points(center, unit * 44., 0., TAU), true);
                if let Ok(path) = outer.build() {
                    window.paint_path(path, hex(0x282828));
                }
                let mut inner = PathBuilder::stroke(unit * 1.5);
                inner.add_polygon(&arc_points(center, unit * 30., 0., TAU), true);
                if let Ok(path) = inner.build() {
                    window.paint_path(path, hex(0x333333));
                }
            },
        )
        .absolute()
        .inset_0();

        // `inset-0`, turning clockwise: a 10px dot 4px above the top (`-top-1`), a 6px one 2px below the bottom.
        let outer =
            div()
                .absolute()
                .inset_0()
                .with_animation(child_id(&id, "outer"), repeat(2.4 / speed), move |orbit, t| {
                    let turn = t * TAU;
                    orbit
                        .child(
                            satellite(half, half - px(1.), turn - FRAC_PI_2, px(10.), hex(WHITE)).shadow(vec![shadow(
                                0.,
                                0.,
                                10.,
                                2.,
                                hex(WHITE).opacity(0.6),
                            )]),
                        )
                        .when(variant != OrbitalVariant::Minimal, |orbit| {
                            orbit.child(satellite(
                                half,
                                half - px(1.),
                                turn + FRAC_PI_2,
                                px(6.),
                                hex(WHITE).opacity(0.4),
                            ))
                        })
                });

        // `inset-[18%]`, turning the other way: an 8px dot 4px above its top, and for `dense` a 6px one 4px past
        // its right.
        let inner_radius = size * 0.32;
        let inner =
            div()
                .absolute()
                .inset_0()
                .with_animation(child_id(&id, "inner"), repeat(1.6 / speed), move |orbit, t| {
                    let turn = (1. - Easing::CubicBezier(0.4, 0., 0.2, 1.).apply(t)) * TAU;
                    orbit
                        .child(
                            satellite(half, inner_radius, turn - FRAC_PI_2, px(8.), hex(ZINC_300))
                                .shadow(vec![shadow(0., 0., 8., 0., hex(WHITE).opacity(0.4))]),
                        )
                        .when(variant == OrbitalVariant::Dense, |orbit| {
                            orbit.child(satellite(
                                half,
                                inner_radius + px(1.),
                                turn,
                                px(6.),
                                hex(ZINC_400).opacity(0.5),
                            ))
                        })
                });

        let core = div().flex_none().rounded_full().bg(hex(WHITE)).with_animation(
            child_id(&id, "core"),
            repeat(1.2 / speed),
            |core, t| {
                let scale = motion::keyframes(&[0.96, 1.04, 0.96], t, Easing::EASE_IN_OUT);
                core.size(px(12. * scale))
                    .opacity(motion::keyframes(&[0.6, 1., 0.6], t, Easing::EASE_IN_OUT))
                    .shadow(vec![shadow(0., 0., 12., 0., hex(WHITE).opacity(0.5))])
            },
        );

        let mut root = div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(size)
            .text_color(theme.text_primary);
        root.style().refine(&self.style);
        root.child(tracks).child(outer).child(inner).child(core)
    }
}
