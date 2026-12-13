use egpui::{ActiveTheme, DirectionalTooltip, TooltipSide};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DirectionalTooltipPage).into()
}

struct DirectionalTooltipPage;

impl Render for DirectionalTooltipPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let trigger = |label: &'static str| {
            div()
                .px(px(14.))
                .py_1p5()
                .rounded(theme.rounded_lg())
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
                .text_size(px(11.))
                .text_color(theme.text_primary)
                .child(label)
        };
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .child(
                DirectionalTooltip::new("save")
                    .side(TooltipSide::Top)
                    .content("Save your changes")
                    .child(trigger("Save")),
            )
            .child(
                div()
                    .flex()
                    .gap_6()
                    .child(
                        DirectionalTooltip::new("profile")
                            .side(TooltipSide::Left)
                            .content("Profile")
                            .child(trigger("←")),
                    )
                    .child(
                        DirectionalTooltip::new("settings")
                            .side(TooltipSide::Right)
                            .content("Settings")
                            .child(trigger("→")),
                    ),
            )
    }
}
