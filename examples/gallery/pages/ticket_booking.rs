// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TicketBooking;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| TicketBookingPage).into()
}

struct TicketBookingPage;

impl Render for TicketBookingPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // easyui.site's demo (`ticket-booking.demo.tsx`).
        div()
            .w_full()
            .max_w(px(512.))
            .mx_auto()
            .px_4()
            .py_6()
            .child(TicketBooking::new("ticket-booking"))
    }
}
