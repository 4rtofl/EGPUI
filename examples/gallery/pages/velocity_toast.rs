use std::time::Duration;

use egpui::TailwindText;
use egpui::{ActiveTheme, VelocityToast, VelocityToastPosition, VelocityToastVariant};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| VelocityToastPage { open: false }).into()
}

struct VelocityToastPage {
    open: bool,
}

impl Render for VelocityToastPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let this = cx.entity();
        div().py_12().flex().flex_col().items_center().justify_center().child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .id("show-toast")
                        .px_4()
                        .py_2()
                        .rounded(theme.rounded_lg())
                        .bg(theme.text_primary)
                        .text_color(theme.bg)
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open = true;
                            cx.notify();
                        }))
                        .child("Show toast"),
                )
                .child(
                    VelocityToast::new("velocity-toast", "File uploaded")
                        .open(self.open)
                        .on_dismiss(move |_, cx| {
                            this.update(cx, |this, cx| {
                                this.open = false;
                                cx.notify();
                            })
                        })
                        .description("ready to share")
                        .duration(Duration::from_millis(3500))
                        .position(VelocityToastPosition::BottomCenter)
                        .variant(VelocityToastVariant::Success),
                ),
        )
    }
}
