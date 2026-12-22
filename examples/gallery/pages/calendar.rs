// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::theme::shadow;
use egpui::{ActiveTheme, Calendar};
use gpui::{AnyView, App, Context, Window, div, hsla, prelude::*, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CalendarPage).into()
}

struct CalendarPage;

impl Render for CalendarPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.is_dark();
        div().flex().justify_center().child(
            div()
                .rounded(theme.rounded_2xl())
                .border_1()
                .border_color(if dark {
                    hsla(0., 0., 1., 0.08)
                } else {
                    hsla(0., 0., 0., 0.06)
                })
                .bg(if dark { rgb(0x121214) } else { rgb(0xffffff) })
                .shadow(vec![shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.05))])
                .overflow_hidden()
                .child(Calendar::new("calendar")),
        )
    }
}
