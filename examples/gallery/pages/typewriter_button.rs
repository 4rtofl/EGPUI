// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, TypewriterButton, TypewriterButtonVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TypewriterButtonPage).into()
}

struct TypewriterButtonPage;

impl Render for TypewriterButtonPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .p_8()
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .max_w_full()
                    .tw_shadow_md()
                    .child(
                        TypewriterButton::new("add", "npx easyui add button")
                            .variant(TypewriterButtonVariant::Primary)
                            .char_duration(65),
                    )
                    .child(
                        TypewriterButton::new("push", "git push origin main")
                            .variant(TypewriterButtonVariant::Secondary)
                            .char_duration(50),
                    ),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(theme.text_subtle)
                    .child("Click buttons to test typewriter text reveal + Web Audio mechanical clicks"),
            )
    }
}
