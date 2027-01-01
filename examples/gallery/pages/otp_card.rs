// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use egpui::tailwind::{NEUTRAL_200, NEUTRAL_400, NEUTRAL_500, NEUTRAL_800};
use egpui::{ActiveTheme, OtpCard, TailwindText};
use gpui::{AnyView, App, Context, Entity, FontWeight, Window, div, prelude::*, px, rgb};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| OtpCardPage::new(window, cx)).into()
}

struct OtpCardPage {
    card: Entity<OtpCard>,
}

impl OtpCardPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let card = cx.new(|cx| {
            OtpCard::new(window, cx).on_complete(|code, _, cx| {
                let right = code == "11111";
                let wait = cx.background_executor().timer(Duration::from_millis(900));
                cx.background_spawn(async move {
                    wait.await;
                    right
                })
            })
        });
        Self { card }
    }
}

impl Render for OtpCardPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (text, code) = if cx.theme().is_dark() {
            (NEUTRAL_400, NEUTRAL_200)
        } else {
            (NEUTRAL_500, NEUTRAL_800)
        };
        let code = |digits: &'static str| {
            div()
                .font_weight(FontWeight::MEDIUM)
                .tw_tabular_nums()
                .text_color(rgb(code))
                .child(digits)
        };
        // easyui.site's demo (`otp-card.demo.tsx`).
        div()
            .w_full()
            .max_w(px(448.))
            .mx_auto()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .px_4()
            .py_8()
            .child(self.card.clone())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .tw_text_xs()
                    .text_color(rgb(text))
                    .child("Try ")
                    .child(code("11111"))
                    .child(" for success or ")
                    .child(code("22222"))
                    .child(" for error"),
            )
    }
}
