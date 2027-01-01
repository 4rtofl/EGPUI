// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, MorphingButton, MorphingButtonStatus, MorphingButtonVariant};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MorphingButtonPage).into()
}

struct MorphingButtonPage;

impl Render for MorphingButtonPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(
                        MorphingButton::new("idle")
                            .status(MorphingButtonStatus::Idle)
                            .idle_text("Save Changes"),
                    )
                    .child(
                        MorphingButton::new("loading")
                            .status(MorphingButtonStatus::Loading)
                            .loading_text("Saving..."),
                    )
                    .child(
                        MorphingButton::new("success")
                            .status(MorphingButtonStatus::Success)
                            .success_text("Saved ✓"),
                    )
                    .child(
                        MorphingButton::new("error")
                            .status(MorphingButtonStatus::Error)
                            .error_text("Failed")
                            .variant(MorphingButtonVariant::Danger),
                    ),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(cx.theme().text_subtle)
                    .child("Maintains physical shape & size across asynchronous state morphs"),
            )
    }
}
