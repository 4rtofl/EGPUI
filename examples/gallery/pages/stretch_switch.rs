// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::StretchSwitch;
use gpui::{AnyView, App, AppContext as _, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StretchSwitchPage).into()
}

struct StretchSwitchPage;

impl Render for StretchSwitchPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                StretchSwitch::new("reduce-motion")
                    .default_checked(true)
                    .label("Reduce motion")
                    .description("Disable spring animations"),
            )
            .child(
                StretchSwitch::new("dark-mode")
                    .label("Dark mode")
                    .description("Toggle dark theme"),
            )
    }
}
