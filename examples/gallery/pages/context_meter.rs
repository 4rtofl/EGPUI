// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ContextMeter, ContextMeterBreakdownItem};
use gpui::{AnyView, App, Context, Window, div, prelude::*, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ContextMeterPage { compacted: false }).into()
}

struct ContextMeterPage {
    compacted: bool,
}

/// The demo's `FULL_BREAKDOWN` and, once compacted, its `COMPACTED_BREAKDOWN`.
fn breakdown(compacted: bool) -> Vec<ContextMeterBreakdownItem> {
    [
        ("chat", "Chat", 96_400., 34_200., 0x6d7cff),
        ("files", "Files", 42_800., 24_600., 0x34d1bf),
        ("tools", "Tools", 18_200., 6_400., 0xffb44c),
        ("system", "System", 10_400., 10_400., 0xa78bfa),
        ("memory", "Memory", 7_800., 7_800., 0xff6b8b),
    ]
    .into_iter()
    .map(|(id, label, full, compact, color)| {
        ContextMeterBreakdownItem::new(label, if compacted { compact } else { full })
            .id(id)
            .color(rgb(color))
    })
    .collect()
}

impl Render for ContextMeterPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        div().flex().justify_center().px_5().py_8().child(
            ContextMeter::new("context-meter")
                .total(200_000.)
                .breakdown(breakdown(self.compacted))
                .compact_label(if self.compacted { "Restore" } else { "Compact" })
                .on_compact(move |_, cx| {
                    page.update(cx, |page, cx| {
                        page.compacted = !page.compacted;
                        cx.notify();
                    })
                }),
        )
    }
}
