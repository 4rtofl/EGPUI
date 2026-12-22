// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, DepthCorridor, DepthLayer, tailwind};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DepthCorridorPage).into()
}

struct DepthCorridorPage;

impl Render for DepthCorridorPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mono = cx.theme().font_mono.clone();
        let stat = |color: u32, text: &'static str| {
            div()
                .text_color(rgb(color))
                .font_family(mono.clone())
                .tw_text_xs()
                .child(text)
        };
        div().py_6().w_full().max_w(px(576.)).mx_auto().child(
            DepthCorridor::new("corridor").layers([
                DepthLayer::new("1", stat(tailwind::EMERALD_400, "● 12.4ms avg global latency"))
                    .title("Edge Telemetry Gateway")
                    .subtitle("Real-time routing engine"),
                DepthLayer::new("2", stat(tailwind::SKY_400, "● 128 active clusters"))
                    .title("Serverless Worker Pool")
                    .subtitle("Autonomous scaling nodes"),
                DepthLayer::new("3", stat(tailwind::AMBER_400, "● 99.98% cache hit ratio"))
                    .title("Distributed State Cache")
                    .subtitle("In-memory key-value mesh"),
                DepthLayer::new("4", stat(tailwind::ZINC_400, "● 42.8 TB encrypted data"))
                    .title("Cold Storage Archive")
                    .subtitle("S3-compatible immutable vault"),
            ]),
        )
    }
}
