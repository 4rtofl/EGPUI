// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's VelocityToast (<https://easyui.site/components/velocity-toast>): a toast that comes in from further out and
//! settles, with a bar that shrinks to its closing a little faster toward the end; the pointer over it stops the bar.
//!
//! # Differences from EasyUI
//!
//! - The toast's `scale` (0.94 when it enters, 0.96 when it leaves) is not drawn: GPUI cannot scale a `div` and its
//!   text. It still fades and moves 22px in and 12px out on `springSnappy`.
//! - `role="status"` and `aria-live` are not set: EGPUI fills no accessibility tree.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, Refineable, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px, relative, rgb,
};

use crate::focus::{is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring};
use crate::overlay::{Countdown, EdgeAlign, Ring, child_id, edge_layer, focus_rings};
use crate::tailwind::TailwindText;
use crate::tailwind::{AMBER_400, BREAKPOINT_SM, EMERALD_400, ROSE_400, SKY_400};
use crate::theme::{ActiveTheme, Theme};
use crate::truncate::TruncatedText;

/// The tone of a [`VelocityToast`]: the icon at its left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum VelocityToastVariant {
    /// A gray "i".
    #[default]
    Default,
    /// A green check.
    Success,
    /// An amber triangle.
    Warning,
    /// A rose circle.
    Error,
    /// A sky-blue "i".
    Info,
}

/// Where in the window a [`VelocityToast`] shows, 20px from the edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum VelocityToastPosition {
    /// At the top left.
    TopLeft,
    /// At the middle of the top.
    TopCenter,
    /// At the top right.
    TopRight,
    /// At the bottom left.
    BottomLeft,
    /// At the middle of the bottom.
    #[default]
    BottomCenter,
    /// At the bottom right.
    BottomRight,
}

impl VelocityToastPosition {
    fn top(self) -> bool {
        matches!(
            self,
            VelocityToastPosition::TopLeft | VelocityToastPosition::TopCenter | VelocityToastPosition::TopRight
        )
    }

