//! What the overlays share: drawing over the whole window, moving focus into a modal surface and back, icons that
//! change color on hover, and framer-motion's transitions for when a component names none.

use std::time::{Duration, Instant};

use gpui::{
    App, Corner, Deferred, DispatchPhase, Div, ElementId, FocusHandle, IntoElement, KeyDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Styled, Svg, Window, anchored, canvas, deferred, div, point,
    prelude::*, px, svg,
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

/// Draws `content` over everything else, its `anchor` corner at where this is laid out (a popover's `absolute`
/// position) moved by `offset`. It moves to stay in the window, which a browser's popover does not.
pub(crate) fn popover(anchor: Corner, offset: Point<Pixels>, content: impl IntoElement) -> Deferred {
    deferred(anchored().anchor(anchor).offset(offset).child(content)).with_priority(1)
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

/// Follows the pointer anywhere in the window, for a drag that began on an element: `on_move` for each move and
/// `on_up` when a button is released. Draw it only while dragging.
pub(crate) fn track_pointer(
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
                if phase == DispatchPhase::Bubble {
                    on_up(event, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// A value that a drag sets as it goes, and that springs to a target when let go (framer-motion's motion value under
/// `drag`).
pub(crate) struct SpringValue {
    from: f32,
    to: f32,
    velocity: f32,
    started: Instant,
    spring: Option<Spring>,
}

impl SpringValue {
    /// At rest at `value`.
    pub(crate) fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            velocity: 0.,
            started: Instant::now(),
            spring: None,
        }
    }

    /// Puts it at `value`, at rest.
    pub(crate) fn set(&mut self, value: f32) {
        *self = Self::new(value);
    }

    /// Springs from where it is now, at its speed now, to `to`.
    pub(crate) fn spring_to(&mut self, to: f32, spring: Spring) {
        let (value, velocity) = self.sample();
        *self = Self {
            from: value,
            to,
            velocity,
            started: Instant::now(),
            spring: Some(spring),
        };
    }

    /// Its value and its velocity now.
    pub(crate) fn sample(&self) -> (f32, f32) {
        match self.spring {
            Some(spring) => spring.at(self.from, self.to, self.velocity, self.started.elapsed().as_secs_f32()),
            None => (self.to, 0.),
        }
    }

    /// Its value now, and whether it is still moving (by framer-motion's thresholds for a move in pixels).
    pub(crate) fn value(&self) -> (f32, bool) {
        let (value, velocity) = self.sample();
        let moving = self.spring.is_some() && ((value - self.to).abs() > 0.5 || velocity.abs() > 2.);
        (if moving { value } else { self.to }, moving)
    }
}

/// `values` at evenly spaced times (framer-motion's keyframes without `times`), at `t` from 0 to 1, each step eased by
/// `easing`.
pub(crate) fn keyframes(values: &[f32], t: f32, easing: Easing) -> f32 {
    let steps = values.len().saturating_sub(1);
    if steps == 0 {
        return values.first().copied().unwrap_or(0.);
    }
    let t = t.clamp(0., 1.) * steps as f32;
    let step = (t.floor() as usize).min(steps - 1);
    let local = easing.apply(t - step as f32);
    values[step] + (values[step + 1] - values[step]) * local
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
    let height = window.use_keyed_state(key, cx, |_, _| px(0.));
    let measured = *height.read(cx);
    let measure = canvas(
        move |bounds, window, cx| {
            let changed = height.update(cx, |height, _| {
                let changed = *height != bounds.size.height;
                *height = bounds.size.height;
                changed
            });
            if changed {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full();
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

/// Where a repeating animation of `period` seconds is, at `t` (0 to 1) of a GPUI animation of the same period, when it
/// started `delay` seconds late: framer-motion's `delay` with `repeat: Infinity`, after the first delay has passed.
pub(crate) fn delayed(t: f32, period: f32, delay: f32) -> f32 {
    (t - delay / period).rem_euclid(1.)
}

/// Points along the circle around `center`, from `start` radians through `sweep` radians (clockwise on the screen), one
/// every 3 degrees or so.
pub(crate) fn arc_points(center: Point<Pixels>, radius: Pixels, start: f32, sweep: f32) -> Vec<Point<Pixels>> {
    let steps = ((sweep.abs() / std::f32::consts::TAU) * 120.).ceil().max(2.) as usize;
    (0..=steps)
        .map(|step| {
            let angle = start + sweep * step as f32 / steps as f32;
            point(center.x + radius * angle.cos(), center.y + radius * angle.sin())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframes_pass_each_value_at_its_time() {
        let values = [0., -12., 10., 0.];
        assert_eq!(keyframes(&values, 0., Easing::EASE_IN_OUT), 0.);
        assert!((keyframes(&values, 1. / 3., Easing::EASE_IN_OUT) + 12.).abs() < 1e-4);
        assert!((keyframes(&values, 2. / 3., Easing::EASE_IN_OUT) - 10.).abs() < 1e-4);
        assert_eq!(keyframes(&values, 1., Easing::EASE_IN_OUT), 0.);
        assert!((keyframes(&values, 1. / 6., Easing::Linear) + 6.).abs() < 1e-4);
    }

    #[test]
    fn a_delayed_cycle_lags_behind_by_its_delay() {
        assert!((delayed(0.5, 2., 0.5) - 0.25).abs() < 1e-6);
        assert!((delayed(0.1, 2., 0.5) - 0.85).abs() < 1e-6);
    }
}
