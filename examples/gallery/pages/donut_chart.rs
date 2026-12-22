// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::chart::{ChartCard, SegmentedControl, full_format};
use egpui::{DonutChart, DonutChartVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

use super::chart_demo_data::chart_donut;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DonutChartPage {
        variant: DonutChartVariant::Donut,
    })
    .into()
}

struct DonutChartPage {
    variant: DonutChartVariant,
}

impl Render for DonutChartPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(448.)).child(
            ChartCard::new("Spend by service")
                .description("This billing period")
                .actions(
                    SegmentedControl::new("donut-style", self.variant)
                        .option(DonutChartVariant::Donut, "Donut")
                        .option(DonutChartVariant::Semi, "Gauge")
                        .on_change(cx.listener(|this, variant: &DonutChartVariant, _, cx| {
                            this.variant = *variant;
                            cx.notify();
                        })),
                )
                .child(
                    DonutChart::new("spend")
                        .data(chart_donut())
                        .variant(self.variant)
                        .center_label("Total spend")
                        .format_value(|n| format!("${}", full_format(n))),
                ),
        )
    }
}
