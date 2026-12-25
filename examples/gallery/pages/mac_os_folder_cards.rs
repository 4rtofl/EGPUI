// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::MacOSFolderCards;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MacOSFolderCardsPage).into()
}

struct MacOSFolderCardsPage;

impl Render for MacOSFolderCardsPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_8()
            .w_full()
            .max_w(px(768.))
            .mx_auto()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(MacOSFolderCards::new("folder"))
    }
}
