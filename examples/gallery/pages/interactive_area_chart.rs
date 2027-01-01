// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, InteractiveAreaChart, Theme};
use gpui::{AnyView, App, Window, div, prelude::*, px, rgba};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| InteractiveAreaChartPage).into()
}

struct InteractiveAreaChartPage;

impl Render for InteractiveAreaChartPage {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme: &Theme = cx.theme();
        // The demo's card: `rounded-2xl border border-[var(--border)] bg-card p-3 sm:p-6 shadow-xs`.
        div()
            .flex()
            .flex_col()
            .items_center()
            .p_4()
            .w_full()
            .max_w(px(672.))
            .child(
                div()
                    .w_full()
                    .rounded(theme.rounded_2xl())
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.surface)
                    .p_6()
                    .shadow(vec![egpui::theme::shadow(0., 1., 2., 0., rgba(0x0000000d).into())])
                    .child(
                        InteractiveAreaChart::new("portfolio")
                            .title("Portfolio Valuation")
                            .height(260.)
                            .default_range("30D"),
                    ),
            )
    }
}
