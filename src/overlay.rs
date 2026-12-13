//! What the overlays share: drawing over the whole window, moving focus into a modal surface and back, the tab stops
//! and the focus outlines of their buttons, and framer-motion's transitions for when a component names none.

use std::time::{Duration, Instant};

use gpui::{
    App, Corner, Deferred, DispatchPhase, Div, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, Keystroke,
    Modifiers, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Styled, Svg, Window, anchored, canvas,
    deferred, div, point, prelude::*, px, svg,
};

use crate::assets::PREFIX;
use crate::focus;
use crate::icon::IconName;
use crate::motion::{Easing, Spring, Tween, keyframes};
use crate::theme::Theme;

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
        let from_key = focused_from_key(window, cx);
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
        let to = if open { Some(handle.clone()) } else { return_to };
        if let Some(to) = to {
            window.defer(cx, move |window, cx| move_focus(&to, from_key, window, cx));
        }
    }
    handle
}

/// Whether the element with the focus shows its `:focus-visible` outline. A browser shows it on the element a script
/// moves the focus to as well, as after a key opened a dialog.
pub(crate) fn focused_from_key(window: &Window, cx: &App) -> bool {
    window
        .focused(cx)
        .is_some_and(|focused| focus::is_focus_visible(&focused, window, cx))
}

/// Moves the focus to `handle`, showing its `:focus-visible` outline if `from_key`.
pub(crate) fn move_focus(handle: &FocusHandle, from_key: bool, window: &mut Window, cx: &mut App) {
    if from_key {
        focus::focus_from_key(handle, window, cx);
    } else {
        // `focus` remembers the element a key moved the focus to last, which may be `handle` from an earlier time:
        // make it remember a handle no element has, so that `handle` shows no outline.
        let none = cx.focus_handle();
        focus::focus_from_key(&none, window, cx);
        handle.focus(window);
    }
}

/// Moves the focus from `scope` to its first tab stop (Base UI's `initialFocus`), if `scope` still has it and holds
/// one: GPUI's tab order is the whole window's, so this steps through it from `scope`.
pub(crate) fn focus_first_inside(scope: &FocusHandle, from_key: bool, window: &mut Window, cx: &mut App) {
    if !scope.is_focused(window) {
        return;
    }
    let mut seen = None;
    for _ in 0..256 {
        window.focus_next();
        let Some(focused) = window.focused(cx) else { break };
        if scope.contains_focused(window, cx) && focused != *scope {
            move_focus(&focused, from_key, window, cx);
            return;
        }
        // Round the whole order with no stop inside `scope`.
        if seen.as_ref() == Some(&focused) {
            break;
        }
        seen.get_or_insert(focused);
    }
    scope.focus(window);
}

/// Moves focus to the next (or, `backwards`, the previous) tab stop inside `scope`, coming round to the first after the
/// last: focus does not leave a modal surface by Tab.
pub(crate) fn trap_tab(scope: &FocusHandle, backwards: bool, window: &mut Window, cx: &mut App) {
    let start = window.focused(cx);
    // `focus::tab` steps as the window's Tab does, and lets the stop it reaches show its `:focus-visible` outline.
    let tab = KeyDownEvent {
        keystroke: Keystroke {
            modifiers: Modifiers {
                shift: backwards,
                ..Modifiers::default()
            },
            key: "tab".into(),
            key_char: None,
        },
        is_held: false,
    };
    // GPUI's tab order is the whole window's: step through it until a stop inside `scope` comes.
    for _ in 0..256 {
        focus::tab(&tab, window, cx);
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
            // Escape is a key: the focus goes back with its `:focus-visible` outline, as in a browser.
            if let Some(focused) = window.focused(cx) {
                focus::focus_from_key(&focused, window, cx);
            }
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

/// Tab and Shift+Tab between a trigger and the tab stops on the popover it opened, `stops` in the order of EasyUI's
/// DOM, for the key handler of an element holding both. GPUI puts what `deferred` draws at the end of the window's tab
/// order; a browser has the popover's buttons right after the trigger, as they follow it in the DOM. Tells whether it
/// moved the focus.
pub(crate) fn popover_tab(
    event: &KeyDownEvent,
    trigger: &FocusHandle,
    stops: &[FocusHandle],
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;
    if keystroke.key != "tab" || modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return false;
    }
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return false;
    };
    let backwards = modifiers.shift;
    if !backwards && trigger.is_focused(window) {
        focus::focus_from_key(first, window, cx);
    } else if backwards && first.is_focused(window) {
        focus::focus_from_key(trigger, window, cx);
    } else if !backwards && last.is_focused(window) {
        // On to what follows the trigger, past the popover's stops at the end of the order.
        trigger.focus(window);
        for _ in 0..=stops.len() {
            focus::tab(event, window, cx);
            if !stops.iter().any(|stop| stop.is_focused(window)) {
                break;
            }
        }
    } else {
        return false;
    }
    cx.stop_propagation();
    true
}

