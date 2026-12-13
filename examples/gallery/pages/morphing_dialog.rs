use egpui::TailwindText;
use egpui::{ActiveTheme, MorphingDialog};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MorphingDialogPage).into()
}

struct MorphingDialogPage;

impl Render for MorphingDialogPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .py_10()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                MorphingDialog::new("detail-morph", "Authentication Settings")
                    .subtitle("Configure multi-factor tokens and OAuth2 providers.")
                    .trigger({
                        let theme = theme.clone();
                        move |open| {
                            div()
                                .id("open-morphing-dialog")
                                .px_5()
                                .py_2p5()
                                .rounded(theme.rounded_xl())
                                .bg(theme.surface_raised)
                                .border_1()
                                .border_color(theme.border)
                                .hover(|style| style.border_color(theme.border_hover))
                                .tw_text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_primary)
                                .cursor_pointer()
                                .on_click(move |_, window, cx| open(window, cx))
                                .child("Open Morphing Dialog")
                        }
                    })
                    .child(
                        div()
                            .p_4()
                            .rounded(theme.rounded_xl())
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .tw_text_xs()
                            .text_color(theme.text_secondary)
                            .child("Continuous layoutId expansion without jarring modal popping."),
                    ),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(theme.text_subtle)
                    .child("Click trigger to see smooth shared layout transition"),
            )
    }
}
