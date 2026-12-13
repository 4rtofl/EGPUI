use egpui::TailwindText;
use egpui::{ActiveTheme, SettleModal, SettleModalSize};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SettleModalPage { open: false }).into()
}

struct SettleModalPage {
    open: bool,
}

impl SettleModalPage {
    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        cx.notify();
    }
}

impl Render for SettleModalPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let this = cx.entity();
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("open-modal")
                    .px_4()
                    .py_2()
                    .rounded(theme.rounded_lg())
                    .bg(theme.text_primary)
                    .text_color(theme.bg)
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.set_open(true, cx)))
                    .child("Open modal"),
            )
            .child(
                SettleModal::new("settle-modal")
                    .open(self.open)
                    .on_close(move |_, cx| this.update(cx, |this, cx| this.set_open(false, cx)))
                    .title("Confirm archive")
                    .description("This will archive the project and notify collaborators.")
                    .size(SettleModalSize::Sm)
                    .footer(
                        div()
                            .id("cancel")
                            .px_3()
                            .py_1p5()
                            .rounded(theme.rounded_lg())
                            .tw_text_xs()
                            .text_color(theme.text_secondary)
                            .cursor_pointer()
                            .hover(|style| style.text_color(theme.text_primary).bg(theme.surface_raised))
                            .on_click(cx.listener(|this, _, _, cx| this.set_open(false, cx)))
                            .child("Cancel"),
                    )
                    .footer(
                        div()
                            .id("archive")
                            .px_3()
                            .py_1p5()
                            .rounded(theme.rounded_lg())
                            .bg(theme.text_primary)
                            .text_color(theme.bg)
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.set_open(false, cx)))
                            .child("Archive"),
                    ),
            )
    }
}