    fn align(self) -> EdgeAlign {
        match self {
            VelocityToastPosition::TopLeft | VelocityToastPosition::BottomLeft => EdgeAlign::Start,
            VelocityToastPosition::TopCenter | VelocityToastPosition::BottomCenter => EdgeAlign::Center,
            VelocityToastPosition::TopRight | VelocityToastPosition::BottomRight => EdgeAlign::End,
        }
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A toast that closes by itself. See the [module](self).
///
/// ```no_run
/// use egpui::VelocityToast;
/// # fn view(open: bool) -> impl gpui::IntoElement {
/// VelocityToast::new("uploaded", "File uploaded")
///     .open(open)
///     .description("ready to share")
///     .on_dismiss(|_, _| { /* set open to false */ })
/// # }
/// ```
#[derive(IntoElement)]
pub struct VelocityToast {
    id: ElementId,
    open: bool,
    on_dismiss: Option<Handler>,
    title: SharedString,
    description: Option<SharedString>,
    duration: Duration,
    variant: VelocityToastVariant,
    position: VelocityToastPosition,
    show_progress: bool,
    icon: Option<AnyElement>,
    style: StyleRefinement,
}

impl VelocityToast {
    /// A closed toast saying `title`. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_dismiss: None,
            title: title.into(),
            description: None,
            duration: Duration::from_millis(4000),
            variant: VelocityToastVariant::default(),
            position: VelocityToastPosition::default(),
            show_progress: true,
            icon: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the toast is shown. Turning it on again shows it anew.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs `handler` when the toast closes: its time ran out, or it was closed.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// The smaller text under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// How long the toast stays before it closes (4 seconds). It closes by itself only with
    /// [`VelocityToast::show_progress`].
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// The tone of the icon.
    pub fn variant(mut self, variant: VelocityToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Where in the window the toast shows.
    pub fn position(mut self, position: VelocityToastPosition) -> Self {
        self.position = position;
        self
    }

    /// Whether the bar is drawn along the bottom (`true` by default). Without it the toast stays until closed, as in
    /// EasyUI.
    pub fn show_progress(mut self, show: bool) -> Self {
        self.show_progress = show;
        self
    }

    /// An icon in place of the variant's.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

impl Styled for VelocityToast {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct ToastState {
    open: bool,
    visible: bool,
    countdown: Countdown,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn variant_icon(variant: VelocityToastVariant, theme: &Theme) -> Icon {
    let (name, color) = match variant {
        VelocityToastVariant::Success => (IconName::Check, hex(EMERALD_400)),
        VelocityToastVariant::Warning => (IconName::TriangleAlert, hex(AMBER_400)),
        VelocityToastVariant::Error => (IconName::CircleAlert, hex(ROSE_400)),
        VelocityToastVariant::Info => (IconName::Info, hex(SKY_400)),
        VelocityToastVariant::Default => (IconName::Info, theme.text_secondary),
    };
    Icon::new(name).color(color)
}

/// The bar's length for the fraction of the time left: a little under it, so that the last of it goes faster.
fn bar_length(left: f32) -> f32 {
    left.max(0.).powf(1.05)
}

impl RenderOnce for VelocityToast {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let duration = self.duration;
        let state = window.use_keyed_state(child_id(&id, "state"), cx, |_, _| ToastState {
            open: false,
            visible: false,
            countdown: Countdown::new(duration),
        });
        state.update(cx, |state, _| {
            if state.open != self.open {
                state.open = self.open;
                state.visible = self.open;
                if self.open {
                    state.countdown = Countdown::new(duration);
                }
            }
        });

        let on_dismiss = self.on_dismiss.clone();
        let dismiss: Handler = {
            let state = state.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.visible = false;
                    cx.notify();
                });
                if let Some(on_dismiss) = &on_dismiss {
                    on_dismiss(window, cx);
                }
            })
        };

        let (visible, left, paused) = {
            let state = state.read(cx);
            (state.visible, state.countdown.left(), state.countdown.paused())
        };
        if visible && self.show_progress {
            if left.is_zero() {
                let dismiss = dismiss.clone();
                window.defer(cx, move |window, cx| dismiss(window, cx));
            } else if !paused {
                window.request_animation_frame();
            }
        }

        let top = self.position.top();
        let Some(presence) = motion::presence(window, cx, child_id(&id, "presence"), visible, Spring::SNAPPY) else {
            return div().absolute().into_any_element();
        };
        // It enters from further out than it leaves to, for a higher speed coming in.
        let travel = if visible { 22. } else { 12. };
        let y = (1. - presence) * if top { -travel } else { travel };

        let theme = cx.theme().clone();
        let sm = window.viewport_size().width >= BREAKPOINT_SM;
        let fraction = if duration.is_zero() {
            0.
        } else {
            left.as_secs_f32() / duration.as_secs_f32()
        };

        let icon = match self.icon {
            Some(icon) => icon,
            None => variant_icon(self.variant, &theme).into_any_element(),
        };

        let close_group = "velocity-toast-close";
        let close_focus = keyed_focus(window, cx, child_id(&id, "close-focus"), true);
        let close = div()
            .id(child_id(&id, "close"))
            .track_focus(&close_focus)
            .group(close_group)
            .flex_none()
            .p_1()
            .rounded(theme.rounded_md())
            .cursor_pointer()
            .hover(|style| style.bg(theme.surface_raised))
            .on_click({
                let dismiss = dismiss.clone();
                move |_, window, cx| dismiss(window, cx)
            })
            .child(
                Icon::new(IconName::X)
                    .size(px(14.))
                    .color(theme.text_subtle)
                    .group_hover_color(close_group, theme.text_primary),
            )
            // `focus-ring`
            .children(focus_rings(
                is_focus_visible(&close_focus, window, cx),
                theme.rounded_md(),
                0.,
                &[Ring::focus_ring(&theme)],
            ));

        let text = div()
            .flex_1()
            .min_w_0()
            .pr_1()
            .child(
                div()
                    .tw_text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .truncate()
                    .child(TruncatedText::new(self.title)),
            )
            .children(self.description.map(|description| {
                div()
                    .mt_0p5()
                    .text_size(px(11.))
                    .line_height(relative(1.5))
                    .text_color(theme.text_secondary)
                    .truncate()
                    .child(TruncatedText::new(description))
            }));

        let row = div()
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .size_8()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme.rounded_lg())
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .child(icon),
            )
            .child(text)
            .child(close);

        let bar = self.show_progress.then(|| {
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(2.))
                .overflow_hidden()
                .bg(theme.border)
                .child(div().h_full().w(relative(bar_length(fraction))).bg(theme.text_primary))
        });

        let mut toast = div()
            .id(child_id(&id, "toast"))
            .relative()
            .top(px(y))
            .opacity(presence.clamp(0., 1.))
            .overflow_hidden()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .text_color(theme.text_primary)
            .shadow(theme.shadow_elevated.clone())
            .map(|toast| {
                if sm {
                    toast.p_4().min_w(px(340.))
                } else {
                    toast.p(px(14.)).min_w(px(280.))
                }
            })
            .max_w(px(448.))
            .font_family(theme.font_sans.clone())
            .on_hover(move |hovered, _, cx| {
                state.update(cx, |state, cx| {
                    state.countdown.set_paused(*hovered);
                    cx.notify();
                })
            })
            .child(row)
            .children(bar);
        toast.style().refine(&self.style);

        div()
            .absolute()
            .child(edge_layer(window, top, self.position.align(), toast))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::bar_length;

    // The bar is to run a little behind the time left, and to end with it.
    #[test]
    fn bar_runs_behind_the_time_left_and_ends_with_it() {
        assert_eq!(bar_length(1.), 1.);
        assert_eq!(bar_length(0.), 0.);
        assert!(bar_length(0.1) < 0.1);
    }
}
