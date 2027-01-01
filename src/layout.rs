// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where elements are laid out. GPUI works out an element's bounds only once it is laid out, after the components
//! were rendered, so a component that needs them (to place a popup by its trigger, to fit its parts to its width, to
//! follow the pointer over it, to move an element to its new place) measures them in one frame and uses them in the
//! next: what a browser gives with `getBoundingClientRect` and `ResizeObserver`.
//!
//! - [`on_bounds`] and [`write_bounds`]: an empty element that covers its parent and hands on the parent's bounds.
//! - [`Measured`]: the bounds of one element; [`Slots`]: those of several, by slot.
//! - [`auto_height`]: framer-motion's `height: 0` to `"auto"`.
//! - [`animate_bounds`] and [`glide`]: framer-motion's `layoutId`, an element that moves from where it was drawn to
//!   where it is drawn now.

use std::collections::HashMap;
use std::sync::Arc;

use gpui::{
    App, Bounds, Div, ElementId, Entity, IntoElement, ParentElement, Pixels, Point, ScrollHandle, Styled, Window,
    canvas, div, point, px, size,
};

use crate::motion::{self, Transition};

/// An empty element that covers its parent (which must be `relative` or `absolute`) and gives `on_bounds` the
/// parent's bounds each frame, once it is laid out and before it is painted.
pub(crate) fn on_bounds<T, F>(on_bounds: F) -> impl IntoElement + use<T, F>
where
    T: 'static,
    F: FnOnce(Bounds<Pixels>, &mut Window, &mut App) -> T + 'static,
{
    canvas(on_bounds, |_, _, _, _| {})
        // Without an inset, taffy places an absolute child where it would flow: inside the parent's padding, and after
        // the children before it when the parent is not a flex box.
        .absolute()
        .inset_0()
}

/// [`on_bounds`] that writes the bounds into `state` with `write`, which returns whether what it keeps changed. When
/// it did, the window is drawn again, so that the next frame uses them.
pub(crate) fn write_bounds<S, W>(state: &Entity<S>, write: W) -> impl IntoElement + use<S, W>
where
    S: 'static,
    W: FnOnce(&mut S, Bounds<Pixels>) -> bool + 'static,
{
    let state = state.clone();
    on_bounds(move |bounds, window, cx| {
        let changed = state.update(cx, |state, cx| {
            let changed = write(state, bounds);
            if changed {
                cx.notify();
            }
            changed
        });
        // On the frame that creates `state`, GPUI has not yet tied it to the view, so the notify alone may not draw
        // the view again: a component with nothing else moving would stay unmeasured.
        if changed {
            window.request_animation_frame();
        }
    })
}

/// Puts `value` in `slot`, and returns whether that changed it: the `write` of [`write_bounds`] for one value.
pub(crate) fn set<T: PartialEq>(slot: &mut T, value: T) -> bool {
    if *slot == value {
        false
    } else {
        *slot = value;
        true
    }
}

/// framer-motion's `height: 0` to `"auto"`: `content` at its own height, inside a box `progress` (0 to 1) as tall. The
/// height is measured while drawing and kept under `key`.
pub(crate) fn auto_height(
    window: &mut Window,
    cx: &mut App,
    key: impl Into<ElementId>,
    progress: f32,
    content: impl IntoElement,
) -> Div {
    let height = height_under(window, cx, key);
    let measured = height.read(cx).unwrap_or_default();
    let measure = write_bounds(&height, |height, bounds| set(height, Some(bounds.size.height)));
    div().relative().overflow_hidden().h(measured * progress.max(0.)).child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .child(measure)
            .child(content),
    )
}

/// Whether [`auto_height`] under `key` has measured its content: before it has, its box is 0 high whatever the
/// content.
pub(crate) fn is_height_measured(window: &mut Window, cx: &mut App, key: impl Into<ElementId>) -> bool {
    height_under(window, cx, key).read(cx).is_some()
}

