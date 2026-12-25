// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Small Floating Dock (<https://easyui.site/components/small-floating-dock>).
//!
//! ## Differences from EasyUI
//!
//! - `fixed z-50` is done by drawing a layer of the window's size from the window's top left (`anchored`), after the
//!   other elements (`deferred`). So Tab also reaches it after the other elements of the page.
//! - A div cannot be scaled (`scale`), so the `scale` of the whole (0.92, 0.95 and 1) is drawn by multiplying the sizes
//!   of the padding, the buttons, the icons and the text, and shifting the position so that the center does not move.
//!   The `whileHover` (`scale: 1.12`) and `whileTap` (`scale: 0.95`) of a button are drawn by changing the size of the
//!   button inside its place, which keeps its size. The `scale` of the tooltip and the `scale` of the count badge are
//!   done the same way.
//! - `hideOnScroll` reads how far the scrolled element passed to [`SmallFloatingDock::hide_on_scroll`] is scrolled, in
//!   place of the page's scrolling.
//! - An item's `icon` (ReactNode) is taken as an [`IconName`] and painted in the color of the button's text.
//! - `backdrop-blur-xl` and `aria-*` are left out.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, ScrollHandle, SharedString, Styled,
    Window, anchored, deferred, div, point, prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Tween};
use crate::nav_layout::{key, key_n};
use crate::pointer::{Hover, Pointer};
use crate::tailwind::TailwindShadow;
use crate::tailwind::{ROSE_500, WHITE};
use crate::theme::ActiveTheme;

/// Where a [`SmallFloatingDock`] sits in its parent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SmallFloatingDockPosition {
    /// 24px from the bottom and the right.
    #[default]
    BottomRight,
    /// 24px from the bottom, centered.
    BottomCenter,
    /// 24px from the bottom and the left.
    BottomLeft,
}

/// The size of a [`SmallFloatingDock`]'s buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SmallFloatingDockSize {
    /// 32px buttons.
    Sm,
    /// 40px buttons.
    #[default]
    Md,
    /// 48px buttons.
    Lg,
}

/// How a [`SmallFloatingDock`] shows its items' labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SmallFloatingDockVariant {
    /// Icons, with the label in a tooltip over the hovered one.
    #[default]
    IconOnly,
    /// Icons with their labels after them.
    IconLabel,
}

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// An action of a [`SmallFloatingDock`].
pub struct SmallFloatingDockItem {
    id: SharedString,
    icon: IconName,
    label: SharedString,
    action: Option<ActionHandler>,
    badge: Option<u32>,
    disabled: bool,
}

impl SmallFloatingDockItem {
    /// An action named `id` among the others, drawn as `icon` and labelled `label`.
    pub fn new(id: impl Into<SharedString>, icon: IconName, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            action: None,
            badge: None,
            disabled: false,
        }
    }

    /// Runs `handler` when the action is clicked.
    pub fn action(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some(Rc::new(handler));
        self
    }

    /// A count in a red tag on the button (none when 0; "99+" past 99).
    pub fn badge(mut self, badge: u32) -> Self {
        self.badge = Some(badge);
        self
    }

    /// Dims the action and stops it from being clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A small capsule of round action buttons floating at the bottom of the window, that grows a little when hovered.
///
/// ```no_run
/// use egpui::{IconName, SmallFloatingDock, SmallFloatingDockItem, SmallFloatingDockPosition};
/// use gpui::{ParentElement, Styled};
/// # fn view() -> impl gpui::IntoElement {
/// gpui::div().child(
///     SmallFloatingDock::new("actions")
///         .position(SmallFloatingDockPosition::BottomCenter)
///         .items([
///             SmallFloatingDockItem::new("ai", IconName::Sparkles, "AI Pilot"),
///             SmallFloatingDockItem::new("security", IconName::ShieldCheck, "Security").badge(4),
///         ]),
/// )
/// # }
/// ```
#[derive(IntoElement)]
pub struct SmallFloatingDock {
    id: ElementId,
    items: Vec<SmallFloatingDockItem>,
    position: SmallFloatingDockPosition,
    size: SmallFloatingDockSize,
    hide_on_scroll: Option<ScrollHandle>,
    variant: SmallFloatingDockVariant,
    active_id: Option<SharedString>,
}

