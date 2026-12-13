use egpui::{ActiveTheme, GlassNavbar, GlassNavbarVariant, NavItem};
use gpui::{AnyView, App, Context, FontWeight, ScrollHandle, Window, div, prelude::*, px, rgb};

use super::section;
use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GlassNavbarPage {
        scroll: ScrollHandle::new(),
    })
    .into()
}

struct GlassNavbarPage {
    scroll: ScrollHandle,
}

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
        let deploy = |id: &'static str| {
            div()
                .id(id)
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
        div()
            .py_6()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(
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
                                .cta(deploy("deploy")),
                        ),
                    ),
            )
            // The bar sticks as the element under it scrolls.
            .child(section(
                "Sticky in a scrolled element",
                cx,
                div()
                    .id("glass-navbar-scroll")
                    .h(px(320.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .rounded(theme.rounded_xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        GlassNavbar::new("glass-navbar-sticky")
                            .items(items())
                            .cta(deploy("deploy-sticky"))
                            .scroll(self.scroll.clone()),
                    )
                    .child(div().p_6().flex().flex_col().gap_4().children((1..=8).map(|n| {
                        div()
                            .h_24()
                            .flex_none()
                            .rounded(theme.rounded_lg())
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .p_4()
                            .tw_text_sm()
                            .text_color(theme.text_secondary)
                            .child(format!("Section {n}"))
                    }))),
            ))
    }
}
