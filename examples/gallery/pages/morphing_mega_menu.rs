// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, MorphingMegaMenu};
use gpui::{AnyView, App, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MorphingMegaMenuPage).into()
}

struct MorphingMegaMenuPage;

impl Render for MorphingMegaMenuPage {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let sm = window.viewport_size().width >= px(640.);
        div()
            .flex()
            .flex_col()
            .items_center()
            .p(px(if sm { 16. } else { 0. }))
            .w_full()
            .min_h(px(460.))
            .child(
                div()
                    .w_full()
                    .max_w(px(672.))
                    .py(px(if sm { 24. } else { 8. }))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(MorphingMegaMenu::new("mega-menu"))
                    .child(
                        div()
                            .mt(px(if sm { 112. } else { 320. }))
                            .px_2()
                            .tw_text_xs()
                            .text_color(cx.theme().text_muted)
                            .child("Hover over or click any trigger to open."),
                    ),
            )
    }
}
