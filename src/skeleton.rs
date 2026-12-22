// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Skeleton (<https://easyui.site/components/skeleton>).
//!
//! ## Differences from EasyUI
//!
//! - Its size and shape are set with the `Styled` methods of [`Skeleton`] (`h_4()`, `rounded_full()` and so on), in
//!   place of EasyUI's `className`.
//! - The band of light (a gradient of 3 colors: transparent, white and transparent) is drawn with `canvas` in two
//!   halves, left and right, as GPUI's gradients have 2 colors. To show it only inside the rounded corners, each half
//!   is painted as a rounded rectangle and cut at the middle of the band.
//! - The blur of the content of [`SkeletonReveal`] as it appears (from `blur(4px)`) is not drawn. Only its opacity and
//!   its vertical motion are.

use gpui::{
    AbsoluteLength, AnimationExt, AnyElement, App, Bounds, ContentMask, Corners, Div, ElementId, Hsla, IntoElement,
    ParentElement, RenderOnce, StyleRefinement, Styled, Window, canvas, div, fill, linear_color_stop, linear_gradient,
    point, prelude::*, px, relative, rgb,
};
use std::sync::Arc;

use crate::motion::{self, Easing, Tween};
use crate::pressable::child_id;
use crate::tailwind::{NEUTRAL_200, NEUTRAL_800, WHITE};
use crate::theme::ActiveTheme;

/// A quiet block with a slow light sweep, sized and shaped with its `Styled` methods.
///
/// ```no_run
/// use egpui::Skeleton;
/// use gpui::Styled as _;
/// # fn view() -> impl gpui::IntoElement {
/// Skeleton::new("title").h_4().w_2_3()
/// # }
/// ```
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    base: Div,
}

impl Skeleton {
    /// A block with no size yet, its corners rounded as `rounded-md`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            base: div(),
        }
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

/// The sweep's cycle: 1.6s across with `easeInOut`, then 0.2s waiting (`repeatDelay`).
const SWEEP: f32 = 1.6;
const SWEEP_PAUSE: f32 = 0.2;

/// Where the sweep is `delta` of the way through its cycle, from -1 (a width to the left) to 1 (a width to the right).
fn sweep_offset(delta: f32) -> f32 {
    let seconds = delta * (SWEEP + SWEEP_PAUSE);
    let progress = if seconds < SWEEP {
        Easing::CubicBezier(0.42, 0., 0.58, 1.).apply(seconds / SWEEP)
    } else {
        1.
    };
    -1. + 2. * progress
}

/// Paints the sweep over `bounds`, whose corners are `radii`: transparent, `light` at its middle, transparent.
fn paint_sweep(
    window: &mut Window,
    bounds: Bounds<gpui::Pixels>,
    radii: Corners<AbsoluteLength>,
    offset: f32,
    light: Hsla,
) {
    let radii = radii
        .to_pixels(window.rem_size())
        .clamp_radii_for_quad_size(bounds.size);
    let width = bounds.size.width;
    let clear = light.opacity(0.);
    let middle = bounds.left() + width * (offset + 0.5);
    let halves = [
        (
            bounds.left() + width * offset,
            middle,
            (clear, offset),
            (light, offset + 0.5),
        ),
        (
            middle,
            bounds.left() + width * (offset + 1.),
            (light, offset + 0.5),
            (clear, offset + 1.),
        ),
    ];
    for (from, to, (from_color, from_at), (to_color, to_at)) in halves {
        let from = from.max(bounds.left());
        let to = to.min(bounds.right());
        if to <= from {
            continue;
        }
        let mask = Bounds::from_corners(point(from, bounds.top()), point(to, bounds.bottom()));
        window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
            window.paint_quad(
                fill(
                    bounds,
                    linear_gradient(
                        90.,
                        linear_color_stop(from_color, from_at),
                        linear_color_stop(to_color, to_at),
                    ),
                )
                .corner_radii(radii),
            );
        });
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.is_dark();
        let mut base = self.base;
        let style = base.style();
        let default_radius: AbsoluteLength = theme.rounded_md().into();
        let set = &style.corner_radii;
        let radii = Corners {
            top_left: set.top_left.unwrap_or(default_radius),
            top_right: set.top_right.unwrap_or(default_radius),
            bottom_right: set.bottom_right.unwrap_or(default_radius),
            bottom_left: set.bottom_left.unwrap_or(default_radius),
        };
        if style.background.is_none() {
            let ground: Hsla = rgb(if dark { NEUTRAL_800 } else { NEUTRAL_200 }).into();
            style.background = Some(ground.opacity(0.7).into());
        }
        style.corner_radii.top_left = Some(radii.top_left);
        style.corner_radii.top_right = Some(radii.top_right);
        style.corner_radii.bottom_right = Some(radii.bottom_right);
        style.corner_radii.bottom_left = Some(radii.bottom_left);
        let light: Hsla = rgb(WHITE).into();
        let light = light.opacity(if dark { 0.07 } else { 0.65 });

        base.id(self.id.clone()).relative().with_animation(
            child_id(&self.id, "sweep"),
            Tween::new(SWEEP + SWEEP_PAUSE, Easing::Linear).animation().repeat(),
            move |block, delta| {
                let offset = sweep_offset(delta);
                block.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| paint_sweep(window, bounds, radii, offset, light),
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
            },
        )
    }
}

