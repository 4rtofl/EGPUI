// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::LiquidToggle;
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    let toggle = cx.new(|cx| LiquidToggle::new(cx).width(88.).height(44.));
    cx.new(|_| LiquidTogglePage { toggle }).into()
}

struct LiquidTogglePage {
    toggle: Entity<LiquidToggle>,
}

impl Render for LiquidTogglePage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(self.toggle.clone())
    }
}
