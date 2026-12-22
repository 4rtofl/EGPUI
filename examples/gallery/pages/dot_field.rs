// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, DotField};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DotFieldPage).into()
}

struct DotFieldPage;

impl Render for DotFieldPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .relative()
            .w_full()
            .h(px(280.))
            .rounded(theme.rounded_xl())
            .overflow_hidden()
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .child(
                DotField::new("dot-field")
                    .dot_radius(1.2)
                    .dot_spacing(20.)
                    .gradient_from(rgb(0x818cf8))
                    .gradient_to(rgb(0xc084fc)),
            )
    }
}
