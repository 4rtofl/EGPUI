// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{FAQ, FAQItem};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| FaqPage {
        faq: cx.new(|cx| {
            FAQ::new(window, cx)
                .allow_multiple(true)
                .searchable(true)
                .show_categories(true)
                .default_open(["faq-1"])
                .items([
                    FAQItem::new(
                        "faq-1",
                        "How do I add EasyUI components to my existing project?",
                        "You can install any component directly using the official shadcn CLI: \"npx shadcn@latest add Surajmaurya1/easyui/<component-name>\".",
                    )
                    .category("Installation")
                    .badge("CLI"),
                    FAQItem::new(
                        "faq-2",
                        "What makes EasyUI animations feel natural?",
                        "EasyUI uses physical spring simulations rather than standard CSS bezier ease curves.",
                    )
                    .category("Animation")
                    .badge("Physics"),
                ])
        }),
    })
    .into()
}

struct FaqPage {
    faq: Entity<FAQ>,
}

impl Render for FaqPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The page's demo (`faq.demo.tsx`): `py-4 w-full max-w-2xl mx-auto`.
        div().py_4().w_full().max_w(px(672.)).child(self.faq.clone())
    }
}
