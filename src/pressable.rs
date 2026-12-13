//! What the components of EasyUI's Buttons group keep between frames to move: whether the pointer is over them or
//! pressing them, and the bounds they were last drawn at (for framer-motion's `whileHover` and `whileTap`, and for
//! motions that follow the pointer).

use gpui::{
    App, Bounds, Div, ElementId, Entity, IntoElement, MouseButton, Pixels, Point, Stateful, Styled, Window, canvas,
    div, prelude::*, relative,
};

use crate::motion::{Easing, Tween};

/// Tailwind's `transition-*` with `duration-<ms>` and its default curve (`cubic-bezier(0.4, 0, 0.2, 1)`): the CSS
/// transitions of colors and sizes in EasyUI's classes.
pub(crate) const fn css_transition(seconds: f32) -> Tween {
    Tween::new(seconds, Easing::CubicBezier(0.4, 0., 0.2, 1.))
}

/// The child of `id` named `name`: the key of one state or one motion of the component `id` names.
pub(crate) fn child_id(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// Whether the pointer is over an element and whether its left button went down on it and is still down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pointer {
    pub hovered: bool,
    pub pressed: bool,
}

impl Pointer {
    /// framer-motion's choice between `whileTap`, `whileHover` and `animate`.
    pub fn pick(self, rest: f32, hover: f32, tap: f32) -> f32 {
        if self.pressed {
            tap
        } else if self.hovered {
            hover
        } else {
            rest
        }
    }
}

/// The [`Pointer`] state of the component `id`, kept while it is drawn in consecutive frames.
pub(crate) fn pointer(window: &mut Window, cx: &mut App, id: &ElementId) -> Entity<Pointer> {
    window.use_keyed_state(child_id(id, "pointer"), cx, |_, _| Pointer::default())
}

/// Keeps `state` up to date with the pointer over and pressing `element`. Uses `element`'s `on_hover`, which an
/// element has only one of.
pub(crate) fn track_pointer(element: Stateful<Div>, state: &Entity<Pointer>) -> Stateful<Div> {
    let set = |state: &Entity<Pointer>, change: fn(&mut Pointer, bool), value: bool| {
        let state = state.clone();
        move |cx: &mut App| {
            state.update(cx, |pointer, cx| {
                let before = *pointer;
                change(pointer, value);
                if *pointer != before {
                    cx.notify();
                }
            })
        }
    };
    let hover = state.clone();
    let down = set(state, |p, v| p.pressed = v, true);
    let up = set(state, |p, v| p.pressed = v, false);
    let up_out = set(state, |p, v| p.pressed = v, false);
    element
        .on_hover(move |hovered, _, cx| {
            hover.update(cx, |pointer, cx| {
                if pointer.hovered != *hovered {
                    pointer.hovered = *hovered;
                    cx.notify();
                }
            })
        })
        .on_mouse_down(MouseButton::Left, move |_, _, cx| down(cx))
        .on_mouse_up(MouseButton::Left, move |_, _, cx| up(cx))
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| up_out(cx))
}

/// An absolute layer that covers its parent scaled by `scale` about the parent's center: CSS's `transform: scale()`
/// for the grounds, borders and shadows of a component, which GPUI cannot transform.
pub(crate) fn scaled(scale: f32) -> Div {
    scaled_xy(scale, scale)
}

/// [`scaled`] by `x` across and `y` down (CSS's `scaleX` and `scaleY`).
pub(crate) fn scaled_xy(x: f32, y: f32) -> Div {
    let (across, down) = (relative((1. - x) / 2.), relative((1. - y) / 2.));
    div().absolute().top(down).bottom(down).left(across).right(across)
}

/// The bounds the component `id` was last drawn at (all zero before its first frame), kept between frames.
pub(crate) fn bounds(window: &mut Window, cx: &mut App, id: &ElementId) -> Entity<Bounds<Pixels>> {
    window.use_keyed_state(child_id(id, "bounds"), cx, |_, _| Bounds::default())
}

/// An empty element covering its parent that writes the parent's bounds into `state` each frame.
pub(crate) fn measure(state: &Entity<Bounds<Pixels>>) -> impl IntoElement {
    let state = state.clone();
    canvas(
        move |bounds, _, cx| state.update(cx, |stored, _| *stored = bounds),
        |_, _, _, _| {},
    )
    .absolute()
    .size_full()
}

/// `position` relative to the top left of `bounds`.
pub(crate) fn local(bounds: Bounds<Pixels>, position: Point<Pixels>) -> Point<f32> {
    let offset = position - bounds.origin;
    gpui::point(offset.x.into(), offset.y.into())
}
