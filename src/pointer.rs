// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Whether the pointer is over an element and pressing it, kept between frames: for framer-motion's `whileHover` and
//! `whileTap`, and for CSS's `:hover` with the transition that moves to it. Also the pointer followed anywhere in the
//! window while an element is dragged.

use gpui::{
    App, DispatchPhase, Div, ElementId, Entity, Hsla, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent,
    MouseUpEvent, Stateful, StatefulInteractiveElement, Styled, Window, canvas,
};
use std::sync::Arc;

use crate::motion::{self, Transition, Tween};

#[derive(Clone, Copy, Default, PartialEq)]
struct State {
    hovered: bool,
    pressed: bool,
}

/// Whether the pointer is over an element and whether its left button went down on it and is still down, as of the
/// last event, kept under a key while the element is drawn.
#[derive(Clone)]
pub(crate) struct Pointer {
    state: Entity<State>,
    /// Whether the pointer is over the element.
    pub hovered: bool,
    /// Whether the left button went down on the element and is not yet up, wherever the pointer went since.
    pub pressed: bool,
}

impl Pointer {
    /// The pointer over the element of `key`.
    pub(crate) fn new(window: &mut Window, cx: &mut App, key: impl Into<ElementId>) -> Self {
        let state = window.use_keyed_state(key, cx, |_, _| State::default());
        let State { hovered, pressed } = *state.read(cx);
        Self {
            state,
            hovered,
            pressed,
        }
    }

    /// The pointer over the component `id`, kept under a child of its id.
    pub(crate) fn of(window: &mut Window, cx: &mut App, id: &ElementId) -> Self {
        Self::new(window, cx, part(id, "pointer"))
    }

    /// `element`, keeping this up to date with the pointer over it and pressing it. This sets `element`'s
    /// `on_hover`, which an element has only one of.
    pub(crate) fn track(&self, element: Stateful<Div>) -> Stateful<Div> {
        self.track_press(element.on_hover(self.hover_listener()))
    }

    /// `element`, keeping [`Pointer::pressed`] up to date (and leaving its `on_hover` free).
    pub(crate) fn track_press(&self, element: Stateful<Div>) -> Stateful<Div> {
        let set = |state: &Entity<State>, pressed: bool| {
            let state = state.clone();
            move |cx: &mut App| update(&state, cx, |state| state.pressed = pressed)
        };
        let (down, up, up_out) = (set(&self.state, true), set(&self.state, false), set(&self.state, false));
        element
            .on_mouse_down(MouseButton::Left, move |_, _, cx| down(cx))
            .on_mouse_up(MouseButton::Left, move |_, _, cx| up(cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| up_out(cx))
    }

    /// The listener for an element's `on_hover` that keeps [`Pointer::hovered`] up to date.
    pub(crate) fn hover_listener(&self) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        let state = self.state.clone();
        move |hovered, _, cx| update(&state, cx, |state| state.hovered = *hovered)
    }

    /// framer-motion's choice between `whileTap`, `whileHover` and `animate`.
    pub(crate) fn pick(&self, rest: f32, hover: f32, tap: f32) -> f32 {
        if self.pressed {
            tap
        } else if self.hovered {
            hover
        } else {
            rest
        }
    }

    /// framer-motion's `whileHover` and `whileTap` scales: `tap` while pressed, `hover` while hovered, otherwise 1,
    /// moving there with `transition`.
    pub(crate) fn scale(
        &self,
        window: &mut Window,
        cx: &mut App,
        key: impl Into<ElementId>,
        hover: f32,
        tap: f32,
        transition: impl Into<Transition>,
    ) -> f32 {
        motion::animate(window, cx, key, self.pick(1., hover, tap), transition)
    }
}

/// Changes `state` with `change`, and draws the element again if that changed it.
fn update(state: &Entity<State>, cx: &mut App, change: impl FnOnce(&mut State)) {
    state.update(cx, |state, cx| {
        let before = *state;
        change(state);
        if *state != before {
            cx.notify();
        }
    });
}

/// While drawn, sends each move of the pointer anywhere in the window to `on_move`, and the release of its left
/// button to `on_up`: what a drag that started on an element (EasyUI's `pointermove` and `pointerup` on `window`)
/// listens to. Draw it only while dragging.
pub(crate) fn follow(
    on_move: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
    on_up: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    on_move(event, window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                    on_up(event, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// Whether an element is hovered, and its progress from 0 (not) to 1 (hovered) along a transition: CSS's `:hover`
/// with a `transition`.
pub(crate) struct Hover {
    pointer: Pointer,
    /// Whether the pointer is over the element.
    pub(crate) hovered: bool,
    /// From 0 to 1, moving along the transition.
    pub(crate) progress: f32,
}

impl Hover {
    /// The hover of the element of `key`, moving with `transition`.
    pub(crate) fn new(window: &mut Window, cx: &mut App, key: ElementId, transition: impl Into<Transition>) -> Self {
        let pointer = Pointer::new(window, cx, part(&key, "hovered"));
        let hovered = pointer.hovered;
        let progress = motion::animate(
            window,
            cx,
            part(&key, "hover"),
            if hovered { 1. } else { 0. },
            transition,
        );
        Self {
            pointer,
            hovered,
            progress,
        }
    }

    /// The hover of the element of `key`, moving as Tailwind's `transition-colors`.
    pub(crate) fn colors(window: &mut Window, cx: &mut App, key: ElementId) -> Self {
        Self::new(window, cx, key, Tween::TAILWIND)
    }

    /// `a` when not hovered and `b` when hovered, mixed as a CSS `transition`.
    pub(crate) fn mix(&self, a: impl Into<Hsla>, b: impl Into<Hsla>) -> Hsla {
        motion::mix_css(a, b, self.progress)
    }

    /// The listener for the element's `on_hover`.
    pub(crate) fn listener(&self) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        self.pointer.hover_listener()
    }
}

fn part(key: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(key.clone()), name.into())
}
