// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, PhotoBox};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PhotoBoxPage).into()
}

struct PhotoBoxPage;

impl Render for PhotoBoxPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p_6()
            .w_full()
            .max_w(px(672.))
            .mx_auto()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(PhotoBox::new("photos")),
            )
            .child(
                div()
                    .px_2()
                    .tw_text_xs()
                    .text_center()
                    .text_color(theme.text_muted)
                    .child("Hover to open the box · Click any print to view it large · Click anywhere to return"),
            )
    }
}
