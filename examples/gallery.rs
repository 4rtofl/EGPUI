//! Every component in each of its looks, in a window: `cargo run --example gallery`.

use egpui::{ActiveTheme, Appearance, Button, ButtonSize, ButtonVariant, Theme};
use gpui::{
    App, Application, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};

const VARIANTS: [(ButtonVariant, &str); 7] = [
    (ButtonVariant::Primary, "Primary"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Outline, "Outline"),
    (ButtonVariant::Ghost, "Ghost"),
    (ButtonVariant::Destructive, "Destructive"),
    (ButtonVariant::Success, "Success"),
    (ButtonVariant::Link, "Link"),
];

struct Gallery {
    clicked: Option<SharedString>,
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let appearance_label = match theme.appearance {
            Appearance::Dark => "Light",
            Appearance::Light => "Dark",
        };
        let clicked = self.clicked.clone().map(|label| format!("Clicked: {label}"));

        div()
            .id("gallery")
            .size_full()
            .overflow_y_scroll()
            .bg(theme.bg)
            .text_color(theme.text_primary)
            .p_8()
            .flex()
            .flex_col()
            .gap_8()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_xl().font_weight(gpui::FontWeight::SEMIBOLD).child("EGPUI"))
                    .child(
                        Button::new("appearance")
                            .label(appearance_label)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(|_, window, cx| {
                                let next = match cx.theme().appearance {
                                    Appearance::Dark => Theme::light(),
                                    Appearance::Light => Theme::dark(),
                                };
                                cx.set_global(next);
                                window.refresh();
                            }),
                    ),
            )
            .child(section(
                "Variants",
                &theme,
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
                &theme,
                row([
                    Button::new("sm").label("Small").size(ButtonSize::Sm),
                    Button::new("md").label("Medium").size(ButtonSize::Md),
                    Button::new("lg").label("Large").size(ButtonSize::Lg),
                    Button::new("icon")
                        .label("+")
                        .size(ButtonSize::Icon)
                        .variant(ButtonVariant::Secondary),
                ]),
            ))
            .child(section(
                "Disabled",
                &theme,
                row(VARIANTS.map(|(variant, label)| {
                    Button::new(SharedString::from(format!("disabled-{label}")))
                        .label(label)
                        .variant(variant)
                        .disabled(true)
                })),
            ))
            .child(section(
                "Full width",
                &theme,
                div()
                    .w(px(360.))
                    .child(Button::new("full").label("Continue").full_width(true)),
            ))
            .children(clicked.map(|text| div().text_sm().text_color(theme.text_secondary).child(text)))
    }
}

fn section(title: &'static str, theme: &Theme, content: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().text_sm().text_color(theme.text_muted).child(title))
        .child(content)
}

fn row(items: impl IntoIterator<Item = impl IntoElement>) -> impl IntoElement {
    div().flex().flex_wrap().items_center().gap_3().children(items)
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(960.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Gallery { clicked: None }),
        )
        .expect("open the window");
        cx.activate(true);
    });
}
