// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::InteractiveTimeline;
use egpui::interactive_timeline::{TimelineItem, TimelineStatus};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| InteractiveTimelinePage).into()
}

struct InteractiveTimelinePage;

impl Render for InteractiveTimelinePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(
            InteractiveTimeline::new("interactive-timeline")
                .items([
                    TimelineItem::new(
                        "step-1",
                        "Build & Tree-Shaking Verification",
                        "10:42 AM · 48s",
                        TimelineStatus::Completed,
                    )
                    .tag("CI/CD")
                    .commit_hash("9f8a12bc")
                    .description(
                        "Production bundle analyzed with zero unreferenced dead code. All chunks under budget.",
                    )
                    .metric("Bundle Size", "142 KB")
                    .metric("Tree Shake", "99.4%")
                    .metric("Chunks", "8 total")
                    .author("Alex Rivera", Some("Staff Eng".into())),
                    TimelineItem::new(
                        "step-2",
                        "Global Edge Layer Replication",
                        "10:43 AM · In Progress",
                        TimelineStatus::InProgress,
                    )
                    .tag("Infra")
                    .commit_hash("a81d4e77")
                    .description("Replicating immutable build layers across 32 regional edge locations worldwide.")
                    .metric("Active Edge Nodes", "28 / 32")
                    .metric("Edge Latency", "12 ms")
                    .author("Infra Bot", Some("Automated".into())),
                    TimelineItem::new(
                        "step-3",
                        "Synthetic Canary Smoke Suite",
                        "Pending · 120s est",
                        TimelineStatus::Pending,
                    )
                    .tag("QA")
                    .description(
                        "Executes 400 parallel headless browser journeys verifying checkout, auth, and webhooks.",
                    ),
                    TimelineItem::new(
                        "step-4",
                        "Atomic DNS Traffic Cutover",
                        "Pending",
                        TimelineStatus::Pending,
                    )
                    .tag("DNS")
                    .description("Zero-downtime blue/green routing switch to the freshly certified edge release."),
                ])
                .default_selected_id("step-2"),
        )
    }
}
