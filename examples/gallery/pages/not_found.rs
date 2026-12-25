// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::NotFound;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| NotFoundPage).into()
}

struct NotFoundPage;

impl Render for NotFoundPage {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let sm = window.viewport_size().width >= px(640.);
        div()
            .w_full()
            .py(px(if sm { 32. } else { 16. }))
            .flex()
            .items_center()
            .justify_center()
            .child(
                NotFound::new("not-found")
                    .error_code("404")
                    .title("This page took a wrong turn.")
                    .include_document_metadata(false)
                    .description("The requested page doesn't exist or may have moved.")
                    .action_label("Go back home")
                    // easyui.site shows its own location here, which the demo leaves the component to read.
                    .path("/components/not-found")
                    // easyui.site shows "Go back" as the browser has a page to go back to; the gallery has none.
                    .on_back(|_, _, _| {}),
            )
    }
}
