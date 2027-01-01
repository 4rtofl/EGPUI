// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, AvatarStack, AvatarStackItem, AvatarStackOverlap, AvatarStackSize};
use gpui::{AnyView, App, Context, FontWeight, SharedString, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AvatarStackPage {
        size: AvatarStackSize::Lg,
        overlap: AvatarStackOverlap::Md,
        max: 5,
    })
    .into()
}

/// EasyUI's `AVATAR_STACK_DEMO_ITEMS`.
fn people() -> Vec<AvatarStackItem> {
    [
        (1, "photo-1534528741775-53994a69daeb", "Elena Rostova", "Elena"),
        (2, "photo-1507003211169-0a1dd7228f2d", "Marcus Chen", "Marcus"),
        (3, "photo-1494790108377-be9c29b29330", "Sarah Miller", "Sarah"),
        (4, "photo-1500648767791-00dcc994a43e", "David Kim", "David"),
        (5, "photo-1517841905240-472988babdf9", "Aria Taylor", "Aria"),
        (6, "photo-1539571696357-5a69c17a67c6", "James Wilson", "James"),
    ]
    .into_iter()
    .map(|(id, photo, name, alt)| {
        AvatarStackItem::new(id.to_string())
            .src(format!(
                "https://images.unsplash.com/{photo}?w=150&auto=format&fit=crop&q=80"
            ))
            .name(name)
            .alt(alt)
    })
    .collect()
}

struct AvatarStackPage {
    size: AvatarStackSize,
    overlap: AvatarStackOverlap,
    max: usize,
}

impl Render for AvatarStackPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let group = |label: &'static str| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .bg(theme.surface_raised)
                .border_1()
                .border_color(theme.border)
                .p_1()
                .rounded(theme.rounded_xl())
                .child(
                    div()
                        .px_2()
                        .font_family(theme.font_mono.clone())
                        .text_size(px(10.))
                        .text_color(theme.text_muted)
                        .child(label),
                )
        };
        let option = |id: SharedString, label: SharedString, active: bool| {
            div()
                .id(id)
                .px_2p5()
                .py_1()
                .rounded(theme.rounded_lg())
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .map(|button| {
                    if active {
                        button.bg(theme.text_primary).text_color(theme.bg)
                    } else {
                        button
                            .text_color(theme.text_secondary)
                            .hover(|button| button.text_color(theme.text_primary))
                    }
                })
                .child(label)
        };

        let sizes = [
            (AvatarStackSize::Sm, "SM"),
            (AvatarStackSize::Md, "MD"),
            (AvatarStackSize::Lg, "LG"),
            (AvatarStackSize::Xl, "XL"),
        ]
        .map(|(size, label)| {
            option(format!("size-{label}").into(), label.into(), self.size == size).on_click(cx.listener(
                move |page, _, _, cx| {
                    page.size = size;
                    cx.notify();
                },
            ))
        });
        let overlaps = [
            (AvatarStackOverlap::Sm, "SM"),
            (AvatarStackOverlap::Md, "MD"),
            (AvatarStackOverlap::Lg, "LG"),
        ]
        .map(|(overlap, label)| {
            option(format!("overlap-{label}").into(), label.into(), self.overlap == overlap).on_click(cx.listener(
                move |page, _, _, cx| {
                    page.overlap = overlap;
                    cx.notify();
                },
            ))
        });
        let maxes = [3, 4, 5, 6].map(|max| {
            option(format!("max-{max}").into(), max.to_string().into(), self.max == max).on_click(cx.listener(
                move |page, _, _, cx| {
                    page.max = max;
                    cx.notify();
                },
            ))
        });

        div().w_full().flex().justify_center().child(
            div()
                .py_10()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_8()
                .w_full()
                .max_w(px(512.))
                .child(
                    div()
                        .p_8()
                        .rounded(theme.rounded_2xl())
                        .bg(theme.surface_raised.opacity(0.6))
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_h(px(140.))
                        .w_full()
                        .child(
                            AvatarStack::new("demo", people())
                                .size(self.size)
                                .overlap(self.overlap)
                                .max(self.max)
                                .show_tooltip(true)
                                .show_count(true),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap_4()
                        .tw_text_xs()
                        .child(group("Size:").children(sizes))
                        .child(group("Overlap:").children(overlaps))
                        .child(group("Max:").children(maxes)),
                ),
        )
    }
}
