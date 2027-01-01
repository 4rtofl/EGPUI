// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{MorphingShapeLoader, ShapeKind};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MorphingShapeLoaderPage).into()
}

struct MorphingShapeLoaderPage;

impl Render for MorphingShapeLoaderPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().py_12().flex().flex_col().items_center().justify_center().child(
            MorphingShapeLoader::new("morphing-shape-loader")
                .size(px(160.))
                .shapes([
                    ShapeKind::Circle,
                    ShapeKind::Square,
                    ShapeKind::Triangle,
                    ShapeKind::Hexagon,
                    ShapeKind::Star,
                    ShapeKind::Pentagon,
                ])
                .duration(1.4)
                .stroke_width(0.06),
        )
    }
}
