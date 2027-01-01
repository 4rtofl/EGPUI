// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{Pricing, PricingTier};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PricingPage).into()
}

struct PricingPage;

impl Render for PricingPage {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let sm = window.viewport_size().width >= px(640.);
        div()
            .py(px(if sm { 24. } else { 12. }))
            .w_full()
            .max_w(px(1024.))
            .mx_auto()
            .min_w_0()
            .child(
                Pricing::new("pricing")
                    .free_tier(
                        PricingTier::new("Free", "$0", "Forever", "Get started")
                            .tagline("For personal & open-source projects")
                            .features(["All components", "Copy & paste", "React + Tailwind", "MIT licensed"]),
                    )
                    .pro_tier(
                        PricingTier::new("Pro", "$29", "One-time payment", "Get Pro")
                            .tagline("For production teams")
                            .features([
                                "Everything in Free",
                                "Premium components",
                                "Advanced animations",
                                "Future updates",
                            ]),
                    ),
            )
    }
}
