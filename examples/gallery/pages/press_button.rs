// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{PressButton, PressButtonSize, PressButtonVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PressButtonPage).into()
}

struct PressButtonPage;

impl Render for PressButtonPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .child(
                PressButton::new("save")
                    .variant(PressButtonVariant::Primary)
                    .size(PressButtonSize::Md)
                    .on_click(|_, _, _| {})
                    .child("Save changes"),
            )
            .child(
                PressButton::new("cancel")
                    .variant(PressButtonVariant::Outline)
                    .size(PressButtonSize::Md)
                    .on_click(|_, _, _| {})
                    .child("Cancel"),
            )
    }
}
