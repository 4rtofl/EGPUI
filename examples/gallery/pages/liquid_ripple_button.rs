// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::text::TrackedText;
use egpui::{LiquidRippleButton, LiquidRippleButtonVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| LiquidRippleButtonPage).into()
}

struct LiquidRippleButtonPage;

impl Render for LiquidRippleButtonPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .items_center()
            .justify_center()
            .gap_3()
            .child(
                LiquidRippleButton::new("generate")
                    .variant(LiquidRippleButtonVariant::Secondary)
                    .child(TrackedText::new("Generate preview", -0.025)),
            )
            .child(
                LiquidRippleButton::new("sync")
                    .variant(LiquidRippleButtonVariant::Primary)
                    .child(TrackedText::new("Run sync", -0.025)),
            )
    }
}
