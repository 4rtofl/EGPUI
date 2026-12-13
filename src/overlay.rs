//! What the overlays share: drawing over the whole window, moving focus into a modal surface and back, icons that
//! change color on hover, and framer-motion's transitions for when a component names none.

use std::time::{Duration, Instant};

use gpui::{
    App, Deferred, ElementId, FocusHandle, IntoElement, KeyDownEvent, ParentElement, Styled, Svg, Window, anchored,
    deferred, div, point, prelude::*, px, svg,
};

use crate::assets::PREFIX;
use crate::icon::IconName;
use crate::motion::{Easing, Spring, Tween};

/// `id` with `name` after it: the key of one of the values a component keeps.
pub(crate) fn child_id(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// Draws `content` over everything else in the window, in a layer as large as the window (a portal to
/// `document.body` with `fixed inset-0`). The layer itself takes no mouse events; give `content` an `occlude()` to
/// make it modal.
///
/// An overlay cannot hold another overlay: GPUI draws deferred elements once, after the rest of the window.
pub(crate) fn overlay(window: &Window, content: impl IntoElement) -> Deferred {
    let size = window.viewport_size();
    deferred(
        anchored()
            .position(point(px(0.), px(0.)))
            .child(div().relative().w(size.width).h(size.height).child(content)),
    )
    .with_priority(1)
}

struct ModalFocus {
    handle: FocusHandle,
    open: bool,
    return_to: Option<FocusHandle>,
}

/// The focus of a modal surface: the frame it opens, focus moves to it; the frame it closes, focus goes back where it
/// was. Call it every frame, open or not, with the same `key`.
pub(crate) fn modal_focus(window: &mut Window, cx: &mut App, key: impl Into<ElementId>, open: bool) -> FocusHandle {
    let state = window.use_keyed_state(key, cx, |_, cx| ModalFocus {
        handle: cx.focus_handle(),
        open: false,
        return_to: None,
    });
    let (handle, was_open) = {
        let state = state.read(cx);
        (state.handle.clone(), state.open)
    };
    if open != was_open {
        let focused = window.focused(cx);
        let return_to = state.update(cx, |state, _| {
            state.open = open;
            if open {
                state.return_to = focused.filter(|focused| *focused != state.handle);
                None
            } else {
                state.return_to.take()
            }
        });
        // Focusing while the frame is drawn would not reach this frame's key dispatch.
        if open {
            let handle = handle.clone();
            window.defer(cx, move |window, _| handle.focus(window));
        } else if let Some(return_to) = return_to {
            window.defer(cx, move |window, _| return_to.focus(window));
        }
    }
    handle
}

/// Moves focus to the next (or, `backwards`, the previous) tab stop inside `scope`, coming round to the first after the
/// last: focus does not leave a modal surface by Tab.
pub(crate) fn trap_tab(scope: &FocusHandle, backwards: bool, window: &mut Window, cx: &mut App) {
    let start = window.focused(cx);
    // GPUI's tab order is the whole window's: step through it until a stop inside `scope` comes.
    for _ in 0..256 {
        if backwards {
            window.focus_prev();
        } else {
            window.focus_next();
        }
        if scope.contains_focused(window, cx) && !scope.is_focused(window) {
            return;
        }
        if window.focused(cx) == start {
            break;
        }
    }
    scope.focus(window);
}

/// The keys of a modal surface: Escape runs `on_escape`, and Tab stays inside `scope`.
pub(crate) fn modal_keys(
    scope: FocusHandle,
    on_escape: impl Fn(&mut Window, &mut App) + 'static,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| match event.keystroke.key.as_str() {
        "escape" => {
            on_escape(window, cx);
            cx.stop_propagation();
        }
        "tab" => {
            trap_tab(&scope, event.keystroke.modifiers.shift, window, cx);
            cx.stop_propagation();
        }
        _ => {}
    }
}

/// One of Lucide's icons as a bare `svg`, for colors that [`crate::Icon`] cannot take (`group_hover`). Give it a size
/// and a `text_color`.
pub(crate) fn icon_svg(name: IconName) -> Svg {
    svg()
        .path(format!("{PREFIX}icons/{}.svg", name.file_name()))
        .flex_none()
}

/// framer-motion's transition for `x`, `y` and `rotate` when a component gives none (`underDampedSpring`).
pub(crate) const TRANSFORM_SPRING: Spring = Spring::new(500., 25., 1.);

/// framer-motion's transition for `opacity`, colors and sizes when a component gives none.
pub(crate) const VALUE_TWEEN: Tween = Tween::new(0.3, Easing::CubicBezier(0.25, 0.1, 0.35, 1.));

/// A transition that gives only `duration`: framer-motion eases it in and out.
pub(crate) const fn tween(duration: f32) -> Tween {
    Tween::new(duration, Easing::EASE_IN_OUT)
}

/// Where along the window's top or bottom edge an overlay sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EdgeAlign {
    /// `left-5`
    Start,
    /// `left-1/2 -translate-x-1/2`
    Center,
    /// `right-5`
    End,
}

/// Draws `content` over the window, 20px from its top or bottom edge (`fixed top-5` or `bottom-5`) and placed along
/// it by `align`. Only `content` takes mouse events (`pointer-events-none` around it).
pub(crate) fn edge_layer(window: &Window, top: bool, align: EdgeAlign, content: impl IntoElement) -> Deferred {
    let column = div()
        .absolute()
        .inset_0()
        .p_5()
        .flex()
        .flex_col()
        .map(|column| {
            if top {
                column.justify_start()
            } else {
                column.justify_end()
            }
        })
        .map(|column| match align {
            EdgeAlign::Start => column.items_start(),
            EdgeAlign::Center => column.items_center(),
            EdgeAlign::End => column.items_end(),
        })
        .child(content);
    overlay(window, column)
}

/// The time left before a toast closes by itself, which stops while the pointer is over it.
pub(crate) struct Countdown {
    paused: bool,
    started: Instant,
    /// What was left at `started`.
    left: Duration,
}

impl Countdown {
    /// `duration` left, counting down from now.
    pub(crate) fn new(duration: Duration) -> Self {
        Self {
            paused: false,
            started: Instant::now(),
            left: duration,
        }
    }

    /// What is left now.
    pub(crate) fn left(&self) -> Duration {
        if self.paused {
            self.left
        } else {
            self.left.saturating_sub(self.started.elapsed())
        }
    }

    /// Stops the countdown, or goes on from where it stopped.
    pub(crate) fn set_paused(&mut self, paused: bool) {
        if paused != self.paused {
            self.left = self.left();
            self.started = Instant::now();
            self.paused = paused;
        }
    }

    /// Whether it is stopped.
    pub(crate) fn paused(&self) -> bool {
        self.paused
    }
}
