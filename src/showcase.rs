//! What the showcase components share: ids for their parts, framer-motion's `whileHover` and `whileTap` scales,
//! CSS's `ease` and letter-spacing.

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, Entity, Font, GlobalElementId, Hsla, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, MouseButton, ParentElement, Pixels, Rgba, SharedString, Size, Stateful,
    StatefulInteractiveElement, Styled, TextRun, Window, canvas, div, px,
};

use crate::motion::{self, Easing, Spring, Transition, Tween};

/// The id of a part of the element `id`.
pub(crate) fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// Tailwind's `transition-*` utilities, which ease with `cubic-bezier(0.4, 0, 0.2, 1)`, over `seconds` (150ms when
/// no `duration-*` is given).
pub(crate) fn tailwind_transition(seconds: f32) -> Tween {
    Tween::new(seconds, Easing::CubicBezier(0.4, 0., 0.2, 1.))
}

#[derive(Clone, Copy, Default)]
pub(crate) struct PointerState {
    hovered: bool,
    pressed: bool,
    size: Size<Pixels>,
}

/// Whether the pointer is over an element and pressing it, and the element's size, as of the last frame.
#[derive(Clone)]
pub(crate) struct Pointer {
    state: Entity<PointerState>,
    pub hovered: bool,
    pub pressed: bool,
    pub size: Size<Pixels>,
}

/// The [`Pointer`] kept under `key`.
pub(crate) fn pointer(window: &mut Window, cx: &mut App, key: ElementId) -> Pointer {
    let state = window.use_keyed_state(key, cx, |_, _| PointerState::default());
    let PointerState { hovered, pressed, size } = *state.read(cx);
    Pointer {
        state,
        hovered,
        pressed,
        size,
    }
}

impl Pointer {
    /// Follows the pointer over `element` (which must be `relative` or `absolute`): hovered while over it, pressed
    /// while the left button went down on it and is not yet up. Also measures it. This sets `element`'s hover
    /// listener.
    pub fn track(&self, element: Stateful<Div>) -> Stateful<Div> {
        let (hover, down, up, up_out, measure) = (
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
        );
        element
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |state, cx| {
                    state.hovered = *hovered;
                    cx.notify();
                })
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down.update(cx, |state, cx| {
                    state.pressed = true;
                    cx.notify();
                })
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&up, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release(&up_out, cx))
            .child(
                canvas(
                    move |bounds, _, cx| measure.update(cx, |state, _| state.size = bounds.size),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
    }

    /// framer-motion's `whileHover` and `whileTap` scales: `tap` while pressed, `hover` while hovered, otherwise 1,
    /// moving there with `transition`.
    pub fn scale(
        &self,
        window: &mut Window,
        cx: &mut App,
        key: ElementId,
        hover: f32,
        tap: f32,
        transition: impl Into<Transition>,
    ) -> f32 {
        let target = if self.pressed {
            tap
        } else if self.hovered {
            hover
        } else {
            1.
        };
        motion::animate(window, cx, key, target, transition)
    }
}

fn release(state: &Entity<PointerState>, cx: &mut App) {
    state.update(cx, |state, cx| {
        if state.pressed {
            state.pressed = false;
            cx.notify();
        }
    });
}

/// Draws `element` (of `size`, and `padding` inside its border) `scale` times as large about its center, as a CSS
/// `scale` would: its padding grows by as much as its margin shrinks, so the elements around it keep their places.
/// Its text keeps its size.
pub(crate) fn scale_box<E: Styled>(element: E, scale: f32, size: Size<Pixels>, padding: Size<Pixels>) -> E {
    let dx = size.width * (scale - 1.) / 2.;
    let dy = size.height * (scale - 1.) / 2.;
    element
        .px((padding.width + dx).max(px(0.)))
        .py((padding.height + dy).max(px(0.)))
        .mx(-dx)
        .my(-dy)
}

/// Monospaced `text` with `tracking` (a fraction of `font_size`) after each character, as CSS's letter-spacing.
pub(crate) fn tracked_mono(text: &str, font_size: f32, tracking: f32) -> Div {
    let space = font_size * 0.6;
    div().flex().children(text.chars().map(|char| {
        let cell = div().flex_none().mr(px(font_size * tracking));
        if char == ' ' {
            cell.w(px(space)).into_any_element()
        } else {
            cell.child(char.to_string()).into_any_element()
        }
    }))
}