/// EasyUI's widths for the lines of a [`SkeletonText`], repeated; the last line of several is 62%.
const WIDTHS: [f32; 4] = [1., 0.94, 0.98, 0.88];

fn line_width(line: usize, lines: usize) -> f32 {
    if line + 1 == lines && lines > 1 {
        0.62
    } else {
        WIDTHS[line % WIDTHS.len()]
    }
}

/// Lines of placeholder text: 14px bars of uneven widths, the last one shorter.
#[derive(IntoElement)]
pub struct SkeletonText {
    id: ElementId,
    lines: usize,
}

impl SkeletonText {
    /// Three lines.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            lines: 3,
        }
    }

    /// How many lines.
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines;
        self
    }
}

impl RenderOnce for SkeletonText {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let lines = self.lines;
        div().flex().flex_col().gap_2p5().children((0..lines).map(|line| {
            Skeleton::new(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                line.to_string().into(),
            ))
            .h_3p5()
            .w(relative(line_width(line, lines)))
        }))
    }
}

/// A round placeholder for an avatar.
#[derive(IntoElement)]
pub struct SkeletonAvatar {
    id: ElementId,
    size: f32,
}

impl SkeletonAvatar {
    /// A 40px circle.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: 40.,
        }
    }

    /// The diameter in px.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for SkeletonAvatar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        Skeleton::new(self.id).flex_none().rounded_full().size(px(self.size))
    }
}

/// Shows a skeleton while loading, then swaps in the content, which fades and rises into place.
///
/// ```no_run
/// use egpui::{SkeletonReveal, SkeletonText};
/// use gpui::ParentElement as _;
/// # fn view(loading: bool) -> impl gpui::IntoElement {
/// SkeletonReveal::new("profile")
///     .loading(loading)
///     .skeleton(SkeletonText::new("lines").lines(2))
///     .child("Loaded")
/// # }
/// ```
#[derive(IntoElement)]
pub struct SkeletonReveal {
    id: ElementId,
    loading: bool,
    skeleton: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl SkeletonReveal {
    /// Showing its content.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            loading: false,
            skeleton: None,
            children: Vec::new(),
        }
    }

    /// Shows the skeleton in place of the content.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// What to show while loading; make it about the content's size, so nothing jumps.
    pub fn skeleton(mut self, skeleton: impl IntoElement) -> Self {
        self.skeleton = Some(skeleton.into_any_element());
        self
    }
}

impl ParentElement for SkeletonReveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Which of the two is on screen, and how many times it has switched.
struct Shown {
    loading: bool,
    switches: usize,
}

impl RenderOnce for SkeletonReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let loading = self.loading;
        let state = window.use_keyed_state(child_id(&id, "shown"), cx, |_, _| Shown { loading, switches: 0 });
        let fade = Tween::ease_in_out(0.12);
        let rise = Tween::new(0.3, Easing::CubicBezier(0.32, 0.72, 0., 1.));
        let key = |switches: usize| ElementId::NamedChild(Arc::new(child_id(&id, "swap")), switches.to_string().into());

        // `AnimatePresence mode="wait"`: the skeleton fades out before the content enters; the content has no exit, so
        // it goes at once.
        let (mut shown, mut switches) = {
            let state = state.read(cx);
            (state.loading, state.switches)
        };
        if shown != loading {
            let gone = if shown {
                motion::animate(window, cx, key(switches), 0., fade) <= 0.
            } else {
                true
            };
            if gone {
                shown = loading;
                switches += 1;
                state.update(cx, |state, _| {
                    state.loading = shown;
                    state.switches = switches;
                });
            }
        }
        let leaving = shown != loading;
        let (progress, y) = if shown {
            // `initial={false}`: what shows first does not enter.
            let progress = if leaving {
                motion::animate(window, cx, key(switches), 0., fade)
            } else if switches == 0 {
                motion::animate(window, cx, key(switches), 1., fade)
            } else {
                motion::animate_from(window, cx, key(switches), 0., 1., fade)
            };
            (progress, 0.)
        } else {
            let progress = if switches == 0 {
                1.
            } else {
                motion::animate_from(window, cx, key(switches), 0., 1., rise)
            };
            (progress, motion::lerp(6., 0., progress))
        };

        let shown_element = if shown {
            div().children(self.skeleton)
        } else {
            div().children(self.children)
        };
        div().child(shown_element.relative().top(px(y)).opacity(progress.clamp(0., 1.)))
    }
}

#[cfg(test)]
mod tests {
    use super::{line_width, sweep_offset};

    #[test]
    fn the_sweep_crosses_then_waits() {
        assert_eq!(sweep_offset(0.), -1.);
        assert!((sweep_offset(0.8 / 1.8)).abs() < 1e-4);
        assert_eq!(sweep_offset(1.7 / 1.8), 1.);
    }

    #[test]
    fn the_last_of_several_lines_is_shorter() {
        assert_eq!(line_width(0, 3), 1.);
        assert_eq!(line_width(1, 3), 0.94);
        assert_eq!(line_width(2, 3), 0.62);
        assert_eq!(line_width(0, 1), 1.);
        assert_eq!(line_width(5, 7), 0.94);
    }
}
