// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, Icon, IconName, LockInput, TextInput};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

use super::{page, section};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| LockInputPage::new(window, cx)).into()
}

struct LockInputPage {
    email: Entity<TextInput>,
    search: Entity<TextInput>,
    handle: Entity<TextInput>,
    disabled: Entity<TextInput>,
}

impl LockInputPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut field = |make: fn(TextInput) -> TextInput| cx.new(|cx| make(TextInput::new(window, cx)));
        Self {
            email: field(|input| input.placeholder("you@studio.dev").default_value("you@studio.dev")),
            search: field(|input| input.placeholder("Search files")),
            handle: field(|input| input.placeholder("@handle").default_value("easyui")),
            disabled: field(|input| input.placeholder("Read only").default_value("Locked").disabled(true)),
        }
    }
}

impl Render for LockInputPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let subtle = cx.theme().text_subtle;
        page()
            // easyui.site's demo (`lock-input.demo.tsx`).
            .child(
                // `w-full max-w-sm` as a set width: taffy lays out the children of a `max_w` box at its width before
                // `max_w` applies, and the field would reach the window's edge.
                div().py_12().flex().flex_col().items_center().child(
                    div()
                        .w(px(384.))
                        .max_w_full()
                        .child(LockInput::new(&self.email).label("Email")),
                ),
            )
            .child(section(
                "Icons, description, error and disabled",
                cx,
                div()
                    .w(px(384.))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(
                        LockInput::new(&self.search)
                            .label("Search")
                            .description("Searches every project.")
                            .left_icon(Icon::new(IconName::Search).color(subtle)),
                    )
                    .child(
                        LockInput::new(&self.handle)
                            .label("Handle")
                            .error("That handle is taken.")
                            .right_icon(Icon::new(IconName::CircleAlert).color(subtle)),
                    )
                    .child(LockInput::new(&self.disabled).label("Disabled")),
            ))
    }
}
