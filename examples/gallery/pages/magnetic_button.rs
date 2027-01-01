// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{Icon, IconName, MagneticButton, MagneticButtonSize, MagneticButtonVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MagneticButtonPage).into()
}

struct MagneticButtonPage;

impl Render for MagneticButtonPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                MagneticButton::new("magnetic")
                    .variant(MagneticButtonVariant::Primary)
                    .size(MagneticButtonSize::Lg)
                    .strength(0.4)
                    .child("Magnetic Button")
                    .child(Icon::new(IconName::Sparkles).color(rgb(0xececec))),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(rgb(0x6f6f6f))
                    .child("Hover cursor around button to test magnetic pull"),
            )
    }
}
