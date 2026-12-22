// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{PaymentLifecycleStatus, PaymentStatus};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PaymentStatusPage).into()
}

struct PaymentStatusPage;

impl Render for PaymentStatusPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().py_4().w_full().max_w(px(448.)).mx_auto().child(
            PaymentStatus::new("payment-status")
                .amount("$149.00")
                .status(PaymentLifecycleStatus::Success)
                .transaction_id("tx_9842a8d11c7f")
                .payment_method("Apple Pay")
                .last4("4242"),
        )
    }
}
