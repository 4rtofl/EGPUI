// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::tailwind::{RED_300, RED_400};
use egpui::{ActiveTheme, GooeyMenu, GooeyMenuAlign, GooeyOptionColor, Icon, IconName};
use gpui::{AnyView, App, Hsla, SharedString, Window, div, prelude::*, px, rgb, white};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GooeyMenuPage).into()
}

struct GooeyMenuPage;

const PROFILE_OPTIONS: [&str; 5] = [
    "Profile",
    "Settings",
    "Privacy and Security",
    "Notifications",
    "Log out",
];

fn option_color(option: &SharedString, _: usize) -> Option<GooeyOptionColor> {
    (option.as_ref() == "Log out").then(|| GooeyOptionColor {
        text: rgb(RED_400).into(),
        hover: rgb(RED_300).into(),
    })
}

impl Render for GooeyMenuPage {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let pill: Hsla = if theme.is_dark() { theme.surface } else { gpui::black() };
        // EasyUI's demo uses lucide's UserRound, which EGPUI's icons do not have yet.
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .justify_center()
            .gap_x_12()
            .gap_y_8()
            .px_6()
            .py_10()
            .child(div().w(px(306.)).child(GooeyMenu::new("gooey-default")))
            .child(
                div().w(px(232.)).child(
                    div().min_h(px(320.)).child(
                        GooeyMenu::new("gooey-profile")
                            .width(px(232.))
                            .options(PROFILE_OPTIONS)
                            .option_color(option_color)
                            .trigger(
                                div()
                                    .size(px(44.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .bg(pill)
                                    .child(Icon::new(IconName::UserRound).size(px(24.)).color(white())),
                            )
                            .trigger_radius(px(22.)),
                    ),
                ),
            )
            .child(
                div().w(px(232.)).child(
                    div().flex().min_h(px(320.)).justify_end().child(
                        GooeyMenu::new("gooey-compact")
                            .width(px(232.))
                            .align(GooeyMenuAlign::End)
                            .options(PROFILE_OPTIONS)
                            .option_color(option_color)
                            .trigger(
                                div()
                                    .w(px(156.))
                                    .h(px(44.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .tw_text_sm()
                                    .text_color(white())
                                    .child(Icon::new(IconName::UserRound).size(px(18.)).color(white()))
                                    .child("My account")
                                    .child(Icon::new(IconName::ChevronDown).size(px(16.)).color(white())),
                            )
                            .trigger_radius(px(12.)),
                    ),
                ),
            )
    }
}
