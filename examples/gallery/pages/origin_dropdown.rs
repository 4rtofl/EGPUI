// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{DropdownSide, OriginDropdown, OriginDropdownItem};
use gpui::{AnyView, App, AppContext as _, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| OriginDropdownPage).into()
}

struct OriginDropdownPage;

impl Render for OriginDropdownPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(OriginDropdown::new("bottom").side(DropdownSide::Bottom).items([
                OriginDropdownItem::new("p", "Profile").description("Manage account"),
                OriginDropdownItem::new("s", "Settings").description("App preferences"),
                OriginDropdownItem::new("o", "Sign out").destructive(true),
            ]))
            .child(
                OriginDropdown::new("top")
                    .side(DropdownSide::Top)
                    .placeholder("Origin top")
                    .items([OriginDropdownItem::new("a", "Above trigger")]),
            )
    }
}
