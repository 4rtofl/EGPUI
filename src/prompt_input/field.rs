// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The composer's text field box: it glides to the height of what it holds, as the lines come and go (`spring` 0.34s,
//! no bounce), up to a tallest height, and stays at its first height until it has measured them.
//!
//! [`PromptField`] holds any element: the composer's own [`crate::TextInput`] in its padding, or the app's field. The
//! element is laid out at its own height from the top of the box, which cuts what does not fit; it scrolls itself.

use gpui::{AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div, px};

use crate::layout;
use crate::motion::{self, Spring};
use crate::pressable::child_id;

/// A text field's box. See the [module](self).
#[derive(IntoElement)]
pub struct PromptField {
    id: ElementId,
    content: AnyElement,
    min_height: Pixels,
    max_height: Option<Pixels>,
    spring: Spring,
    animated: bool,
}

impl PromptField {
    /// The box of `content`, which `id` tells apart from the other boxes.
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            content: content.into_any_element(),
            min_height: px(40.),
            max_height: None,
            spring: Spring::from_duration(0.34, 0.),
            animated: true,
        }
    }

    /// The height before the content has been measured (40px), which is its first height.
    pub fn min_height(mut self, height: Pixels) -> Self {
        self.min_height = height;
        self
    }

    /// The tallest the box grows; the content is cut below that. By default it has none.
    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }

    /// The spring the height moves by.
    pub fn spring(mut self, spring: Spring) -> Self {
        self.spring = spring;
        self
    }

    /// Whether the height glides (`true`), or takes the content's at once (where the OS asks for less motion).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

impl RenderOnce for PromptField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let measured = window.use_keyed_state(child_id(&self.id, "measured"), cx, |_, _| None::<Pixels>);
        let height = match *measured.read(cx) {
            Some(measured) => {
                let target = self.max_height.map_or(measured, |max| measured.min(max));
                if self.animated {
                    px(motion::animate(
                        window,
                        cx,
                        child_id(&self.id, "height"),
                        f32::from(target),
                        self.spring,
                    ))
                } else {
                    target
                }
            }
            None => self.min_height,
        };
        let measure = layout::write_bounds(&measured, |measured, bounds| {
            layout::set(measured, Some(bounds.size.height))
        });
        div().relative().overflow_hidden().h(height).child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .child(measure)
                .child(self.content),
        )
    }
}