/// The height of the content of [`auto_height`] under `key`, once measured.
fn height_under(window: &mut Window, cx: &mut App, key: impl Into<ElementId>) -> Entity<Option<Pixels>> {
    window.use_keyed_state(key, cx, |_, _| None)
}

/// The bounds an element was laid out at in the last frame, kept under a key while it is drawn: `None` before its
/// first frame. Put [`Measured::probe`] in the element as its child.
#[derive(Clone)]
pub(crate) struct Measured {
    state: Entity<Option<Bounds<Pixels>>>,
}

impl Measured {
    /// The bounds kept under `key`.
    pub(crate) fn new(window: &mut Window, cx: &mut App, key: impl Into<ElementId>) -> Self {
        Self {
            state: window.use_keyed_state(key, cx, |_, _| None),
        }
    }

    /// The bounds the element was laid out at, once it has been.
    pub(crate) fn bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        *self.state.read(cx)
    }

    /// The bounds the element was laid out at, or empty bounds at the window's top left before its first frame.
    pub(crate) fn bounds_or_default(&self, cx: &App) -> Bounds<Pixels> {
        self.bounds(cx).unwrap_or_default()
    }

    /// Whether the element has been laid out once, so its bounds are known.
    pub(crate) fn is_measured(&self, cx: &App) -> bool {
        self.bounds(cx).is_some()
    }

    /// The element's width in whole px, or `initial` before its first frame.
    pub(crate) fn width(&self, cx: &App, initial: f32) -> f32 {
        self.bounds(cx)
            .map_or(initial, |bounds| f32::from(bounds.size.width).round())
    }

    /// The child that measures the element: it writes the element's bounds each frame, and draws the window again
    /// when they change.
    pub(crate) fn probe(&self) -> impl IntoElement + use<> {
        write_bounds(&self.state, |state, bounds| set(state, Some(bounds)))
    }
}

/// The bounds an element was laid out at in the last frame (`None` before its first), kept under `key`, and the
/// probe to put in it as its child: [`Measured`] read at once.
pub(crate) fn measure(
    window: &mut Window,
    cx: &mut App,
    key: ElementId,
) -> (Option<Bounds<Pixels>>, impl IntoElement + use<>) {
    let measured = Measured::new(window, cx, key);
    (measured.bounds(cx), measured.probe())
}

/// Where elements were laid out in the last frame, by slot.
#[derive(Default)]
pub(crate) struct Slots {
    bounds: HashMap<usize, Bounds<Pixels>>,
}

impl Slots {
    /// The bounds the element of `slot` was laid out at.
    pub(crate) fn get(&self, slot: usize) -> Option<Bounds<Pixels>> {
        self.bounds.get(&slot).copied()
    }

    /// The bounds of `slot` relative to those of `origin`.
    pub(crate) fn relative(&self, slot: usize, origin: usize) -> Option<Bounds<Pixels>> {
        let (bounds, origin) = (self.get(slot)?, self.get(origin)?);
        Some(Bounds {
            origin: bounds.origin - origin.origin,
            size: bounds.size,
        })
    }
}

/// The [`Slots`] of the component of `key`, kept while it is drawn.
pub(crate) fn use_slots(window: &mut Window, cx: &mut App, key: impl Into<ElementId>) -> Entity<Slots> {
    window.use_keyed_state(key, cx, |_, _| Slots::default())
}

/// The child that measures its parent into `slots` under `slot`: when the bounds change, the window is drawn again.
pub(crate) fn slot_probe(slots: &Entity<Slots>, slot: usize) -> impl IntoElement + use<> {
    write_bounds(slots, move |slots, bounds| {
        slots.bounds.insert(slot, bounds) != Some(bounds)
    })
}

/// [`slot_probe`] for an element inside the element `scroll` tracks: records its bounds as they would be
/// unscrolled, so that adding `scroll`'s offset gives where it is this frame, whatever it was scrolled since.
pub(crate) fn slot_probe_in(slots: &Entity<Slots>, slot: usize, scroll: &ScrollHandle) -> impl IntoElement + use<> {
    let scroll = scroll.clone();
    write_bounds(slots, move |slots, bounds| {
        let bounds = Bounds {
            origin: bounds.origin - scroll.offset(),
            size: bounds.size,
        };
        slots.bounds.insert(slot, bounds) != Some(bounds)
    })
}

