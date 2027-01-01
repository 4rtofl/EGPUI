// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Dot Field (<https://easyui.site/components/dot-field>): a still grid of small dots, colored by a linear
//! gradient from the top left corner to the bottom right one. It fills its parent.
//!
//! # Differences from EasyUI
//!
//! - Instead of being drawn once on a `<canvas>`, the dots are drawn every time as quads with rounded corners in the
//!   paint of `gpui::canvas`. A dot takes the gradient's color at its center (within one dot the gradient's color
//!   hardly differs).
//! - The colors take `Hsla` instead of CSS strings.

use gpui::{
    App, ContentMask, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, Rgba, Styled, Window, canvas, div,
    point, prelude::*, px,
};

use crate::canvas_2d::{self, Mix, gradient_at};

/// A still grid of dots in a gradient, as a background: put it in a parent with a size.
///
/// ```no_run
/// use egpui::DotField;
/// use gpui::{ParentElement, Styled};
/// # fn view() -> impl gpui::IntoElement {
/// gpui::div().h_64().child(DotField::new("dots").dot_spacing(20.))
/// # }
/// ```
#[derive(IntoElement)]
pub struct DotField {
    id: ElementId,
    dot_radius: f32,
    dot_spacing: f32,
    gradient_from: Hsla,
    gradient_to: Hsla,
}

impl DotField {
    /// A field of 1.5px dots 14px apart, white at 12% fading to 4%.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            dot_radius: 1.5,
            dot_spacing: 14.,
            gradient_from: canvas_2d::rgba(0xffffff, 0.12).into(),
            gradient_to: canvas_2d::rgba(0xffffff, 0.04).into(),
        }
    }

    /// The size of a dot: EasyUI draws it with half of this as its radius.
    pub fn dot_radius(mut self, radius: f32) -> Self {
        self.dot_radius = radius;
        self
    }

    /// The room between two dots; a dot and its neighbour's centers are `dot_radius + dot_spacing` apart.
    pub fn dot_spacing(mut self, spacing: f32) -> Self {
        self.dot_spacing = spacing;
        self
    }

    /// The color at the top left corner.
    pub fn gradient_from(mut self, color: impl Into<Hsla>) -> Self {
        self.gradient_from = color.into();
        self
    }

    /// The color at the bottom right corner.
    pub fn gradient_to(mut self, color: impl Into<Hsla>) -> Self {
        self.gradient_to = color.into();
        self
    }
}

/// The centers of the dots in a `width` × `height` field, row by row, and the radius they are drawn with: as many
/// whole steps of `dot_radius + dot_spacing` as fit, centered.
pub(crate) fn dot_centers(width: f32, height: f32, dot_radius: f32, dot_spacing: f32) -> (Vec<(f32, f32)>, f32) {
    let step = dot_radius + dot_spacing;
    if step <= 0. || width <= 0. || height <= 0. {
        return (Vec::new(), 0.);
    }
    let cols = (width / step).floor() as usize;
    let rows = (height / step).floor() as usize;
    let pad_x = (width % step) / 2.;
    let pad_y = (height % step) / 2.;
    let centers = (0..rows)
        .flat_map(|row| {
            (0..cols).map(move |col| {
                (
                    pad_x + col as f32 * step + step / 2.,
                    pad_y + row as f32 * step + step / 2.,
                )
            })
        })
        .collect();
    (centers, dot_radius / 2.)
}

impl RenderOnce for DotField {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            dot_radius,
            dot_spacing,
            gradient_from,
            gradient_to,
            ..
        } = self;
        let stops = [(0., Rgba::from(gradient_from)), (1., Rgba::from(gradient_to))];
        div().id(self.id).relative().size_full().overflow_hidden().child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    let (centers, radius) = dot_centers(width, height, dot_radius, dot_spacing);
                    // `createLinearGradient(0, 0, width, height)`: a point's place along the diagonal.
                    let diagonal = width * width + height * height;
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        for (x, y) in centers {
                            let color = gradient_at(&stops, (x * width + y * height) / diagonal, Mix::Straight);
                            canvas_2d::circle(
                                window,
                                point(bounds.origin.x + px(x), bounds.origin.y + px(y)),
                                radius,
                                Hsla::from(color),
                            );
                        }
                    });
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_are_centered_in_the_room_left_over() {
        // 100px of 15.5px steps: 6 dots and 7px left, 3.5px on each side.
        let (centers, radius) = dot_centers(100., 31., 1.5, 14.);
        assert_eq!(radius, 0.75);
        assert_eq!(centers.len(), 6 * 2);
        assert!((centers[0].0 - (3.5 + 7.75)).abs() < 1e-4);
        assert!((centers[5].0 - (3.5 + 5. * 15.5 + 7.75)).abs() < 1e-4);
    }
}