/// `text` in `font` with `tracking` (a fraction of `font_size`) after each character, as CSS's letter-spacing. Its
/// spaces are as wide as `font`'s.
pub(crate) fn tracked_text(window: &mut Window, text: &str, font: Font, font_size: f32, tracking: f32) -> Div {
    let run = TextRun {
        len: 1,
        font,
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let space = window
        .text_system()
        .shape_line(" ".into(), px(font_size), &[run], None)
        .width;
    div().flex().children(text.chars().map(|char| {
        let cell = div().flex_none().mr(px(font_size * tracking));
        if char == ' ' {
            cell.w(space).into_any_element()
        } else {
            cell.child(char.to_string()).into_any_element()
        }
    }))
}

/// Lays out and draws its child with a rem size of `rem`.
pub(crate) struct RemScaled {
    pub rem: Pixels,
    pub child: AnyElement,
}

impl IntoElement for RemScaled {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for RemScaled {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout = window.with_rem_size(Some(self.rem), |window| self.child.request_layout(window, cx));
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        window.with_rem_size(Some(self.rem), |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_rem_size(Some(self.rem), |window| self.child.paint(window, cx));
    }
}

/// Tailwind's `animate-pulse` at `delta` of its 2s loop: the opacity goes down to half and back.
pub(crate) fn pulse_opacity(delta: f32) -> f32 {
    let half = 1. - (2. * delta - 1.).abs();
    1. - 0.5 * Easing::CubicBezier(0.4, 0., 0.6, 1.).apply(half)
}

/// framer-motion's spring for `{ type: "spring", duration, bounce }` with `bounce` above 0: the damping ratio is
/// `1 - bounce`, and the stiffness makes the oscillation fall to 0.001 of its size by `duration` seconds. This is the
/// root framer-motion's `findSpring` looks for, solved exactly as the animations start at rest. The mass is 1.
pub(crate) fn duration_spring(duration: f32, bounce: f32) -> Spring {
    let ratio = (1. - bounce).clamp(0.05, 0.999);
    let duration = duration.clamp(0.01, 10.);
    let frequency = -(0.001 * (1. - ratio * ratio).sqrt() / ratio).ln() / (ratio * duration);
    Spring::new(frequency * frequency, 2. * ratio * frequency, 1.)
}

/// The color at `t` of a gradient with `stops` (offset, straight RGBA), mixed as CSS mixes them, premultiplied.
pub(crate) fn gradient_at(stops: &[(f32, [f32; 4])], t: f32) -> Rgba {
    let index = stops
        .iter()
        .position(|(offset, _)| *offset >= t)
        .unwrap_or(stops.len() - 1);
    let (a, b) = if index == 0 {
        (stops[0], stops[0])
    } else {
        (stops[index - 1], stops[index])
    };
    let f = if b.0 > a.0 {
        ((t - a.0) / (b.0 - a.0)).clamp(0., 1.)
    } else {
        1.
    };
    let alpha = a.1[3] + (b.1[3] - a.1[3]) * f;
    let channel = |i: usize| {
        let premultiplied = a.1[i] * a.1[3] + (b.1[i] * b.1[3] - a.1[i] * a.1[3]) * f;
        if alpha > 0. { premultiplied / alpha } else { 0. }
    };
    Rgba {
        r: channel(0),
        g: channel(1),
        b: channel(2),
        a: alpha,
    }
}

#[cfg(test)]
mod tests {
    use super::{duration_spring, gradient_at};

    #[test]
    fn a_duration_spring_settles_by_its_duration() {
        let spring = duration_spring(0.9, 0.18);
        let frequency = spring.stiffness.sqrt();
        let ratio = spring.damping / (2. * frequency);
        assert!((ratio - 0.82).abs() < 1e-4);
        // framer-motion's envelope at the duration: 0.001 - ratio / sqrt(1 - ratio^2) * e^(-ratio * frequency * duration)
        let envelope = 0.001 - ratio / (1. - ratio * ratio).sqrt() * (-ratio * frequency * 0.9).exp();
        assert!(envelope.abs() < 1e-6);
        assert!((spring.stiffness - 96.97).abs() < 0.1);
    }

    #[test]
    fn mixes_gradient_stops_premultiplied() {
        let stops = [(0., [1., 0., 0., 1.]), (1., [0., 0., 1., 0.])];
        let middle = gradient_at(&stops, 0.5);
        // A stop with no alpha lends no color.
        assert!((middle.r - 1.).abs() < 1e-4 && middle.b.abs() < 1e-4);
        assert!((middle.a - 0.5).abs() < 1e-4);
    }
}
