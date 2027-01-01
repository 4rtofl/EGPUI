// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::StackedAreaChart;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StackedAreaChartPage).into()
}

struct StackedAreaChartPage;

impl Render for StackedAreaChartPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // The demo's `mx-auto w-full max-w-2xl px-4 py-4`.
        div()
            .w_full()
            .max_w(px(672.))
            .p_4()
            .child(StackedAreaChart::new("stacked-area-chart"))
    }
}
