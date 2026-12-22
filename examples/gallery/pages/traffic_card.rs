// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TrafficCard;
use gpui::{AnyView, App, Window, div, prelude::*, px};

use super::chart_demo_data::{traffic_channels, traffic_ranges};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TrafficCardPage).into()
}

struct TrafficCardPage;

impl Render for TrafficCardPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(380.)).child(
            TrafficCard::new("traffic")
                .channels(traffic_channels())
                .ranges(traffic_ranges()),
        )
    }
}
