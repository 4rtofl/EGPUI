// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, ScrambleTrigger, TextScrambleDecoder};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TextScrambleDecoderPage).into()
}

struct TextScrambleDecoderPage;

impl Render for TextScrambleDecoderPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .child(
                TextScrambleDecoder::new("decoder", "EASYUI.REGISTRY.SYNCED")
                    .trigger(ScrambleTrigger::Manual)
                    .duration(1000.),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(cx.theme().text_subtle)
                    .child("Replay the controlled decode sequence."),
            )
    }
}
