//! What the components of EasyUI's Buttons group keep between frames to move: whether the pointer is over them or
//! pressing them, and the bounds they were last drawn at (for framer-motion's `whileHover` and `whileTap`, and for
//! motions that follow the pointer).

use gpui::{Div, ElementId, Styled, div, relative};

/// The child of `id` named `name`: the key of one state or one motion of the component `id` names.
pub(crate) fn child_id(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// An absolute layer that covers its parent scaled by `scale` about the parent's center: CSS's `transform: scale()`
/// for the grounds, borders and shadows of a component, which GPUI cannot transform.
pub(crate) fn scaled(scale: f32) -> Div {
    let inset = relative((1. - scale) / 2.);
    div().absolute().top(inset).bottom(inset).left(inset).right(inset)
}
