// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{PaymentReceiptPrinter, ReceiptItem};
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PaymentReceiptPrinterPage).into()
}

struct PaymentReceiptPrinterPage;

impl Render for PaymentReceiptPrinterPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().py_4().w_full().flex().justify_center().child(
            PaymentReceiptPrinter::new("receipt")
                .merchant("EasyUI Store")
                .merchant_subtext("Official Component Registry")
                .order_number("#4821")
                .items([
                    ReceiptItem::new("EasyUI Pro License", "$200.00")
                        .quantity(1)
                        .tag("Annual"),
                    ReceiptItem::new("Framer Motion Pack", "$20.00")
                        .quantity(1)
                        .description("Micro-interactions & physics"),
                ])
                .subtotal("$220.00")
                .total("$220.00")
                .payment_method("Apple Pay •••• 4242")
                .message("Thank you for your order!")
                .auto_print(true)
                .show_actions(true),
        )
    }
}
