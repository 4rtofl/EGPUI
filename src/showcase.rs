//! What the showcase components share: ids for their parts, a CSS `scale` drawn with padding and margin, and CSS's
//! `ease`. framer-motion's `whileHover` and `whileTap` scales are [`crate::pointer::Pointer::scale`].

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, SharedString, Size, Styled, Window, px,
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
