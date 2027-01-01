// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::chart::{ChartCard, SegmentedControl, full_format};
use egpui::{BarChart, BarChartVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

use super::chart_demo_data::{chart_bars, chart_series};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BarChartPage {
        variant: BarChartVariant::Grouped,
    })
    .into()
}

struct BarChartPage {
    variant: BarChartVariant,
}

impl Render for BarChartPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(768.)).child(
            ChartCard::new("Requests by platform")
                .description("Monthly volume, last 12 months")
                .actions(
                    SegmentedControl::new("bar-layout", self.variant)
                        .option(BarChartVariant::Grouped, "Grouped")
                        .option(BarChartVariant::Stacked, "Stacked")
                        .on_change(cx.listener(|this, variant: &BarChartVariant, _, cx| {
                            this.variant = *variant;
                            cx.notify();
                        })),
                )
                .child(
                    BarChart::new("requests")
                        .data(chart_bars())
                        .series(chart_series())
                        .variant(self.variant)
                        .height(260.)
                        .format_value(|n| format!("{} req", full_format(n))),
                ),
        )
    }
}
