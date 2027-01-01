// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::BranchingSubmenu;
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    let menu = cx.new(BranchingSubmenu::new);
    cx.new(|_| BranchingSubmenuPage { menu }).into()
}

struct BranchingSubmenuPage {
    menu: Entity<BranchingSubmenu>,
}

impl Render for BranchingSubmenuPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_8()
            .flex()
            .min_h(px(360.))
            .items_start()
            .justify_center()
            .w_full()
            .child(self.menu.clone())
    }
}
