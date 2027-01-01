// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::PullToRefresh;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PullToRefreshPage).into()
}

struct PullToRefreshPage;

impl Render for PullToRefreshPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_6()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w_full()
            .max_w(px(448.))
            .mx_auto()
            .child(PullToRefresh::new("pull"))
    }
}
