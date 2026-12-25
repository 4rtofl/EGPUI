// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::text::TrackedText;
use egpui::{ActiveTheme, Icon, IconName, StickyPageItem, StickyPages};
use gpui::{AnyView, App, Context, FontWeight, Hsla, ScrollHandle, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StickyPagesPage {
        scroll: ScrollHandle::new(),
    })
    .into()
}

struct StickyPagesPage {
    scroll: ScrollHandle,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

const PAGES: [(u32, u32, &str, &str, &str, &str); 3] = [
    (
        0x202020,
        0x242424,
        "01. ARCHITECTURE",
        "Engine Layer",
        "High-Performance Sub-system",
        "Distributed architecture designed for low-latency web interactions with zero layout shifts.",
    ),
    (
        0x242424,
        0x2c2c2c,
        "02. DESIGN SYSTEM",
        "Visual Tokens",
        "Modern Monochromatic Aesthetic",
        "Curated typography, precision spring physics, and physical shadow depth.",
    ),
    (
        0x2c2c2c,
        0x363636,
        "03. PRODUCTION READY",
        "Release Flow",
        "Zero Third-Party Lock-in",
        "Direct code ownership delivered seamlessly via shadcn CLI with full typing.",
    ),
];

impl Render for StickyPagesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let edge = hsla(0x363636);
        let muted = hsla(0xa3a3a3);
        let faint = hsla(0x737373);
        let mono = theme.font_mono.clone();
        let pages = PAGES.map(|(bg, tag_bg, tag, kind, title, text)| {
            // The demo's cards are 300px high with 16px between them: each page is a card and the gap under it.
            StickyPageItem::new().bg(gpui::transparent_black()).content(
                div().size_full().pb_4().child(
                    div()
                        .size_full()
                        .rounded(theme.rounded_2xl())
                        .bg(hsla(bg))
                        .border_1()
                        .border_color(edge)
                        .p_8()
                        .tw_shadow_2xl()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .tw_text_xs()
                                        .font_family(mono.clone())
                                        .text_color(theme.text_primary)
                                        .px_2p5()
                                        .py_1()
                                        .rounded(theme.rounded_md())
                                        .bg(hsla(tag_bg))
                                        .border_1()
                                        .border_color(if tag_bg == 0x363636 { theme.border_hover } else { edge })
                                        .child(tag),
                                )
                                .child(
                                    div()
                                        .tw_text_xs()
                                        .font_family(mono.clone())
                                        .text_color(faint)
                                        .child(kind),
                                ),
                        )
                        .child(
                            div()
                                .child(
                                    div()
                                        .tw_text_2xl()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .child(title),
                                )
                                .child(div().tw_text_sm().text_color(muted).mt_2().max_w(px(448.)).child(text)),
                        ),
                ),
            )
        });

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .p_3()
                    .rounded(theme.rounded_xl())
                    .bg(hsla(0x202020))
                    .border_1()
                    .border_color(edge)
                    .tw_text_xs()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_color(muted)
                            .child(Icon::new(IconName::Layers).color(gpui::white()))
                            .child("Pure Static CSS Stacking · Native browser scrolling with physical shadows"),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_family(mono.clone())
                            .text_color(faint)
                            .child("position: sticky"),
                    ),
            )
            .child(
                div()
                    .id("sticky-scroll")
                    .relative()
                    .w_full()
                    .h(px(460.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .rounded(theme.rounded_2xl())
                    .border_1()
                    .border_color(edge)
                    .bg(theme.bg)
                    .p_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .pb_20()
                            .child(
                                div()
                                    .h_48()
                                    .flex_none()
                                    .rounded(theme.rounded_xl())
                                    .bg(hsla(0x202020))
                                    .border_1()
                                    .border_color(edge)
                                    .p_6()
                                    .flex()
                                    .flex_col()
                                    .justify_center()
                                    .items_center()
                                    .text_center()
                                    .child(
                                        div()
                                            .tw_text_xs()
                                            .font_family(mono.clone())
                                            .text_color(faint)
                                            // `tracking-wider`
                                            .child(TrackedText::new("SCROLL CONTAINER", 0.05)),
                                    )
                                    .child(
                                        div()
                                            .tw_text_xl()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            .mt_1()
                                            .child("Scroll Down to Stack Pages"),
                                    )
                                    .child(div().tw_text_xs().text_color(muted).mt_1().max_w(px(384.)).child(
                                        "Each section locks at the top and stacks over the previous one with elevated top drop shadows.",
                                    )),
                            )
                            .child(
                                StickyPages::new("sticky-pages", self.scroll.clone())
                                    .pages(pages)
                                    .page_height(px(316.))
                                    .stack_offset(16.)
                                    .rounded(false)
                                    .shadow(false)
                                    .border(false),
                            )
                            .child(
                                div()
                                    .h_40()
                                    .flex_none()
                                    .rounded(theme.rounded_xl())
                                    .bg(hsla(0x202020))
                                    .border_1()
                                    .border_color(edge)
                                    .p_6()
                                    .flex()
                                    .flex_col()
                                    .justify_center()
                                    .items_center()
                                    .text_center()
                                    .child(
                                        div()
                                            .tw_text_xs()
                                            .font_family(mono.clone())
                                            .text_color(theme.text_primary)
                                            .child("Natural Flow Resumes"),
                                    )
                                    .child(
                                        div()
                                            .tw_text_xs()
                                            .text_color(faint)
                                            .mt_1()
                                            .child("Normal page scrolling continues smoothly after stack release."),
                                    ),
                            ),
                    ),
            )
    }
}
