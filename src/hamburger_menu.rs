// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Hamburger Menu (<https://easyui.site/components/hamburger-menu>).
//!
//! ## Differences from EasyUI
//!
//! - The three lines are drawn on a `canvas`. A div cannot be rotated (`rotate`), so each line is drawn as a bar with
//!   rounded corners in the rotated shape. The middle line's `scaleX` is drawn by shortening the bar.
//! - There is no `label` (`aria-label`).

use std::rc::Rc;

use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, canvas, div, point,
    prelude::*, px,
};

use crate::focus::{self, keyed_focus};
use crate::motion::{self, Spring};
use crate::nav_layout::{capsule, key, ring};
use crate::pointer::Hover;
use crate::tailwind::WHITE;
use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A menu button whose three lines turn into a cross while the menu is open.
///
/// ```no_run
/// use egpui::HamburgerMenu;
/// # fn view(open: bool) -> impl gpui::IntoElement {
/// HamburgerMenu::new("menu")
///     .is_open(open)
///     .on_change(|open, _, _| println!("open: {open}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct HamburgerMenu {
    id: ElementId,
    is_open: bool,
    on_change: Option<ChangeHandler>,
    size: Pixels,
    color: Option<Hsla>,
    disabled: bool,
}

impl HamburgerMenu {
    /// A closed menu button, 24px. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            is_open: false,
            on_change: None,
            size: px(24.),
            color: None,
            disabled: false,
        }
    }

    /// Whether the menu is open: the lines are a cross.
    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    /// Runs `handler` with the state a click asks for (the opposite of [`HamburgerMenu::is_open`]).
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The width and the height of the lines' box (24px by default).
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// The color of the lines; by default, the button's text color.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Dims the button and stops it from being hovered or clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for HamburgerMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let size = f32::from(self.size);
        let spacing = size * 0.28;
        let thickness = (size * 0.08).max(2.);

        let hover = Hover::colors(window, cx, key(&self.id, "hover"));
        // A `<button>`: a tab stop unless disabled.
        let focus = keyed_focus(window, cx, key(&self.id, "focus"), true);
        let focus_visible = !self.disabled && focus::is_focus_visible(&focus, window, cx);
        let open = motion::animate(
            window,
            cx,
            key(&self.id, "open"),
            if self.is_open { 1. } else { 0. },
            Spring::SNAPPY,
        );
        let text = if self.disabled {
            theme.text_primary
        } else {
            hover.mix(theme.text_primary, gpui::rgb(WHITE))
        };
        let color = self.color.unwrap_or(text);

        let lines = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let center = bounds.center();
                let line = |y: f32, length: f32, angle: f32| {
                    capsule(point(center.x, center.y + px(y)), length, thickness, angle)
                };
                let turn = motion::lerp(0., 45., open).to_radians();
                let middle = color.alpha(color.a * (1. - open).clamp(0., 1.));
                for (path, color) in [
                    (line(motion::lerp(-spacing, 0., open), size, turn), color),
                    (line(0., size * motion::lerp(1., 0.3, open), 0.), middle),
                    (line(motion::lerp(spacing, 0., open), size, -turn), color),
                ] {
                    if let Some(path) = path {
                        window.paint_path(path, color);
                    }
                }
            },
        )
        .size(self.size);

        let mut button = div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme.rounded_xl())
            .p_2()
            .bg(hover.mix(theme.surface.alpha(0.), theme.surface))
            .child(lines);
        if self.disabled {
            button = button.opacity(0.4).cursor_not_allowed();
        } else {
            let (is_open, on_change) = (self.is_open, self.on_change);
            button = button
                .track_focus(&focus)
                .cursor_pointer()
                .on_hover(hover.listener())
                .on_click(move |_, window, cx| {
                    if let Some(on_change) = &on_change {
                        on_change(&!is_open, window, cx);
                    }
                });
        }
        // `focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/20`
        button.when(focus_visible, |button| {
            button.child(ring(theme.rounded_xl(), 2., gpui::white().alpha(0.2)))
        })
    }
}
