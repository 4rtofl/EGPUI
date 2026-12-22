// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, PeekCard};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PeekCardPage).into()
}

struct PeekCardPage;

impl Render for PeekCardPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .py_12()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                // EasyUI's sample payment is the card's data by default.
                PeekCard::new("payment").child(
                    div()
                        .id("payment-trigger")
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_3()
                        .py_1p5()
                        .rounded(theme.rounded_lg())
                        .bg(theme.surface_raised)
                        .border_1()
                        .border_color(theme.border)
                        .hover(|style| style.bg(theme.surface).border_color(theme.border_hover))
                        .tw_text_xs()
                        .font_family(theme.font_mono.clone())
                        .text_color(theme.text_primary)
                        .child("Hover over: Payment #3948"),
                ),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(theme.text_subtle)
                    .child("Contextual preview card emerging smoothly from trigger element"),
            )
    }
}
