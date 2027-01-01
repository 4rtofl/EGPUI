// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, IOSSearchBar};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};

use super::{page, section};
use egpui::TailwindShadow;
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| IOSSearchBarPage::new(window, cx)).into()
}

struct IOSSearchBarPage {
    search: Entity<IOSSearchBar>,
    disabled: Entity<IOSSearchBar>,
    query: SharedString,
    submitted: Option<SharedString>,
}

impl IOSSearchBarPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let page = cx.entity().downgrade();
        let submit_page = page.clone();
        let search = cx.new(|cx| {
            IOSSearchBar::new(window, cx)
                .placeholder("Search telemetry...")
                .on_change(move |query, _, cx| {
                    let query = SharedString::from(query.to_owned());
                    page.update(cx, |page, cx| {
                        page.query = query;
                        cx.notify();
                    })
                    .ok();
                })
                .on_submit(move |query, _, cx| {
                    let query = SharedString::from(query.to_owned());
                    submit_page
                        .update(cx, |page, cx| {
                            page.submitted = Some(query);
                            cx.notify();
                        })
                        .ok();
                })
        });
        let disabled = cx.new(|cx| IOSSearchBar::new(window, cx).placeholder("Disabled").disabled(true));
        Self {
            search,
            disabled,
            query: SharedString::default(),
            submitted: None,
        }
    }
}

impl Render for IOSSearchBarPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let hint = if self.query.is_empty() {
            "Focus pill to test spring expansion (or press ⌘K)".to_owned()
        } else {
            format!("Active query: \"{}\"", self.query)
        };
        page()
            // easyui.site's demo (`iossearch-bar.demo.tsx`).
            .child(
                div().py_12().flex().flex_col().items_center().gap_4().child(
                    div()
                        .p_8()
                        .rounded(theme.rounded_2xl())
                        .bg(theme.surface)
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_4()
                        .tw_shadow_md()
                        .child(self.search.clone())
                        .child(
                            div()
                                .tw_text_xs()
                                .font_family(theme.font_mono.clone())
                                .text_color(theme.text_subtle)
                                .child(hint),
                        ),
                ),
            )
            .child(section("Disabled", cx, self.disabled.clone()))
            .children(self.submitted.clone().map(|query| {
                div()
                    .tw_text_sm()
                    .text_color(theme.text_secondary)
                    .child(format!("onSubmit: \"{query}\""))
            }))
    }
}
