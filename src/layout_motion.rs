//! framer-motion's `layout` prop for the rows of a list (Activity Feed's events, Animated File Upload's files): when the
//! list changes and a row is laid out somewhere else, it is drawn where it was and springs to its new place.

use std::panic::Location;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Point, Window, point, px,
};

use crate::motion::Spring;

/// `child`, moved by its layout animation. `generation` counts the changes of the list: a row moves when it is laid out
/// elsewhere in a frame whose generation differs from the frame before, as framer-motion animates the layouts a render
/// changes. Between changes (a window resized, a row growing as it opens), it follows its layout at once.
pub(crate) fn layout_motion(
    id: impl Into<ElementId>,
    spring: Spring,
    generation: u64,
    child: impl IntoElement,
) -> LayoutMotion {
    LayoutMotion {
        id: id.into(),
        spring,
        generation,
        child: child.into_any_element(),
    }
}

/// See [`layout_motion`].
pub(crate) struct LayoutMotion {
    id: ElementId,
    spring: Spring,
    generation: u64,
    child: AnyElement,
}

/// Where a row was laid out, and the offset it springs back to zero from.
struct State {
    layout: Point<Pixels>,
    from: Point<f32>,
    started: Instant,
    generation: u64,
}

impl State {
    /// The offset now, and whether it still moves.
    fn offset(&self, spring: Spring, now: Instant) -> (Point<f32>, bool) {
        let t = now.saturating_duration_since(self.started).as_secs_f32();
        let axis = |from: f32| {
            if from == 0. {
                return (0., false);
            }
            let (value, velocity) = spring.at(from, 0., 0., t);
            // framer-motion's thresholds for a move of pixels.
            let moving = value.abs() > 0.5 || velocity.abs() > 2.;
            (if moving { value } else { 0. }, moving)
        };
        let ((x, moving_x), (y, moving_y)) = (axis(self.from.x), axis(self.from.y));
        (point(x, y), moving_x || moving_y)
    }
}

impl IntoElement for LayoutMotion {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for LayoutMotion {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // The place in the layout, without the scrolling of the lists around it.
        let layout = bounds.origin - window.element_offset();
        let now = Instant::now();
        let (spring, generation) = (self.spring, self.generation);
        let offset = match id {
            Some(id) => window.with_element_state(id, |state: Option<State>, window| {
                let mut state = state.unwrap_or(State {
                    layout,
                    from: point(0., 0.),
                    started: now,
                    generation,
                });
                if state.layout != layout {
                    if state.generation != generation {
                        // Drawn where it was: its old place and offset, from its new place.
                        let (current, _) = state.offset(spring, now);
                        let moved = state.layout - layout;
                        state.from = point(current.x + f32::from(moved.x), current.y + f32::from(moved.y));
                        state.started = now;
                    }
                    state.layout = layout;
                }
                state.generation = generation;
                let (offset, moving) = state.offset(spring, now);
                if moving {
                    window.request_animation_frame();
                }
                (offset, state)
            }),
            None => point(0., 0.),
        };
        window.with_element_offset(point(px(offset.x), px(offset.y)), |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
