// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::LiveLineChart;
use egpui::chart::ChartCard;
use gpui::{AnyView, App, Window, div, prelude::*, px};

use super::chart_demo_data::{dashboard_live_initial, dashboard_live_source};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| LiveLineChartPage).into()
}

struct LiveLineChartPage;

impl Render for LiveLineChartPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(768.)).min_w_0().child(
            ChartCard::new("Requests per second")
                .description("Live from the edge network. Hover to pause and inspect.")
                .child(
                    LiveLineChart::new("rps")
                        .source(dashboard_live_source)
                        .initial(dashboard_live_initial())
                        .unit("req/s")
                        .height(240.),
                ),
        )
    }
}
