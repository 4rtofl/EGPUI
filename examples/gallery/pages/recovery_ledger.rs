// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{LedgerEntry, RecoveryLedger};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RecoveryLedgerPage).into()
}

struct RecoveryLedgerPage;

impl Render for RecoveryLedgerPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().py_6().w_full().max_w(px(512.)).mx_auto().child(
            RecoveryLedger::new(
                "ledger",
                [
                    LedgerEntry::new(
                        "v3",
                        "Just now",
                        "Production Deploy v3.2.0",
                        "Upgraded Web Audio synthesizer engine and added spring tokens.",
                    )
                    .author("Suraj M.")
                    .diff("+ import { motionTransitions } from \"@/lib/motion-tokens\";"),
                    LedgerEntry::new(
                        "v2",
                        "2 hours ago",
                        "Security Patch RS256",
                        "Rotated API signature keys and patched JWT verify route.",
                    )
                    .author("Alex W.")
                    .diff("- const alg = \"HS256\";\n+ const alg = \"RS256\";"),
                    LedgerEntry::new(
                        "v1",
                        "Yesterday",
                        "Initial Schema Release",
                        "Base database schema migration across primary regions.",
                    )
                    .author("DevOps"),
                ],
            )
            .current_entry_id("v3"),
        )
    }
}
