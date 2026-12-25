// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::IntroLoader;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| IntroLoaderPage).into()
}

struct IntroLoaderPage;

impl Render for IntroLoaderPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_6()
            .w_full()
            .max_w(px(672.))
            .mx_auto()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                IntroLoader::new("intro-loader")
                    .full_screen(false)
                    .show_lang_badge(true)
                    .show_progress(true)
                    .allow_skip(true),
            )
    }
}
