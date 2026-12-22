// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Floating Action Dock (<https://easyui.site/components/floating-action-dock>).
//!
//! ## Differences from EasyUI
//!
//! - The bar's background is 90% opaque, and the shadow shows through from under it and darkens it a little. This is
//!   because GPUI's `BoxShadow` is drawn under the element too, while CSS's `box-shadow` is drawn only outside the
//!   element.
//! - `whileTap` (`scale: 0.88`), which shrinks a button when it is pressed, is drawn by shrinking the button and its
//!   icon inside the button's place, whose size is kept. The tooltip and the dot in the button do not shrink.
//! - An item's `icon` (a ReactNode) takes an [`IconName`], and is repainted on hover to match the text color.
//! - There is no `backdrop-blur-md` or `aria-label`. An item's `badge` is not offered, since EasyUI does not draw it
//!   either.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, IntoElement, MouseMoveEvent, ParentElement, Pixels, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{slot_probe, use_slots};
use crate::motion::{self, Spring};
use crate::nav_layout::{key, key_n};
use crate::pointer::{Hover, Pointer};
use crate::tailwind::TailwindShadow;
use crate::theme::ActiveTheme;

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// An icon of a [`FloatingActionDock`].
pub struct DockItem {
    id: SharedString,
    label: SharedString,
    icon: IconName,
    on_click: Option<ClickHandler>,
}

impl DockItem {
    /// An icon named `id` among the others, with `label` in its tooltip.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            on_click: None,
        }
    }

    /// Runs `handler` when the icon is clicked.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A dock of icons that grow as the pointer nears them, as macOS's.
///
/// ```no_run
/// use egpui::{DockItem, FloatingActionDock, IconName};
/// # fn view() -> impl gpui::IntoElement {
/// FloatingActionDock::new("dock")
///     .items([
///         DockItem::new("code", "VS Code", IconName::Code),
///         DockItem::new("terminal", "Terminal", IconName::Terminal),
///     ])
///     .active_id("code")
/// # }
/// ```
#[derive(IntoElement)]
pub struct FloatingActionDock {
    id: ElementId,
    items: Vec<DockItem>,
    active_id: Option<SharedString>,
}

impl FloatingActionDock {
    /// An empty dock. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            active_id: None,
        }
    }

    /// The icons.
    pub fn items(mut self, items: impl IntoIterator<Item = DockItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The icon marked active, with a dot under it.
    pub fn active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.active_id = Some(id.into());
        self
    }
}

/// The width an icon wants when the pointer is `distance` from its center: 56px over it, 40px from 120px away.
fn width_for(distance: Option<f32>) -> f32 {
    let distance = distance.map_or(120., |distance| distance.abs().min(120.));
    motion::lerp(56., 40., distance / 120.)
}

const WIDTH_SPRING: Spring = Spring::new(180., 14., 0.1);

