// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, OrbitalLoadingRing, OrbitalVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| OrbitalLoadingRingPage).into()
}

struct OrbitalLoadingRingPage;

impl Render for OrbitalLoadingRingPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .child(
                OrbitalLoadingRing::new("orbital-loading-ring")
                    .size(px(96.))
                    .variant(OrbitalVariant::Dense)
                    .label("Syncing registry"),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(theme.text_subtle)
                    .child("Layered orbital loading with reduced-motion fallback."),
            )
    }
}
