// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::FunnelChart;
use egpui::chart::{ChartCard, full_format};
use gpui::{AnyView, App, Window, div, prelude::*, px};

use super::chart_demo_data::dashboard_funnel;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| FunnelChartPage).into()
}

struct FunnelChartPage;

impl Render for FunnelChartPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(512.)).min_w_0().child(
            ChartCard::new("Signup funnel")
                .description("Visit to paid, last 30 days")
                .child(
                    FunnelChart::new("signup")
                        .stages(dashboard_funnel())
                        .format_value(full_format),
                ),
        )
    }
}
