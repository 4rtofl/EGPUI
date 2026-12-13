use std::time::Duration;

use egpui::TailwindText;
use egpui::{ActiveTheme, UndoToast};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| UndoToastPage { open: false }).into()
}

struct UndoToastPage {
    open: bool,
}

impl Render for UndoToastPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let this = cx.entity();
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
                UndoToast::new("undo-toast")
                    .open(self.open)
                    .title("Project archived")
                    .description("5 seconds remaining to restore project")
                    .duration(Duration::from_millis(5000))
                    .on_dismiss(move |_, cx| {
                        this.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }),
            )
    }
}
