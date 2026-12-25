// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, SpotlightCard};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*, px, relative, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SpotlightCardPage).into()
}

struct SpotlightCardPage;

impl Render for SpotlightCardPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div().py_8().flex().justify_center().child(
            SpotlightCard::new("spotlight")
                .w_full()
                .max_w(px(448.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .mb_3()
                        .child(div().size_2().rounded_full().bg(rgb(0xffffff)))
                        .child(
                            div()
                                .tw_text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .child("Spotlight Shader"),
                        ),
                )
                .child(
                    div()
                        .tw_text_xs()
                        .line_height(relative(1.625))
                        .text_color(theme.text_secondary)
                        .mb_4()
                        .child("Pointer-aware radial illumination calculating Euclidean coordinates in real time."),
                )
                .child(
                    div()
                        .p_3()
                        .rounded(theme.rounded_lg())
                        .bg(theme.surface_raised)
                        .border_1()
                        .border_color(theme.border)
                        .tw_text_xs()
                        .font_family(theme.font_mono.clone())
                        .text_color(theme.text_secondary)
                        .child("Coordinates: Hardware Accelerated"),
                ),
        )
    }
}
