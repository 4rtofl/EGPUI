// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::SlidePagination;
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SlidePaginationPage { page: 3 }).into()
}

struct SlidePaginationPage {
    page: usize,
}

impl Render for SlidePaginationPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().py_12().flex().flex_col().items_center().justify_center().child(
            div().flex().flex_col().items_center().gap_3().child(
                SlidePagination::new("slide-pagination", 12)
                    .page(self.page)
                    .sibling_count(1)
                    .on_change(cx.listener(|this, page: &usize, _, cx| {
                        this.page = *page;
                        cx.notify();
                    })),
            ),
        )
    }
}
