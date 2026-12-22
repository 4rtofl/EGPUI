// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The demo on <https://easyui.site/components/button> (`docs/detail/demos/items/button.demo.tsx`).

use egpui::{ActiveTheme, Button, ButtonSize, ButtonVariant, TailwindText};
use gpui::{AnyView, App, FontWeight, IntoElement, Window, div, prelude::*, rems};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ButtonPage).into()
}

struct ButtonPage;

/// A card of the demo: `p-5 rounded-xl border bg-surface space-y-4`.
fn card(title: &'static str, gap: gpui::Rems, buttons: Vec<Button>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .p_5()
        .rounded(theme.rounded_xl())
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .flex()
        .flex_col()
        .gap_4()
        .child(div().tw_text_xs().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(div().flex().flex_wrap().items_center().gap(gap).children(buttons))
}

impl Render for ButtonPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let variants = [
            ("Primary", ButtonVariant::Primary),
            ("Secondary", ButtonVariant::Secondary),
            ("Outline", ButtonVariant::Outline),
            ("Ghost", ButtonVariant::Ghost),
            ("Destructive", ButtonVariant::Destructive),
            ("Success", ButtonVariant::Success),
            ("Gradient", ButtonVariant::Gradient),
        ]
        .map(|(label, variant)| Button::new(label).label(label).variant(variant))
        .into_iter()
        .collect();
        let sizes = vec![
            Button::new("sm").size(ButtonSize::Sm).label("Small (sm)"),
            Button::new("md").size(ButtonSize::Md).label("Medium (md)"),
            Button::new("lg").size(ButtonSize::Lg).label("Large (lg)"),
            Button::new("loading")
                .size(ButtonSize::Md)
                .variant(ButtonVariant::Secondary)
                .loading(true)
                .loading_text("Processing...")
                .label("Loading"),
        ];
        // `py-6 w-full space-y-6 max-w-xl mx-auto`
        div()
            .py_6()
            .w_full()
            .max_w(rems(36.))
            .mx_auto()
            .flex()
            .flex_col()
            .gap_6()
            .child(card("Visual Variants", rems(0.625), variants, cx))
            .child(card("Sizes & Interactive Loading", rems(0.75), sizes, cx))
    }
}
