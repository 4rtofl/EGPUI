// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::WalletCard;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WalletCardPage).into()
}

struct WalletCardPage;

impl Render for WalletCardPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(448.)).mx_auto().child(
            WalletCard::new("wallet")
                .balance("$4,566.00")
                .card_type("Mastercard")
                .card_last_four("3040")
                .button_label("Use Wallet")
                .balance_label("Total Balance"),
        )
    }
}
