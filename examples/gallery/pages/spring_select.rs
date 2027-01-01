// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{SpringSelect, SpringSelectOption};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    let select = cx.new(|cx| {
        SpringSelect::new(cx)
            .label("Workspace")
            .options([
                SpringSelectOption::new("design", "Design Team"),
                SpringSelectOption::new("engineering", "Engineering"),
                SpringSelectOption::new("marketing", "Marketing"),
            ])
            .default_value("design")
    });
    cx.new(|_| SpringSelectPage { select }).into()
}

struct SpringSelectPage {
    select: Entity<SpringSelect>,
}

impl Render for SpringSelectPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().flex().justify_center().child(
            div()
                .py_12()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .w_full()
                .max_w(px(384.))
                .child(self.select.clone()),
        )
    }
}
