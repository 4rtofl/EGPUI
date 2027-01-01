// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, GlassNavbar, GlassNavbarVariant, NavItem};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*, px, rgb};

use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GlassNavbarPage).into()
}

struct GlassNavbarPage;

fn items() -> [NavItem; 4] {
    [
        NavItem::new("Platform", "#platform"),
        NavItem::new("Components", "#components").badge("New"),
        NavItem::new("Showcase", "#showcase"),
        NavItem::new("Docs", "#docs"),
    ]
}

impl Render for GlassNavbarPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let deploy = || {
            div()
                .id("deploy")
                .px(px(14.))
                .py_1p5()
                .rounded(theme.rounded_lg())
                .bg(rgb(0xfafafa))
                .text_color(rgb(0x050505))
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .hover(|button| button.bg(rgb(0xffffff)))
                .child("Deploy Now")
        };
        div().py_6().w_full().flex().flex_col().gap_4().child(
            div()
                .p_4()
                .rounded(theme.rounded_xl())
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
                .overflow_hidden()
                .child(
                    div().relative().py_2().child(
                        GlassNavbar::new("glass-navbar")
                            .variant(GlassNavbarVariant::Floating)
                            .sticky(false)
                            .items(items())
                            .cta(deploy()),
                    ),
                ),
        )
    }
}
