// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, HamburgerMenu};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| HamburgerMenuPage { open: false }).into()
}

struct HamburgerMenuPage {
    open: bool,
}

impl Render for HamburgerMenuPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                div()
                    .p_8()
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .tw_shadow_md()
                    .child(
                        HamburgerMenu::new("hamburger")
                            .is_open(self.open)
                            .size(px(28.))
                            .on_change(cx.listener(|this, open: &bool, _, cx| {
                                this.open = *open;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .tw_text_xs()
                            .font_family(theme.font_mono.clone())
                            .text_color(theme.text_secondary)
                            .child(format!(
                                "Click to morph ({})",
                                if self.open { "Open (✕)" } else { "Closed (☰)" }
                            )),
                    ),
            )
    }
}
