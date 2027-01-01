// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, IconName, SmallFloatingDock, SmallFloatingDockItem, SmallFloatingDockPosition};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SmallFloatingDockPage).into()
}

struct SmallFloatingDockPage;

impl Render for SmallFloatingDockPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .child(
                // `w-full max-w-md`: the demo's root has no width, so on easyui.site the box is only as wide as its
                // text.
                div()
                    .relative()
                    .max_w(px(448.))
                    .h(px(144.))
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .tw_shadow_md()
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(theme.text_subtle)
                            .child("Hover proximity to expand actions"),
                    )
                    .child(
                        SmallFloatingDock::new("small-floating-dock")
                            .position(SmallFloatingDockPosition::BottomCenter)
                            .items([
                                SmallFloatingDockItem::new("1", IconName::Sparkles, "AI Pilot"),
                                SmallFloatingDockItem::new("2", IconName::Terminal, "Terminal"),
                                SmallFloatingDockItem::new("3", IconName::CodeXml, "Code"),
                                SmallFloatingDockItem::new("4", IconName::ShieldCheck, "Security").badge(4),
                            ]),
                    ),
            )
    }
}
