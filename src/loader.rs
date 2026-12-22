// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Loader (<https://easyui.site/components/loader>): a quiet loading mark that keeps moving: a turning arc,
//! three breathing dots, a sliding line or rings that spread out.
//!
//! # Differences from EasyUI
//!
//! - The arc is drawn with `canvas` (a background ring and an arc a third of the way round, both 3/40 of the size
//!   wide), turned a little each frame: GPUI cannot turn an `svg` drawn from a string.
//! - The dots' and the rings' `scale` is drawn by changing their size around their middle; the rings' border stays 1px.
//! - Every dot and ring is in its cycle from the start: framer-motion shows a delayed one unanimated (full size, fully
//!   opaque) until its delay first passes.
//! - `label` is kept for screen readers in EasyUI (`sr-only`, `role="status"`); EGPUI fills no accessibility tree, so it
//!   is not drawn.

use std::f32::consts::TAU;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, Hsla, IntoElement, PathBuilder, Pixels, Refineable, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, canvas, div, prelude::*, px, relative, rgb,
};

use crate::motion::Easing;
use crate::motion::{self};
use crate::overlay::{arc_points, child_id, delayed};
use crate::theme::ActiveTheme;

/// How a [`Loader`] moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoaderVariant {
    /// An arc turning around a faint ring.
    #[default]
    Arc,
    /// Three dots that grow and brighten one after another.
    Dots,
    /// A short bar sliding along a track.
    Line,
    /// Rings that spread out from a dot and fade.
    Rings,
}

/// A loading mark. See the [module](self).
#[derive(IntoElement)]
pub struct Loader {
    id: ElementId,
    size: Pixels,
    variant: LoaderVariant,
    label: SharedString,
    reduce_motion: bool,
    color: Option<Hsla>,
    style: StyleRefinement,
}

impl Loader {
    /// A 32px turning arc. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: px(32.),
            variant: LoaderVariant::default(),
            label: "Loading...".into(),
            reduce_motion: false,
            color: None,
            style: StyleRefinement::default(),
        }
    }

    /// Its size (32px): the arc's and the rings' width, half the dots' row and the line's length.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// How it moves.
    pub fn variant(mut self, variant: LoaderVariant) -> Self {
        self.variant = variant;
        self
    }

    /// What it says to screen readers ("Loading..."; not drawn).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Only fades instead of moving: the arc stands still, the line stays at the start.
    pub fn reduce_motion(mut self, reduce: bool) -> Self {
        self.reduce_motion = reduce;
        self
    }

    /// Its color (the text's primary color, or `#FAFAFA` for the line).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

impl Styled for Loader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn repeat(seconds: f32) -> Animation {
    Animation::new(Duration::from_secs_f32(seconds)).repeat()
}

/// The arc at `turn` (0 to 1) of a turn, in a square of `bounds`, as EasyUI's 40-unit `viewBox` draws it.
fn paint_arc(bounds: gpui::Bounds<Pixels>, turn: f32, color: Hsla, window: &mut Window) {
    let unit = bounds.size.width / 40.;
    let center = bounds.center();
    let radius = unit * 16.;
    let width = unit * 3.;

    let mut track = PathBuilder::stroke(width);
    track.add_polygon(&arc_points(center, radius, 0., TAU), true);
    if let Ok(path) = track.build() {
        let track_color: Hsla = rgb(0x1f1f1f).into();
        window.paint_path(path, track_color.opacity(0.6));
    }

    // `strokeDasharray="100" strokeDashoffset="65"`: 35 of the circle's 100.5 units, from its right, with round ends.
    let start = turn * TAU;
    let sweep = 35. / (TAU * 16.) * TAU;
    let points = arc_points(center, radius, start, sweep);
    let mut arc = PathBuilder::stroke(width);
    arc.add_polygon(&points, false);
    if let Ok(path) = arc.build() {
        window.paint_path(path, color);
    }
    for end in [points[0], points[points.len() - 1]] {
        let mut cap = PathBuilder::fill();
        cap.add_polygon(&arc_points(end, width / 2., 0., TAU), true);
        if let Ok(path) = cap.build() {
            window.paint_path(path, color);
        }
    }
}