/// The focus handle of an element that a browser lets Tab stop at (a `button`, an `a` with `href`, an element with
/// `tabIndex={0}`), kept under `key`. Give it to the element with `track_focus` only while the element can take the
/// focus: a disabled button is not a tab stop.
pub(crate) fn tab_stop(window: &mut Window, cx: &mut App, key: impl Into<ElementId>) -> FocusHandle {
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

/// A line drawn around a focused element.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ring {
    width: f32,
    offset: f32,
    color: Hsla,
}

impl Ring {
    /// `index.css`'s outline of a `button`, an `a` or a `[tabindex]` at `:focus-visible`: 2px of `indicator_active`,
    /// 2px out. An element's `outline-none` leaves it; `focus-visible:outline-none` takes it away.
    pub(crate) fn page(theme: &Theme) -> Self {
        Self {
            width: 2.,
            offset: 2.,
            color: theme.indicator_active,
        }
    }

    /// `.focus-ring:focus-visible`: 1px of `accent_ring`, 1px out, in place of the page's outline.
    pub(crate) fn focus_ring(theme: &Theme) -> Self {
        Self {
            width: 1.,
            offset: 1.,
            color: theme.accent_ring,
        }
    }

    /// Tailwind's `ring-{width}` in `color`: a line `width` wide just outside the border.
    pub(crate) fn tailwind(width: f32, color: impl Into<Hsla>) -> Self {
        Self {
            width,
            offset: 0.,
            color: color.into(),
        }
    }
}

/// `rings` around a box with corners of `radius` and a border `border` wide, while `visible`: put them last in the
/// box. GPUI places a box's absolute children inside its border, so the rings are moved out by it.
pub(crate) fn focus_rings(visible: bool, radius: Pixels, border: f32, rings: &[Ring]) -> Vec<Div> {
    if !visible {
        return Vec::new();
    }
    rings
        .iter()
        .map(|ring| focus::outline(radius - px(border), ring.width, ring.offset + border, ring.color))
        .collect()
}

/// One of Lucide's icons as a bare `svg`, for colors that [`crate::Icon`] cannot take (`group_hover`). Give it a size
/// and a `text_color`.
pub(crate) fn icon_svg(name: IconName) -> Svg {
    svg()
        .path(format!("{PREFIX}icons/{}.svg", name.file_name()))
        .flex_none()
}

/// A transition that gives only `duration`: framer-motion eases it in and out. The same as [`Tween::ease_in_out`].
pub(crate) const fn tween(duration: f32) -> Tween {
    Tween::ease_in_out(duration)
}

/// Tailwind's `animate-pulse` at `t` (0 to 1) of its 2 seconds: the opacity, down to 0.5 halfway.
pub(crate) fn pulse(t: f32) -> f32 {
    keyframes(&[1., 0.5, 1.], t, Easing::CubicBezier(0.4, 0., 0.6, 1.))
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
    fn a_delayed_cycle_lags_behind_by_its_delay() {
        assert!((delayed(0.5, 2., 0.5) - 0.25).abs() < 1e-6);
        assert!((delayed(0.1, 2., 0.5) - 0.85).abs() < 1e-6);
    }
}
