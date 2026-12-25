// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's `AccessibleDialog` (`src/lib/AccessibleDialog.tsx`): the modal that SettleModal, Morphing Dialog, Command
//! Menu and Spotlight Search open their panels in.
//!
//! While open, a [`Dialog`] draws over the whole window: a dimmed backdrop, and the popup with the children on it. It
//!
//! - takes every mouse event of the window, so what is under it cannot be clicked or scrolled;
//! - asks to close when the backdrop is pressed (unless [`Dialog::close_on_outside_press`] is `false`) and when
//!   Escape is pressed;
//! - moves the keyboard's focus to the first tab stop on the popup when it opens (to the popup itself if it has none),
//!   keeps Tab and Shift-Tab among the tab stops on the popup, and gives the focus back to what had it when it
//!   closes. As in a browser, the element it moves the focus to shows its `:focus-visible` outline when a key opened
//!   or closed the dialog, and not after a click.
//!
//! The parent keeps whether it is open, and gives it with [`Dialog::open`]; [`Dialog::on_open_change`] tells it when
//! the dialog asks to close. Render the dialog every frame, open or closed, at the same place, so that it can give the
//! focus back: it takes no room in its parent.
//!
//! The popup's styles are the dialog's own (`className` in EasyUI): a dialog is [`Styled`] and a [`ParentElement`].
//!
//! ```no_run
//! use egpui::dialog::{Dialog, DialogPlacement};
//! use gpui::{Context, Window, div, prelude::*, px};
//!
//! struct Page {
//!     open: bool,
//! }
//!
//! impl Render for Page {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         div()
//!             .child(div().id("open").child("Open").on_click(cx.listener(|this, _, _, cx| {
//!                 this.open = true;
//!                 cx.notify();
//!             })))
//!             .child(
//!                 Dialog::new("command-menu")
//!                     .open(self.open)
//!                     .on_open_change(cx.listener(|this, open: &bool, _, cx| {
//!                         this.open = *open;
//!                         cx.notify();
//!                     }))
//!                     // `positionClassName="… items-start justify-center pt-20 px-4"`
//!                     .placement(DialogPlacement::Top { top: px(80.), side: px(16.) })
//!                     // `className="w-full max-w-xl …"`
//!                     .w_full()
//!                     .max_w(px(576.))
//!                     .child("The panel"),
//!             )
//!     }
//! }
//! ```
//!
//! Open it from a click (or a key), not while drawing: it moves the focus to the popup once the frame it opens in is
//! drawn, and to the popup's first tab stop the frame after, unless something on the popup has taken the focus by
//! then (Command Menu's search field).
//!
//! # Differences from EasyUI
//!
//! - `backdrop-blur-sm` (blurring the page under the backdrop) is not drawn: GPUI has no `backdrop-filter`. The backdrop
//!   is only the dimming color.
//! - `label` and `popupId` (`aria-label`, `id`) are not taken: EGPUI fills no accessibility tree.
//! - Tab moves among GPUI's tab stops (`FocusHandle::tab_stop(true)`); an element with no focus handle is not one, as
//!   every `button` is in a browser.
//! - An element inside the dialog cannot draw over it (a tooltip, a menu): GPUI draws deferred elements only once,
//!   after the rest of the window.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, MouseButton, ParentElement, Pixels, Refineable, RenderOnce,
    StyleRefinement, Styled, Window, black, div, prelude::*, px,
};

use crate::focus::is_focus_visible;
use crate::overlay::{child_id, focus_first_inside, focused_from_key, modal_focus, modal_keys, overlay};
use crate::theme::{ActiveTheme, shadow};

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Where the popup of a [`Dialog`] is placed in the window (`positionClassName` in EasyUI).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum DialogPlacement {
    /// In the middle of the window, at least 16px from its edges (`flex items-center justify-center p-4`).
    Center,
    /// Centered across, `top` from the window's top and at least `side` from its sides (`flex items-start
    /// justify-center pt-* px-*`).
    Top {
        /// The room above the popup.
        top: Pixels,
        /// The least room on each side of the popup.
        side: Pixels,
    },
}

/// A modal dialog: a backdrop over the window, and a popup that holds the focus. See the [module](self).
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    close_on_outside_press: bool,
    placement: DialogPlacement,
    backdrop: Option<Hsla>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Dialog {
    /// A closed dialog. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_open_change: None,
            close_on_outside_press: true,
            placement: DialogPlacement::Center,
            backdrop: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Whether the dialog is shown.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs `handler` with `false` when the dialog asks to close: Escape, or a press on the backdrop.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether a press on the backdrop asks the dialog to close (`true`, EasyUI's default).
    pub fn close_on_outside_press(mut self, close: bool) -> Self {
        self.close_on_outside_press = close;
        self
    }

    /// Where the popup is placed.
    pub fn placement(mut self, placement: DialogPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// The color of the backdrop (`backdropClassName`), in place of black at 60%.
    pub fn backdrop(mut self, color: impl Into<Hsla>) -> Self {
        self.backdrop = Some(color.into());
        self
    }
}

impl Styled for Dialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let was_open = window.use_keyed_state(child_id(&self.id, "was-open"), cx, |_, _| false);
        let opening = self.open && !*was_open.read(cx);
        if self.open != *was_open.read(cx) {
            was_open.update(cx, |was_open, _| *was_open = self.open);
        }
        let from_key = opening && focused_from_key(window, cx);
        let focus = modal_focus(window, cx, child_id(&self.id, "focus"), self.open);
        if opening {
            // Base UI's `initialFocus`: the popup's first tab stop, once the popup has been drawn.
            let focus = focus.clone();
            window.on_next_frame(move |window, cx| focus_first_inside(&focus, from_key, window, cx));
        }
        if !self.open {
            return div().absolute().into_any_element();
        }

        let on_open_change = self.on_open_change;
        let close = move |window: &mut Window, cx: &mut App| {
            if let Some(handler) = &on_open_change {
                handler(&false, window, cx);
            }
        };
        let close = Rc::new(close);
        let height = window.viewport_size().height;

        let mut popup = div()
            .id(child_id(&self.id, "popup"))
            .track_focus(&focus)
            .relative()
            .max_h(height - px(32.))
            .overflow_y_scroll()
            // A press on the popup is not a press outside it.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(modal_keys(focus.clone(), {
                let close = close.clone();
                move |window, cx| close(window, cx)
            }));
        popup.style().refine(&self.style);
        // `focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--indicator-active)]`: Tailwind's
        // ring is a box shadow, drawn with the popup's own.
        if is_focus_visible(&focus, window, cx) {
            let ring = shadow(0., 0., 0., 2., cx.theme().indicator_active);
            let style = popup.style();
            style.box_shadow.get_or_insert_default().push(ring);
        }

        let positioner = div().absolute().inset_0().flex().justify_center();
        let positioner = match self.placement {
            DialogPlacement::Center => positioner.items_center().p_4(),
            DialogPlacement::Top { top, side } => positioner.items_start().pt(top).px(side),
        };

        let layer = div()
            .id(self.id)
            .absolute()
            .inset_0()
            .occlude()
            .when(self.close_on_outside_press, |layer| {
                layer.on_mouse_down(MouseButton::Left, move |_, window, cx| close(window, cx))
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(self.backdrop.unwrap_or(black().opacity(0.6))),
            )
            .child(positioner.child(popup.children(self.children)));

        div().absolute().child(overlay(window, layer)).into_any_element()
    }
}
