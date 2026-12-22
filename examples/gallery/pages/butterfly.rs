// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, Butterfly, ButterflyBehavior, ButterflyVariant, Theme, TrackedText};
use gpui::{AnyView, App, Div, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ButterflyPage).into()
}

struct ButterflyPage;

/// `text-center font-mono text-xs tracking-tight`, a paragraph as wide as its box.
fn caption(text: &'static str, theme: &Theme) -> Div {
    div()
        .w_full()
        .text_center()
        .font_family(theme.font_mono.clone())
        .tw_text_xs()
        .text_color(theme.text_secondary)
        .child(TrackedText::new(text, -0.025).wrap())
}

impl Render for ButterflyPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let figure = |variant: ButterflyVariant, id: &'static str, label: &'static str| {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    Butterfly::new(id)
                        .variant(variant)
                        .behavior(ButterflyBehavior::Flap)
                        .size(230.),
                )
                .child(caption(label, &theme).mt_2())
        };
        div()
            .flex()
            .w_full()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_8()
            .px_4()
            .py_6()
            .child(
                div()
                    .w_full()
                    .max_w(gpui::px(380.))
                    .child(Butterfly::new("split"))
                    .child(caption("Split medium · Hover or tap to startle", &theme).mt_3()),
            )
            .child(
                div()
                    .flex()
                    .w_full()
                    .max_w(gpui::rems(42.))
                    .gap_8()
                    .border_t_1()
                    .border_color(theme.border)
                    .pt_8()
                    .child(figure(ButterflyVariant::Lines, "lines", "Vector Lines"))
                    .child(figure(ButterflyVariant::Ascii, "ascii", "Live ASCII")),
            )
    }
}