impl RenderOnce for FloatingActionDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id;
        let mouse_x = window.use_keyed_state(key(&id, "mouse-x"), cx, |_, _| None::<Pixels>);
        let measured = use_slots(window, cx, key(&id, "bounds"));
        let pointer = *mouse_x.read(cx);
        let hovered_bg = rgb(0x171717);

        let mut dock = div()
            .id(key(&id, "dock"))
            .flex()
            .items_end()
            .gap_2p5()
            .px_3()
            .py_2p5()
            .rounded(theme.rounded_2xl())
            .bg(theme.surface.alpha(0.9))
            .border_1()
            .border_color(theme.border)
            .shadow(vec![crate::theme::shadow(0., 12., 32., 0., gpui::black().alpha(0.5))])
            .on_mouse_move({
                let mouse_x = mouse_x.clone();
                move |event: &MouseMoveEvent, _, cx| {
                    mouse_x.update(cx, |x, cx| {
                        *x = Some(event.position.x);
                        cx.notify();
                    })
                }
            })
            .on_hover({
                let mouse_x = mouse_x.clone();
                move |hovered, _, cx| {
                    if !hovered {
                        mouse_x.update(cx, |x, cx| {
                            *x = None;
                            cx.notify();
                        })
                    }
                }
            });

        for (index, item) in self.items.into_iter().enumerate() {
            let active = self.active_id.as_ref() == Some(&item.id);
            let bounds = measured.read(cx).get(index);
            let center = bounds.map_or(px(0.), |bounds| bounds.origin.x + bounds.size.width / 2.);
            let distance = pointer.map(|x| f32::from(x - center));
            let width = motion::animate(
                window,
                cx,
                key_n(&id, "width", index),
                width_for(distance),
                WIDTH_SPRING,
            );
            let hover = Hover::colors(window, cx, key_n(&id, "hover", index));
            let press = Pointer::new(window, cx, key_n(&id, "press", index));
            // A `<button>`: a tab stop.
            let focus = keyed_focus(window, cx, key_n(&id, "focus", index), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            let scale = motion::animate(
                window,
                cx,
                key_n(&id, "scale", index),
                if press.pressed { 0.88 } else { 1. },
                Spring::SNAPPY,
            );
            let lit = if active { 1. } else { hover.progress };
            let inner = width * scale;
            let inset = (width - inner) / 2.;

            let button = div()
                .absolute()
                .left(px(inset))
                .top(px(inset))
                .size(px(inner))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme.rounded_xl() * scale)
                .bg(motion::mix_css(theme.surface_raised, hovered_bg, lit))
                .border_1()
                .border_color(motion::mix_css(theme.border, theme.border_hover, lit))
                .child(
                    Icon::new(item.icon)
                        .size(px(20.))
                        .scale(scale)
                        .color(hover.mix(theme.text_subtle, theme.text_primary)),
                )
                // `.focus-ring:focus-visible`, around the button `whileTap` scales.
                .when(focus_visible, |button| {
                    // The button has a border: the ring goes outside it.
                    button.child(focus::outline_with_border(
                        theme.rounded_xl() * scale,
                        1.,
                        1.,
                        1.,
                        theme.accent_ring,
                    ))
                });
            // `-top-8 left-1/2 -translate-x-1/2`: a row as wide as the button centers the tooltip over it. CSS measures
            // `-top-8` from inside the button's 1px border; the slot that holds the row has no border.
            let tooltip = div()
                .absolute()
                .top(px(-31.))
                .left_0()
                .w_full()
                .flex()
                .justify_center()
                .opacity(hover.progress)
                .child(
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .px_2()
                        .py_0p5()
                        .rounded(theme.rounded())
                        .bg(theme.surface_raised)
                        .border_1()
                        .border_color(theme.border)
                        .text_size(px(11.))
                        .text_color(theme.text_primary)
                        .font_weight(FontWeight::MEDIUM)
                        .tw_shadow_md()
                        .child(item.label.clone()),
                );
            // `-bottom-1`, from inside the button's 1px border.
            let dot = active.then(|| {
                div()
                    .absolute()
                    .bottom(px(-3.))
                    .left_0()
                    .w_full()
                    .flex()
                    .justify_center()
                    .child(div().size_1().rounded_full().bg(rgb(0xfafafa)))
            });

            let on_click = item.on_click.clone();
            let slot = press.track_press(
                div()
                    .id(key_n(&id, "item", index))
                    .track_focus(&focus)
                    .relative()
                    .flex_none()
                    .size(px(width))
                    .cursor_pointer(),
            );
            dock = dock.child(
                slot.child(slot_probe(&measured, index))
                    .on_hover(hover.listener())
                    .on_click(move |_, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(window, cx);
                        }
                    })
                    .child(button)
                    .children(dot)
                    .when(hover.progress > 0., |slot| slot.child(tooltip)),
            );
        }
        dock
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_grow_as_the_pointer_nears() {
        assert_eq!(width_for(None), 40.);
        assert_eq!(width_for(Some(0.)), 56.);
        assert_eq!(width_for(Some(-60.)), 48.);
        assert_eq!(width_for(Some(500.)), 40.);
    }
}
