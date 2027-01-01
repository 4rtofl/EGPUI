// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::StackUnfoldPanel;
use egpui::stack_unfold_panel::StackCard;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StackUnfoldPanelPage).into()
}

struct StackUnfoldPanelPage;

impl Render for StackUnfoldPanelPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().py_6().w_full().max_w(px(512.)).mx_auto().child(
            StackUnfoldPanel::new("stack-unfold-panel").cards([
                StackCard::new(
                    "1",
                    "Edge Compute Engine",
                    "Lightweight V8 isolates execute with zero cold-starts and under 5ms execution overhead globally.",
                )
                .subtitle("v2.4.0 High-throughput pipeline")
                .badge("Core"),
                StackCard::new(
                    "2",
                    "Zero-Allocation Parser",
                    "Stream-based decoding without heap allocation penalty, optimizing CPU utilization during peak traffic.",
                )
                .subtitle("Binary protocol serializer")
                .badge("Protocol"),
                StackCard::new(
                    "3",
                    "Cryptographic Attestation",
                    "Hardware-verified boot trust and per-request cryptographic telemetry verification.",
                )
                .subtitle("Hardware TPM integrity")
                .badge("Security"),
            ]),
        )
    }
}
