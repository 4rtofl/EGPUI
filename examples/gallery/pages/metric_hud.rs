// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{MetricDelta, MetricHUD, MetricItem, MetricStatus, MetricTrend};
use gpui::{AnyView, App, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MetricHudPage).into()
}

struct MetricHudPage;

impl Render for MetricHudPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let latency = MetricItem::new(
            "latency",
            "p99 API Latency",
            "14.2",
            MetricDelta::new("-18.4%", MetricTrend::Down).is_positive_good(true),
        )
        .unit("ms")
        .status(MetricStatus::Normal)
        .series("1h", vec![18., 17., 16.5, 15., 14.8, 14.2])
        .series("24h", vec![26., 24., 21., 19., 18., 16., 14.2])
        .series("7d", vec![34., 31., 28., 24., 20., 16., 14.2])
        .series("30d", vec![45., 38., 32., 28., 22., 18., 14.2]);
        let throughput = MetricItem::new(
            "throughput",
            "Global Throughput",
            "84.5k",
            MetricDelta::new("+12.1%", MetricTrend::Up).is_positive_good(true),
        )
        .unit("req/s")
        .status(MetricStatus::Normal)
        .series("1h", vec![62., 68., 72., 75., 81., 84.5])
        .series("24h", vec![40., 52., 65., 74., 80., 84.5])
        .series("7d", vec![30., 45., 60., 70., 78., 84.5])
        .series("30d", vec![20., 35., 50., 65., 75., 84.5]);
        let errors = MetricItem::new(
            "errors",
            "Error Rate",
            "0.002",
            MetricDelta::new("-0.04%", MetricTrend::Down).is_positive_good(true),
        )
        .unit("%")
        .status(MetricStatus::Normal)
        .series("1h", vec![0.008, 0.006, 0.005, 0.003, 0.002])
        .series("24h", vec![0.012, 0.009, 0.006, 0.004, 0.002])
        .series("7d", vec![0.02, 0.015, 0.01, 0.005, 0.002])
        .series("30d", vec![0.05, 0.03, 0.018, 0.008, 0.002]);
        div().w_full().child(
            MetricHUD::new("hud")
                .metrics(vec![latency, throughput, errors])
                .default_time_range("24h"),
        )
    }
}
