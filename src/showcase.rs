//! What the showcase components share: ids for their parts, a CSS `scale` drawn with padding and margin, CSS's
//! `ease` and letter-spacing. framer-motion's `whileHover` and `whileTap` scales are [`crate::pointer::Pointer::scale`].

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, FocusHandle, Font, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, Rgba, SharedString, Size, Styled, TextRun, Window, div, px,
};

use crate::motion::Easing;

/// The id of a part of the element `id`.
pub(crate) fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// The focus handle of a `<button>`, a link or an element with `tabIndex={0}`, kept under `key`: Tab stops on the
/// element it tracks, and a click on it focuses it.
pub(crate) fn tab_stop(window: &mut Window, cx: &mut App, key: ElementId) -> FocusHandle {
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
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
    use super::gradient_at;

    #[test]
    fn mixes_gradient_stops_premultiplied() {
        let stops = [(0., [1., 0., 0., 1.]), (1., [0., 0., 1., 0.])];
        let middle = gradient_at(&stops, 0.5);
        // A stop with no alpha lends no color.
        assert!((middle.r - 1.).abs() < 1e-4 && middle.b.abs() < 1e-4);
        assert!((middle.a - 0.5).abs() < 1e-4);
    }
}
