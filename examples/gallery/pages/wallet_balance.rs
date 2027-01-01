// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::WalletBalance;
use gpui::{AnyView, App, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WalletBalancePage).into()
}

struct WalletBalancePage;

impl Render for WalletBalancePage {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        // The demo's `max-w-[360px]` loses to the component's own `max-w-[400px]` on easyui.site, so it is left out.
        div()
            .flex()
            .w_full()
            .items_center()
            .justify_center()
            .py_6()
            .child(WalletBalance::new("wallet"))
    }
}