impl SmallFloatingDock {
    /// An empty dock at the bottom right. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            position: SmallFloatingDockPosition::default(),
            size: SmallFloatingDockSize::default(),
            hide_on_scroll: None,
            variant: SmallFloatingDockVariant::default(),
            active_id: None,
        }
    }

    /// The actions: the first five are shown.
    pub fn items(mut self, items: impl IntoIterator<Item = SmallFloatingDockItem>) -> Self {
        self.items = items.into_iter().take(5).collect();
        self
    }

    /// Where the dock sits in its parent.
    pub fn position(mut self, position: SmallFloatingDockPosition) -> Self {
        self.position = position;
        self
    }

    /// The size of the buttons.
    pub fn size(mut self, size: SmallFloatingDockSize) -> Self {
        self.size = size;
        self
    }

    /// Hides the dock while `scroll` scrolls down past 60px, and shows it again when it scrolls up.
    pub fn hide_on_scroll(mut self, scroll: ScrollHandle) -> Self {
        self.hide_on_scroll = Some(scroll);
        self
    }

    /// How the labels are shown.
    pub fn variant(mut self, variant: SmallFloatingDockVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The action marked active, in white.
    pub fn active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.active_id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct State {
    hovered: bool,
    tooltip: Option<usize>,
    /// The button that had the focus in the last frame, for `onFocus` and `onBlur`.
    focused: Option<usize>,
    hidden: bool,
    last_scroll: Option<f32>,
}

/// Padding (and gap), the button's side, and the text size of a size.
fn metrics(size: SmallFloatingDockSize) -> (f32, f32, f32) {
    match size {
        SmallFloatingDockSize::Sm => (6., 32., 12.),
        SmallFloatingDockSize::Md => (8., 40., 14.),
        SmallFloatingDockSize::Lg => (10., 48., 16.),
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl RenderOnce for SmallFloatingDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id;
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State::default());

        // `window.scrollY` changes only on a scroll, so a frame drawn for something else changes nothing.
        if let Some(scroll) = &self.hide_on_scroll {
            let y = -f32::from(scroll.offset().y);
            state.update(cx, |state, _| {
                let last = state.last_scroll.unwrap_or(y);
                if y != last {
                    state.hidden = y > last && y > 60.;
                }
                state.last_scroll = Some(y);
            });
        }
        // Each `<button>` is a tab stop unless disabled. `onFocus` shows its tooltip, `onBlur` hides it.
        let focus: Vec<_> = (0..self.items.len())
            .map(|index| keyed_focus(window, cx, key_n(&id, "focus", index), true))
            .collect();
        let focused = focus.iter().position(|focus| focus.is_focused(window));
        state.update(cx, |state, cx| {
            if state.focused != focused {
                if focused.is_some() || state.focused.is_some() {
                    state.tooltip = focused;
                }
                state.focused = focused;
                cx.notify();
            }
        });
        let (hovered, tooltip, visible) = {
            let state = state.read(cx);
            (state.hovered, state.tooltip, !state.hidden)
        };

        let shown = motion::presence(window, cx, key(&id, "presence"), visible, Spring::SMOOTH);
        let Some(shown) = shown else {
            return div().into_any_element();
        };
        let scale = motion::animate_from(
            window,
            cx,
            key(&id, "scale"),
            0.92,
            if !visible {
                0.92
            } else if hovered {
                1.
            } else {
                0.95
            },
            Spring::SMOOTH,
        );

        let (padding, side, text) = metrics(self.size);
        let count = self.items.len() as f32;
        let natural_height = side + 2. * padding + 2.;
        let natural_width = count * side + (count - 1.).max(0.) * padding + 2. * padding + 2.;
        // The edges move in by half of what the scale takes away, as a scale about the center.
        let bottom = 24. + natural_height * (1. - scale) / 2. - 20. * (1. - shown);
        let side_offset = 24. + natural_width * (1. - scale) / 2.;

        let mut nav = div()
            .id(key(&id, "nav"))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(padding * scale))
            .p(px(padding * scale))
            .rounded_full()
            .bg(theme.surface.alpha(0.9))
            .border_1()
            .border_color(theme.border)
            .shadow(vec![crate::theme::shadow(0., 12., 40., 0., gpui::black().alpha(0.6))])
            .opacity(shown.clamp(0., 1.))
            .on_hover({
                let state = state.clone();
                move |hovered, _, cx| {
                    state.update(cx, |state, cx| {
                        state.hovered = *hovered;
                        if !hovered {
                            state.tooltip = None;
                        }
                        cx.notify();
                    })
                }
            });

        for (index, item) in self.items.into_iter().enumerate() {
            let active = self.active_id.as_ref() == Some(&item.id);
            let hover = Hover::colors(window, cx, key_n(&id, "hover", index));
            let press = Pointer::new(window, cx, key_n(&id, "press", index));
            let lifted = hover.hovered && !item.disabled;
            let button_scale = motion::animate(
                window,
                cx,
                key_n(&id, "button-scale", index),
                if press.pressed && !item.disabled {
                    0.95
                } else if lifted {
                    1.12
                } else {
                    1.
                },
                Spring::SNAPPY,
            );
            let lift = motion::animate(
                window,
                cx,
                key_n(&id, "button-y", index),
                if lifted { -2. } else { 0. },
                Spring::SNAPPY,
            );

            let slot = side * scale;
            let inner = slot * button_scale;
            let inset = (slot - inner) / 2.;
            let total = scale * button_scale;
            let (bg, color) = if active {
                (hsla(0xfafafa), hsla(0x050505))
            } else {
                (
                    hover.mix(theme.surface_raised, theme.surface),
                    hover.mix(theme.text_secondary, theme.text_primary),
                )
            };

            let badge = item.badge.filter(|badge| *badge > 0).map(|badge| {
                let pop = motion::animate_from(window, cx, key_n(&id, "badge", index), 0., 1., Spring::FRAMER_SCALE);
                let s = total * pop;
                let height = 16. * s;
                div()
                    .absolute()
                    .top(px(-4. * total + (16. * total - height) / 2.))
                    .right(px(-4. * total + (16. * total - height) / 2.))
                    .h(px(height))
                    .min_w(px(height))
                    .px(px(4. * s))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(hsla(ROSE_500))
                    .text_color(hsla(WHITE))
                    .font_family(theme.font_mono.clone())
                    .text_size(px(9. * s))
                    .font_weight(FontWeight::BOLD)
                    .border_2()
                    .border_color(hsla(0x0e0e0e))
                    .child(if badge > 99 {
                        "99+".to_owned()
                    } else {
                        badge.to_string()
                    })
            });

            let mut button = div()
                .absolute()
                .left(px(inset))
                .top(px(inset + lift * scale))
                .size(px(inner))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(bg)
                .text_color(color)
                .text_size(px(text * total))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .size(px(16. * total))
                        .items_center()
                        .justify_center()
                        .child(Icon::new(item.icon).size(px(16. * total)).color(color)),
                )
                .when(self.variant == SmallFloatingDockVariant::IconLabel, |button| {
                    button.child(
                        div()
                            .ml(px(8. * total))
                            .pr(px(4. * total))
                            .text_size(px(12. * total))
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap()
                            .child(item.label.clone()),
                    )
                })
                .children(badge);
            // The buttons that are not active have a border, which the ring goes outside.
            let border = if active { 0. } else { 1. };
            button = if active {
                button.font_weight(FontWeight::SEMIBOLD).tw_shadow_xs()
            } else {
                button.border_1().border_color(theme.border)
            };
            if item.disabled {
                button = button.opacity(0.4);
            }
            // `focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white`
            if !item.disabled && focus::is_focus_visible(&focus[index], window, cx) {
                button = button.child(focus::outline_with_border(px(9999.), border, 2., 0., gpui::white()));
            }

            let tooltip = (self.variant == SmallFloatingDockVariant::IconOnly && tooltip == Some(index)).then(|| {
                let t = motion::animate_from(
                    window,
                    cx,
                    key_n(&id, "tooltip", index),
                    0.,
                    1.,
                    Tween::ease_in_out(0.15),
                );
                let s = scale * motion::lerp(0.9, 1., t);
                // `left-1/2 -translate-x-1/2` with no `top`: centered on the button, then moved up by `y`.
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .relative()
                            .top(px(motion::lerp(6., -36., t) * scale))
                            .flex_none()
                            .whitespace_nowrap()
                            .px(px(8. * s))
                            .py(px(4. * s))
                            .rounded(theme.rounded_md() * s)
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .text_size(px(10. * s))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_primary)
                            .tw_shadow_md()
                            .opacity(t)
                            .child(item.label.clone()),
                    )
            });

            let on_hover = hover.listener();
            let tooltip_state = state.clone();
            let action = item.action.clone();
            let disabled = item.disabled;
            let slot_element = press
                .track_press(div().id(key_n(&id, "item", index)))
                .relative()
                .flex_none()
                .size(px(slot))
                .when(disabled, |slot| slot.cursor_not_allowed())
                .when(!disabled, |slot| slot.track_focus(&focus[index]).cursor_pointer())
                .on_hover(move |hovered, window, cx| {
                    on_hover(hovered, window, cx);
                    tooltip_state.update(cx, |state, cx| {
                        state.tooltip = hovered.then_some(index);
                        cx.notify();
                    });
                })
                .on_click(move |_, window, cx| {
                    if let (false, Some(action)) = (disabled, &action) {
                        action(window, cx);
                    }
                })
                .child(button)
                .children(tooltip);
            nav = nav.child(slot_element);
        }

        let row = div().absolute().bottom(px(bottom)).flex();
        let row = match self.position {
            SmallFloatingDockPosition::BottomRight => row.right(px(side_offset)),
            SmallFloatingDockPosition::BottomLeft => row.left(px(side_offset)),
            SmallFloatingDockPosition::BottomCenter => row.left_0().w_full().justify_center(),
        }
        .child(nav);
        // `fixed z-50`: a layer as large as the window, from its top left corner, drawn over everything else.
        let viewport = window.viewport_size();
        deferred(
            anchored()
                .position(point(px(0.), px(0.)))
                .child(div().w(viewport.width).h(viewport.height).child(row)),
        )
        .with_priority(50)
        .into_any_element()
    }
}
