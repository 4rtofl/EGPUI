// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, AnimatedTabs, TabItem};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AnimatedTabsPage).into()
}

struct AnimatedTabsPage;

impl Render for AnimatedTabsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let content = |text: &'static str| {
            div()
                .tw_text_xs()
                .text_color(theme.text_secondary)
                .p_4()
                .bg(theme.surface_raised)
                .rounded(theme.rounded_xl())
                .border_1()
                .border_color(theme.border)
                .child(text)
        };
        div().py_8().flex().flex_col().items_center().justify_center().child(
            AnimatedTabs::new("animated-tabs")
                .tabs([
                    TabItem::new("tab1", "Overview").content(content("Overview metrics & telemetry")),
                    TabItem::new("tab2", "Integration").content(content("Next.js App Router setup")),
                    TabItem::new("tab3", "Security").content(content("Zero external runtime network dependencies")),
                ])
                .default_tab("tab1"),
        )
    }
}