impl RenderOnce for Loader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let current = self.color.unwrap_or(theme.text_primary);
        let size = self.size;
        let reduce = self.reduce_motion;
        let id = self.id.clone();

        let mark = match self.variant {
            LoaderVariant::Arc => {
                let arc = move |turn: f32| {
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| paint_arc(bounds, turn, current, window),
                    )
                    .size_full()
                };
                let frame = div().size(size).relative().flex();
                if reduce {
                    frame.child(arc(0.)).into_any_element()
                } else {
                    // `animate-spin` at 2.5s a turn.
                    frame
                        .with_animation(child_id(&id, "spin"), repeat(2.5), move |frame, t| frame.child(arc(t)))
                        .into_any_element()
                }
            }
            LoaderVariant::Dots => {
                let dot = (size * 0.18).max(px(4.));
                div()
                    .w(size * 1.5)
                    .h(size * 0.4)
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_1p5()
                    .children((0..3).map(|i| {
                        let delay = i as f32 * 0.22;
                        div()
                            .size(dot)
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .with_animation(
                                child_id(&id, ["dot-0", "dot-1", "dot-2"][i]),
                                repeat(1.4),
                                move |slot, t| {
                                    let t = delayed(t, 1.4, delay);
                                    let (scale, opacity) = if reduce {
                                        (1., motion::opacity_keyframes(&[0.3, 0.8, 0.3], t, Easing::EASE_IN_OUT))
                                    } else {
                                        (
                                            motion::keyframes(&[0.8, 1.25, 0.8], t, Easing::EASE_IN_OUT),
                                            motion::opacity_keyframes(&[0.3, 1., 0.3], t, Easing::EASE_IN_OUT),
                                        )
                                    };
                                    slot.opacity(opacity)
                                        .child(div().size(dot * scale).flex_none().rounded_full().bg(current))
                                },
                            )
                    }))
                    .into_any_element()
            }
            LoaderVariant::Line => {
                let bar = self.color.unwrap_or_else(|| rgb(0xfafafa).into());
                div()
                    .relative()
                    .w(size * 2.)
                    .h((size * 0.08).max(px(3.)))
                    .rounded_full()
                    .bg(theme.surface_raised)
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .w(relative(0.35))
                            .rounded_full()
                            .bg(bar)
                            .with_animation(child_id(&id, "slide"), repeat(1.8), move |bar, t| {
                                if reduce {
                                    bar.opacity(motion::opacity_keyframes(
                                        &[0.4, 1., 0.4],
                                        t,
                                        Easing::CubicBezier(0.4, 0., 0.2, 1.),
                                    ))
                                } else {
                                    let left =
                                        motion::keyframes(&[-0.35, 1.], t, Easing::CubicBezier(0.4, 0., 0.2, 1.));
                                    bar.left(relative(left))
                                }
                            }),
                    )
                    .into_any_element()
            }
            LoaderVariant::Rings => div()
                .relative()
                .size(size)
                .flex()
                .items_center()
                .justify_center()
                .children((0..2).map(|i| {
                    let delay = i as f32 * 0.9;
                    div()
                        .absolute()
                        .rounded_full()
                        .border_1()
                        .border_color(current)
                        .with_animation(child_id(&id, ["ring-0", "ring-1"][i]), repeat(2.2), move |ring, t| {
                            let t = delayed(t, 2.2, delay);
                            let (scale, opacity) = if reduce {
                                (1., motion::opacity_keyframes(&[0.2, 0.6, 0.2], t, Easing::EASE_OUT))
                            } else {
                                (
                                    motion::keyframes(&[0.6, 1.15], t, Easing::EASE_OUT),
                                    motion::opacity_keyframes(&[0.8, 0.], t, Easing::EASE_OUT),
                                )
                            };
                            let inset = size * (1. - scale) / 2.;
                            ring.left(inset).top(inset).size(size * scale).opacity(opacity)
                        })
                }))
                .child(div().size((size * 0.2).max(px(4.))).rounded_full().bg(current))
                .into_any_element(),
        };

        let mut root = div()
            .id(self.id)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .text_color(theme.text_primary);
        root.style().refine(&self.style);
        root.child(mark)
    }
}
