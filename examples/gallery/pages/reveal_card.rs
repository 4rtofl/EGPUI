use egpui::TailwindText;
use egpui::{ActiveTheme, RevealCard};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RevealCardPage).into()
}

struct RevealCardPage;

impl Render for RevealCardPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        // easyui.site's Preview puts the demo in `w-full flex items-center justify-center`, where it shrinks to the
        // card's own width.
        let demo = div().py_8().flex().justify_center().child(
            RevealCard::new("reveal")
                .reveal_content(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .tw_text_xs()
                        .text_color(theme.text_primary)
                        .child("✓ Latency: 0.12ms")
                        .child("✓ Region: us-east-1"),
                )
                .max_w(px(384.))
                .w_full()
                .child(
                    div()
                        .tw_text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .mb_1()
                        .child("Interactive 3D Tilt"),
                )
                .child(
                    div()
                        .tw_text_xs()
                        .text_color(theme.text_secondary)
                        .child("Hover cursor to rotate perspective and reveal telemetry."),
                ),
        );
        div().w_full().flex().items_center().justify_center().child(demo)
    }
}
