// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::chart::{full_format, to_fixed};
use egpui::{GoodWhen, StatCard, StatGrid};
use gpui::{AnyView, App, Window, div, prelude::*, px, rgb};

use super::chart_demo_data::{
    dashboard_churn, dashboard_conversion, dashboard_days, dashboard_revenue, dashboard_users, js_round,
};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StatCardPage).into()
}

struct StatCardPage;

fn card(id: &'static str, label: &'static str, trend: Vec<f64>, color: u32) -> StatCard {
    StatCard::new(id, label, trend[13])
        .previous(trend[0])
        .trend(trend)
        .trend_labels(dashboard_days())
        .period("Last 14 days")
        .color(rgb(color))
}

impl Render for StatCardPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let percent = |n: f64| format!("{}%", to_fixed(n, 2));
        div().w_full().max_w(px(1024.)).min_w_0().child(
            StatGrid::new("stats")
                .child(
                    card("revenue", "Revenue", dashboard_revenue(), 0x6d7cff)
                        .format(|n| format!("${}", full_format(js_round(n)))),
                )
                .child(card("users", "Active users", dashboard_users(), 0x34d1bf).format(|n| full_format(js_round(n))))
                .child(card("conversion", "Conversion", dashboard_conversion(), 0xffb44c).format(percent))
                .child(
                    card("churn", "Churn", dashboard_churn(), 0xff6b8b)
                        .format(percent)
                        .good_when(GoodWhen::Down),
                ),
        )
    }
}