/// A key for the value `name` of the motion of `key`.
fn part(key: &ElementId, name: &str) -> ElementId {
    ElementId::NamedChild(Arc::new(key.clone()), name.to_owned().into())
}

/// framer-motion's `layoutId`: bounds that move to `target` with `transition` when it changes. The first frame they
/// are drawn, they are `target`.
pub(crate) fn animate_bounds(
    window: &mut Window,
    cx: &mut App,
    key: &ElementId,
    target: Bounds<Pixels>,
    transition: impl Into<Transition>,
) -> Bounds<Pixels> {
    let transition = transition.into();
    let mut value = |name: &str, target: Pixels| {
        px(motion::animate(
            window,
            cx,
            part(key, name),
            f32::from(target),
            transition,
        ))
    };
    let (x, y) = (value("x", target.origin.x), value("y", target.origin.y));
    let (width, height) = (value("w", target.size.width), value("h", target.size.height));
    Bounds {
        origin: point(x, y),
        size: size(width, height),
    }
}

struct Glide {
    owner: usize,
    offset: Point<Pixels>,
}

/// framer-motion's `layoutId` for an element drawn inside the element it belongs to (measured in the slot `owner`):
/// when it moves to another owner, it glides there from where it was drawn; when only its owner moves (the layout
/// changes), it moves with it. The offset to draw it at, from its place in its owner.
pub(crate) fn glide(
    window: &mut Window,
    cx: &mut App,
    name: &ElementId,
    owner: usize,
    slots: &Entity<Slots>,
    transition: impl Into<Transition>,
) -> Point<Pixels> {
    let transition = transition.into();
    let state = window.use_keyed_state(part(name, "glide"), cx, |_, _| Glide {
        owner,
        offset: Point::default(),
    });
    let (from, offset) = {
        let state = state.read(cx);
        (state.owner, state.offset)
    };
    let start = if from == owner {
        Point::default()
    } else {
        let slots = slots.read(cx);
        match (slots.get(from), slots.get(owner)) {
            (Some(from), Some(to)) => from.origin + offset - to.origin,
            _ => Point::default(),
        }
    };
    // A new owner starts new motions (keyed by the owner) from where the element was.
    let x = motion::animate_from(
        window,
        cx,
        part(name, &format!("glide-x-{owner}")),
        f32::from(start.x),
        0.,
        transition,
    );
    let y = motion::animate_from(
        window,
        cx,
        part(name, &format!("glide-y-{owner}")),
        f32::from(start.y),
        0.,
        transition,
    );
    let offset = point(px(x), px(y));
    state.update(cx, |state, _| {
        state.owner = owner;
        state.offset = offset;
    });
    offset
}

#[cfg(test)]
mod tests {
    use super::{Slots, set};
    use gpui::{Bounds, point, px, size};

    #[test]
    fn set_says_whether_it_changed_the_slot() {
        let mut height = px(10.);
        assert!(!set(&mut height, px(10.)));
        assert!(set(&mut height, px(12.)));
        assert_eq!(height, px(12.));
    }

    #[test]
    fn a_slot_relative_to_another_is_moved_by_its_origin() {
        let mut slots = Slots::default();
        slots
            .bounds
            .insert(0, Bounds::new(point(px(100.), px(40.)), size(px(300.), px(50.))));
        slots
            .bounds
            .insert(1, Bounds::new(point(px(130.), px(45.)), size(px(60.), px(30.))));
        let relative = slots.relative(1, 0).unwrap();
        assert_eq!(relative.origin, point(px(30.), px(5.)));
        assert_eq!(relative.size, size(px(60.), px(30.)));
        assert_eq!(slots.relative(2, 0), None);
    }
}
