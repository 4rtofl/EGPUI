//! What the components of EasyUI's Buttons group keep between frames to move: whether the pointer is over them or
//! pressing them, and the bounds they were last drawn at (for framer-motion's `whileHover` and `whileTap`, and for
//! motions that follow the pointer).

use std::f32::consts::{FRAC_PI_2, PI};

use gpui::{
    App, Bounds, DispatchPhase, Div, ElementId, Entity, Hsla, IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent,
    PathBuilder, Pixels, Point, Stateful, Styled, Window, canvas, div, point, prelude::*, px, relative,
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

/// While drawn, sends each move of the pointer anywhere in the window to `on_move`, and the release of its left
/// button to `on_up`: what a drag that started on an element (EasyUI's `pointermove` and `pointerup` on `window`)
/// listens to. Draw it only while dragging.
pub(crate) fn follow_pointer(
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

/// `position` relative to the top left of `bounds`.
pub(crate) fn local(bounds: Bounds<Pixels>, position: Point<Pixels>) -> Point<f32> {
    let offset = position - bounds.origin;
    gpui::point(offset.x.into(), offset.y.into())
}

/// `count + 1` points along the arc of radius `radius` about `center`, from `from` to `to` radians clockwise from
/// the right.
fn arc(center: Point<f32>, radius: f32, from: f32, to: f32, count: usize, points: &mut Vec<Point<f32>>) {
    for step in 0..=count {
        let angle = from + (to - from) * step as f32 / count as f32;
        points.push(point(center.x + radius * angle.cos(), center.y + radius * angle.sin()));
    }
}

/// Points around a rounded rectangle, clockwise from its top left corner, with `steps` pieces along each side: the
/// same number of points, at the same places of its corners and sides, for any size and radius.
fn outline(bounds: Bounds<f32>, radius: f32, steps: usize) -> Vec<Point<f32>> {
    const CORNER: usize = 8;
    let (left, top) = (bounds.origin.x, bounds.origin.y);
    let (right, bottom) = (left + bounds.size.width, top + bounds.size.height);
    let r = radius.min(bounds.size.width / 2.).min(bounds.size.height / 2.).max(0.);
    let mut points = Vec::new();
    let side = |from: Point<f32>, to: Point<f32>, points: &mut Vec<Point<f32>>| {
        for step in 1..steps {
            let t = step as f32 / steps as f32;
            points.push(point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t));
        }
    };
    arc(point(left + r, top + r), r, PI, PI + FRAC_PI_2, CORNER, &mut points);
    side(point(left + r, top), point(right - r, top), &mut points);
    arc(point(right - r, top + r), r, -FRAC_PI_2, 0., CORNER, &mut points);
    side(point(right, top + r), point(right, bottom - r), &mut points);
    arc(point(right - r, bottom - r), r, 0., FRAC_PI_2, CORNER, &mut points);
    side(point(right - r, bottom), point(left + r, bottom), &mut points);
    arc(point(left + r, bottom - r), r, FRAC_PI_2, PI, CORNER, &mut points);
    side(point(left, bottom - r), point(left, top + r), &mut points);
    points
}

/// Paints the border of `width` px inside `bounds` rounded by `radius`, cut into small pieces (`steps` along each
/// side) each in `color_at` its middle (in window pixels): a border whose color changes along it, as a CSS gradient
/// seen through a border, which GPUI's borders cannot draw.
pub(crate) fn paint_ring(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: f32,
    width: f32,
    steps: usize,
    color_at: impl Fn(Point<f32>) -> Option<Hsla>,
) {
    let outer_bounds = Bounds {
        origin: point(f32::from(bounds.origin.x), f32::from(bounds.origin.y)),
        size: gpui::size(f32::from(bounds.size.width), f32::from(bounds.size.height)),
    };
    let inner_bounds = Bounds {
        origin: point(outer_bounds.origin.x + width, outer_bounds.origin.y + width),
        size: gpui::size(
            outer_bounds.size.width - width * 2.,
            outer_bounds.size.height - width * 2.,
        ),
    };
    let outer = outline(outer_bounds, radius, steps);
    let inner = outline(inner_bounds, radius - width, steps);
    let pixels = |p: Point<f32>| point(px(p.x), px(p.y));
    for index in 0..outer.len() {
        let next = (index + 1) % outer.len();
        let middle = point(
            (outer[index].x + outer[next].x + inner[index].x + inner[next].x) / 4.,
            (outer[index].y + outer[next].y + inner[index].y + inner[next].y) / 4.,
        );
        let Some(color) = color_at(middle).filter(|color| color.a > 0.) else {
            continue;
        };
        let mut piece = PathBuilder::fill();
        piece.add_polygon(
            &[
                pixels(outer[index]),
                pixels(outer[next]),
                pixels(inner[next]),
                pixels(inner[index]),
            ],
            true,
        );
        if let Ok(path) = piece.build() {
            window.paint_path(path, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A ring's pieces join an outer and an inner point of the same index; both outlines must match in count.
    #[test]
    fn outlines_of_any_size_have_the_same_points() {
        let a = outline(Bounds::new(point(0., 0.), gpui::size(200., 44.)), 10., 24);
        let b = outline(Bounds::new(point(1., 1.), gpui::size(198., 42.)), 9., 24);
        assert_eq!(a.len(), b.len());
        assert!((a[0].x - 0.).abs() < 1e-4 && (a[0].y - 10.).abs() < 1e-4);
    }
}
