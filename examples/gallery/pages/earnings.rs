// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{Earnings, EarningsPayout};
use gpui::{AnyView, App, Window, div, prelude::*, px};

use super::chart_demo_data::earnings_periods;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| EarningsPage).into()
}

struct EarningsPage;

impl Render for EarningsPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .w_full()
            .min_w_0()
            .items_start()
            .justify_center()
            .py_8()
            .child(
                div().w_full().max_w(px(520.)).child(
                    Earnings::new("earnings")
                        .periods(earnings_periods())
                        .payout(EarningsPayout::new("Nov 5").amount(1240.)),
                ),
            )
    }
}
