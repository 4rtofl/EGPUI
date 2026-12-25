// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, ExpandableSearch};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};

use super::page;
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| ExpandableSearchPage::new(window, cx)).into()
}

struct ExpandableSearchPage {
    search: Entity<ExpandableSearch>,
    query: SharedString,
}

impl ExpandableSearchPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let page = cx.entity().downgrade();
        let search = cx.new(|cx| {
            ExpandableSearch::new(window, cx)
                .placeholder("Search components, tokens...")
                .on_search(move |query, _, cx| {
                    let query = SharedString::from(query.to_owned());
                    page.update(cx, |page, cx| {
                        page.query = query;
                        cx.notify();
                    })
                    .ok();
                })
        });
        Self {
            search,
            query: SharedString::default(),
        }
    }
}

impl Render for ExpandableSearchPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let subtle = cx.theme().text_subtle;
        page()
            // easyui.site's demo (`expandable-search.demo.tsx`).
            .child(
                div()
                    .py_12()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .child(self.search.clone())
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(subtle)
                            .child("Click input or focus to test smooth width expansion"),
                    ),
            )
            .child(
                div()
                    .tw_text_sm()
                    .text_color(cx.theme().text_secondary)
                    .child(format!("onSearch: \"{}\"", self.query)),
            )
    }
}
