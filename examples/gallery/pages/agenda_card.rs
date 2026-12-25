// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::AgendaCard;
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| AgendaCardPage {
        card: cx.new(|cx| AgendaCard::new("agenda-card", window, cx)),
    })
    .into()
}

struct AgendaCardPage {
    card: Entity<AgendaCard>,
}

impl Render for AgendaCardPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // easyui.site's demo (`agenda-card.demo.tsx`).
        div()
            .w_full()
            .max_w(px(512.))
            .mx_auto()
            .px_4()
            .py_8()
            .child(self.card.clone())
    }
}
