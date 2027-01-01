// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, Skeleton, SkeletonAvatar, SkeletonReveal, SkeletonText, tailwind};
use gpui::{
    AnyView, App, Context, FontWeight, Hsla, Window, div, linear_color_stop, linear_gradient, prelude::*, px, rgb,
};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SkeletonPage { loading: false }).into()
}

struct SkeletonPage {
    loading: bool,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for SkeletonPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();

        let toggle = div()
            .id("toggle")
            .h_8()
            .px_4()
            .flex()
            .items_center()
            .rounded(theme.rounded_lg())
            .bg(hsla(if dark { tailwind::WHITE } else { tailwind::NEUTRAL_900 }))
            .text_color(hsla(if dark { tailwind::NEUTRAL_900 } else { tailwind::WHITE }))
            .tw_text_xs()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(|button| button.opacity(0.9))
            .on_click(cx.listener(|page, _, _, cx| {
                page.loading = !page.loading;
                cx.notify();
            }))
            .child(if self.loading {
                "Show real content (un-blur & rise)"
            } else {
                "Simulate loading skeleton"
            });

        let skeleton = div()
            .flex()
            .items_center()
            .gap_3()
            .child(SkeletonAvatar::new("avatar").size(48.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Skeleton::new("title").h_4().w_2_3())
                    .child(SkeletonText::new("lines").lines(2)),
            );

        let content = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .size_12()
                    .flex_none()
                    .rounded_full()
                    .bg(linear_gradient(
                        45.,
                        linear_color_stop(hsla(tailwind::VIOLET_500), 0.),
                        linear_color_stop(hsla(tailwind::INDIGO_500), 1.),
                    ))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(hsla(tailwind::WHITE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tw_text_sm()
                    .child("EU"),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .tw_text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary)
                            .child("EasyUI Studio"),
                    )
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(theme.text_muted)
                            .child("Lead Design Engineer • Batch 2"),
                    )
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(theme.text_secondary)
                            .mt_1()
                            .child("Loaded state with gentle un-blur"),
                    ),
            );

        div().w_full().flex().justify_center().child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_6()
                .p_4()
                .w_full()
                .max_w(px(448.))
                .child(toggle)
                .child(
                    div()
                        .w_full()
                        .rounded(theme.rounded_2xl())
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.bg)
                        .p_5()
                        .tw_shadow_xs()
                        .child(
                            SkeletonReveal::new("reveal")
                                .loading(self.loading)
                                .skeleton(skeleton)
                                .child(content),
                        ),
                ),
        )
    }
}
