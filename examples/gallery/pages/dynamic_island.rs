// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{DynamicIsland, DynamicIslandMetadataItem, DynamicIslandSocialItem, DynamicIslandSocialPlatform};
use gpui::{AnyView, App, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DynamicIslandPage).into()
}

struct DynamicIslandPage;

impl Render for DynamicIslandPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        use DynamicIslandSocialPlatform::*;
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .min_h(px(340.))
            .child(
                DynamicIsland::new("dynamic-island")
                    .name("Suraj Maurya")
                    .role("Frontend Developer")
                    .description("Building thoughtful interfaces with React, Next.js, and Framer Motion.")
                    .status_text("Available for hire")
                    .metadata([
                        DynamicIslandMetadataItem::new("Role", "Lead Engineer"),
                        DynamicIslandMetadataItem::new("Location", "Remote / Global"),
                    ])
                    .socials([
                        DynamicIslandSocialItem::new(Github, "https://github.com/Surajmaurya1"),
                        DynamicIslandSocialItem::new(X, "https://x.com"),
                        DynamicIslandSocialItem::new(Linkedin, "https://linkedin.com"),
                        DynamicIslandSocialItem::new(Instagram, "https://instagram.com"),
                        DynamicIslandSocialItem::new(Email, "mailto:suraj@example.com"),
                    ]),
            )
    }
}
