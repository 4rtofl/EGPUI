// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ComparisonCategory, ComparisonFeature, ComparisonPlan, SmartComparison};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SmartComparisonPage {
        comparison: cx.new(|cx| {
            SmartComparison::new(window, cx)
                .plans([
                    ComparisonPlan::new("hobby", "Hobby", "Ideal for prototyping & indie hackers", "$0")
                        .billing_period("mo")
                        .cta_text("Deploy Free"),
                    ComparisonPlan::new("pro", "Pro Team", "High concurrency & edge bandwidth", "$29")
                        .billing_period("mo")
                        .featured(true)
                        .badge("Popular")
                        .cta_text("Start 14-Day Trial"),
                    ComparisonPlan::new("enterprise", "Enterprise", "Dedicated compliance & custom SLAs", "$249")
                        .billing_period("mo")
                        .cta_text("Contact Sales"),
                ])
                .categories([
                    ComparisonCategory::new(
                        "compute",
                        "Compute & Edge Performance",
                        [
                            ComparisonFeature::new("concurrency", "Serverless Concurrency")
                                .description("Simultaneous function invocations across regions")
                                .value("hobby", "10 nodes")
                                .value("pro", "250 nodes")
                                .value("enterprise", "Unlimited"),
                            ComparisonFeature::new("edge_routes", "Global Edge Routing")
                                .description("Low-latency routing from 300+ PoPs worldwide")
                                .value("hobby", false)
                                .value("pro", true)
                                .value("enterprise", true),
                            ComparisonFeature::new("warm_standby", "0ms Cold Start Standby")
                                .description("Keeps microVMs warm in background")
                                .value("hobby", false)
                                .value("pro", false)
                                .value("enterprise", true),
                        ],
                    ),
                    ComparisonCategory::new(
                        "security",
                        "Security & Governance",
                        [
                            ComparisonFeature::new("sso", "SAML / Okta SSO")
                                .description("Enterprise identity provider federation")
                                .value("hobby", false)
                                .value("pro", true)
                                .value("enterprise", true),
                            ComparisonFeature::new("audit_logs", "Immutable Audit Logs")
                                .description("Cryptographically verified audit trail retention")
                                .value("hobby", "7 days")
                                .value("pro", "90 days")
                                .value("enterprise", "7 years"),
                        ],
                    ),
                ])
        }),
    })
    .into()
}

struct SmartComparisonPage {
    comparison: Entity<SmartComparison>,
}

impl Render for SmartComparisonPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The page's demo (`smart-comparison.demo.tsx`): `w-full`.
        div().w_full().child(self.comparison.clone())
    }
}
