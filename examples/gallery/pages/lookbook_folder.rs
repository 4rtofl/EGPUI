// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::LookbookFolder;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| LookbookFolderPage).into()
}

struct LookbookFolderPage;

impl Render for LookbookFolderPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // `max-w-md px-4 py-6`
        div()
            .w_full()
            .max_w(px(448.))
            .mx_auto()
            .px_4()
            .py_6()
            .child(LookbookFolder::new("lookbook").message("Welcome to EasyUI"))
    }
}
