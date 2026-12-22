// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::SmoothAccordion;
use egpui::smooth_accordion::AccordionItem;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SmoothAccordionPage).into()
}

struct SmoothAccordionPage;

impl Render for SmoothAccordionPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().py_6().max_w(px(448.)).mx_auto().w_full().child(
            SmoothAccordion::new("smooth-accordion")
                .items([
                    AccordionItem::new(
                        "1",
                        "Zero Layout Jank",
                        "Framer motion spring dynamics calculate natural content height interpolation.",
                    ),
                    AccordionItem::new(
                        "2",
                        "TypeScript Friendly",
                        "Fully typed props with strict accessibility compliance.",
                    ),
                ])
                .default_open(["1"]),
        )
    }
}
