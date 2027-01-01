// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use egpui::TailwindText;
use egpui::{ActiveTheme, CursorFollower, motion::Easing, tailwind::EMERALD_400};
use gpui::{Animation, AnimationExt, AnyView, App, Context, FontWeight, Window, div, prelude::*, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CursorFollowerPage).into()
}

struct CursorFollowerPage;

impl Render for CursorFollowerPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        // `animate-pulse`: opacity 1, 0.5 at the middle, 1, over 2s.
        let pulse = div().size_1p5().rounded_full().bg(rgb(EMERALD_400)).with_animation(
            "pulse",
            Animation::new(Duration::from_secs(2))
                .repeat()
                .with_easing(|t| Easing::CubicBezier(0.4, 0., 0.6, 1.).apply(t)),
            |dot, delta| dot.opacity(1. - 0.5 * (1. - (2. * delta - 1.).abs())),
        );
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .child(CursorFollower::new("follower"))
            .child(
                // taffy lays out a flex box under `max_w` at the wider width first and keeps the text's height from
                // then, so the card is a flex box at full width inside a block that has the `max_w`.
                div().max_w(gpui::rems(28.)).w_full().child(
                div()
                    .w_full()
                    .p_8()
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .text_center()
                    .child(
                        div()
                            // The badge is `inline-flex` on a line of the card's 16px text: on that line's baseline it
                            // sits 1.5px down.
                            .mt(gpui::px(1.5))
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_1()
                            .rounded_full()
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .tw_text_xs()
                            .text_color(theme.text_secondary)
                            .font_family(theme.font_mono.clone())
                            .child(pulse)
                            .child("Spring Tracked (stiffness: 450, damping: 32)"),
                    )
                    .child(
                        div()
                            .tw_text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary)
                            .child("Interactive Follower Stage"),
                    )
                    .child(div().tw_text_xs().text_color(theme.text_muted).line_height(gpui::relative(1.625)).child(
                        "Move your pointer across this page to experience fluid spring-damped momentum and velocity scaling.",
                    )),
                ),
            )
    }
}
