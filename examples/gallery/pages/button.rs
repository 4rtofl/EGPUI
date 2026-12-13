use egpui::{ActiveTheme, Button, ButtonSize, ButtonVariant, Icon, IconName};
use gpui::{AnyView, App, Context, SharedString, Window, div, prelude::*, px};

use super::{page, row, section};

const VARIANTS: [(ButtonVariant, &str); 7] = [
    (ButtonVariant::Primary, "Primary"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Outline, "Outline"),
    (ButtonVariant::Ghost, "Ghost"),
    (ButtonVariant::Destructive, "Destructive"),
    (ButtonVariant::Success, "Success"),
    (ButtonVariant::Link, "Link"),
];

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ButtonPage { clicked: None }).into()
}

struct ButtonPage {
    clicked: Option<SharedString>,
}

impl Render for ButtonPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().text_secondary;
        let clicked = self.clicked.clone().map(|label| format!("Clicked: {label}"));
        page()
            .child(section(
                "Variants",
                cx,
                row(VARIANTS.map(|(variant, label)| {
                    Button::new(label)
                        .label(label)
                        .variant(variant)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.clicked = Some(label.into());
                            cx.notify();
                        }))
                })),
            ))
            .child(section(
                "Sizes",
                cx,
                row([
                    Button::new("sm").label("Small").size(ButtonSize::Sm),
                    Button::new("md").label("Medium").size(ButtonSize::Md),
                    Button::new("lg").label("Large").size(ButtonSize::Lg),
                    Button::new("icon")
                        .size(ButtonSize::Icon)
                        .variant(ButtonVariant::Secondary)
                        .left_icon(Icon::new(IconName::Plus).color(cx.theme().text_primary)),
                ]),
            ))
            .child(section(
                "Icons",
                cx,
                row([
                    Button::new("send")
                        .label("Send")
                        .right_icon(Icon::new(IconName::Send).color(cx.theme().bg)),
                    Button::new("download")
                        .label("Download")
                        .variant(ButtonVariant::Secondary)
                        .left_icon(Icon::new(IconName::Download).color(cx.theme().text_primary)),
                ]),
            ))
            .child(section(
                "Disabled",
                cx,
                row(VARIANTS.map(|(variant, label)| {
                    Button::new(SharedString::from(format!("disabled-{label}")))
                        .label(label)
                        .variant(variant)
                        .disabled(true)
                })),
            ))
            .child(section(
                "Full width",
                cx,
                div()
                    .w(px(360.))
                    .child(Button::new("full").label("Continue").full_width(true)),
            ))
            .children(clicked.map(|text| div().text_sm().text_color(muted).child(text)))
    }
}
