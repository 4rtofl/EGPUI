// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::chart::{ChartCard, SegmentedControl};
use egpui::{ActivityHeatmap, HeatmapMode};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

use super::chart_demo_data::{chart_days, chart_matrix};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ActivityHeatmapPage {
        mode: HeatmapMode::Calendar,
    })
    .into()
}

struct ActivityHeatmapPage {
    mode: HeatmapMode,
}

impl Render for ActivityHeatmapPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let calendar = self.mode == HeatmapMode::Calendar;
        // The two modes are two heatmaps, as the demo's `key="cal"` and `key="hrs"`: each pops in when shown.
        let heatmap = if calendar {
            ActivityHeatmap::new("activity-cal")
                .data(chart_days())
                .unit("contributions")
        } else {
            ActivityHeatmap::new("activity-hrs")
                .mode(HeatmapMode::Hours)
                .matrix(chart_matrix())
                .unit("events")
                .color(gpui::rgb(0x6d7cff))
        };
        div().w_full().max_w(px(896.)).child(
            ChartCard::new("Activity")
                .description(if calendar {
                    "Daily contributions"
                } else {
                    "When your team is most active"
                })
                .actions(
                    SegmentedControl::new("heatmap-type", self.mode)
                        .option(HeatmapMode::Calendar, "Calendar")
                        .option(HeatmapMode::Hours, "By hour")
                        .on_change(cx.listener(|this, mode: &HeatmapMode, _, cx| {
                            this.mode = *mode;
                            cx.notify();
                        })),
                )
                .child(heatmap),
        )
    }
}
