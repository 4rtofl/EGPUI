// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::WaitlistCard;
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| WaitlistCardPage {
        waitlist: cx.new(|cx| WaitlistCard::new(window, cx)),
    })
    .into()
}

/// easyui.site's demo (`waitlist-card.demo.tsx`).
struct WaitlistCardPage {
    waitlist: Entity<WaitlistCard>,
}

impl Render for WaitlistCardPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // `mx-auto flex w-full max-w-md justify-center px-4 py-6`
        div()
            .w(px(448.))
            .max_w_full()
            .px_4()
            .py_6()
            .child(self.waitlist.clone())
    }
}
