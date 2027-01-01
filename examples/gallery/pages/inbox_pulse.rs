// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::InboxPulse;
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| InboxPulsePage {
        inbox: cx.new(|cx| InboxPulse::new(window, cx)),
    })
    .into()
}

/// easyui.site's demo (`inbox-pulse.demo.tsx`).
struct InboxPulsePage {
    inbox: Entity<InboxPulse>,
}

impl Render for InboxPulsePage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // `mx-auto w-full max-w-3xl px-3 py-4 sm:px-4`
        div().w(px(768.)).max_w_full().px_4().py_4().child(self.inbox.clone())
    }
}
