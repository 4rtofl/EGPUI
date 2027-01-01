// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::UnfoldAccordion;
use egpui::unfold_accordion::UnfoldAccordionItem;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| UnfoldAccordionPage).into()
}

struct UnfoldAccordionPage;

impl Render for UnfoldAccordionPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w_full()
            .max_w(px(448.))
            .mx_auto()
            .child(UnfoldAccordion::new("unfold-accordion").items([
                UnfoldAccordionItem::new(
                    "1",
                    "What is spring physics?",
                    "Spring tokens drive motion across the system so the chevron, height, and content move together.",
                ),
                UnfoldAccordionItem::new(
                    "2",
                    "How does it feel different?",
                    "Each interaction has a specific motion character, not a generic transition.",
                ),
                UnfoldAccordionItem::new(
                    "3",
                    "Is it accessible?",
                    "Yes — full keyboard support, ARIA roles, and focus management are built in.",
                ),
            ]))
    }
}
