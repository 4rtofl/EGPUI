// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, DockItem, FloatingActionDock, IconName};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| FloatingActionDockPage).into()
}

struct FloatingActionDockPage;

impl Render for FloatingActionDockPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_10()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                FloatingActionDock::new("floating-action-dock")
                    .items([
                        DockItem::new("1", "VS Code", IconName::CodeXml),
                        DockItem::new("2", "Terminal", IconName::Terminal),
                        DockItem::new("3", "AI Pilot", IconName::Sparkles),
                        DockItem::new("4", "Security", IconName::ShieldCheck),
                    ])
                    .active_id("1"),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(cx.theme().text_subtle)
                    .child("Hover icons to test magnification curve"),
            )
    }
}
