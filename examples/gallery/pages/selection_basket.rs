// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, Icon, IconName, SelectionBasket, SelectionBasketMode};
use gpui::{AnyView, App, Context, FocusHandle, FontWeight, Hsla, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SelectionBasketPage {
        selected: vec!["item-1", "item-3"],
        select_all: cx.focus_handle().tab_stop(true),
    })
    .into()
}

/// EasyUI's `SelectionBasketShowcase`: four files to select, over a basket kept inside the card.
struct SelectionBasketPage {
    /// The `<button>` above the list.
    select_all: FocusHandle,
    selected: Vec<&'static str>,
}

const ITEMS: [(&str, &str, &str, &str); 4] = [
    ("item-1", "invoice_oct_2026.pdf", "2.4 MB", "PDF"),
    ("item-2", "design_system_tokens.json", "84 KB", "JSON"),
    ("item-3", "customer_churn_analytics.csv", "1.8 MB", "CSV"),
    ("item-4", "production_ssl_certificates.pem", "12 KB", "KEY"),
];

impl SelectionBasketPage {
    fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selected = if self.selected.len() == ITEMS.len() {
            Vec::new()
        } else {
            ITEMS.iter().map(|item| item.0).collect()
        };
        cx.notify();
    }
}

impl Render for SelectionBasketPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let all = self.selected.len() == ITEMS.len();
        let rows = ITEMS.iter().map(|&(id, name, size, kind)| {
            let checked = self.selected.contains(&id);
            let hover = (theme.surface_raised, theme.text_primary);
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_between()
                .p_3()
                .rounded(theme.rounded_xl())
                .border_1()
                .cursor_pointer()
                .map(|row| {
                    if checked {
                        row.bg(theme.surface_raised)
                            .border_color(theme.border_hover)
                            .text_color(rgb(0xffffff))
                            .tw_shadow_xs()
                    } else {
                        row.bg(theme.surface)
                            .border_color(theme.border)
                            .text_color(theme.text_secondary)
                            .hover(move |style| style.bg(hover.0).text_color(hover.1))
                    }
                })
                .on_click(cx.listener(move |page, _, _, cx| {
                    if let Some(index) = page.selected.iter().position(|selected| *selected == id) {
                        page.selected.remove(index);
                    } else {
                        page.selected.push(id);
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .size_4()
                                .rounded(theme.rounded())
                                .border_1()
                                .flex()
                                .items_center()
                                .justify_center()
                                .map(|check| {
                                    if checked {
                                        check.bg(rgb(0xfafafa)).border_color(rgb(0xfafafa)).child(
                                            Icon::new(IconName::Check)
                                                .size(px(12.))
                                                .stroke_width(3.)
                                                .color(Hsla::from(rgb(0x050505))),
                                        )
                                    } else {
                                        check.border_color(theme.border).bg(theme.surface_raised)
                                    }
                                }),
                        )
                        .child(div().tw_text_xs().font_family(theme.font_mono.clone()).child(name)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(10.))
                        .font_family(theme.font_mono.clone())
                        .text_color(theme.text_subtle)
                        .child(kind)
                        .child("·")
                        .child(size),
                )
        });
        div().w_full().child(
            div()
                .relative()
                .w_full()
                .max_w(px(576.))
                .mx_auto()
                .min_h(px(340.))
                .p_4()
                .pb_16()
                .rounded(theme.rounded_2xl())
                .border_1()
                .border_color(theme.border)
                .bg(theme.surface)
                .flex()
                .flex_col()
                .justify_between()
                .tw_shadow_md()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .px_1()
                                .tw_text_xs()
                                .text_color(theme.text_subtle)
                                .font_family(theme.font_mono.clone())
                                .child("Select items to trigger bottom toolbar")
                                .child(
                                    div()
                                        .id("select-all")
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::NORMAL)
                                        .text_color(theme.text_secondary)
                                        .hover(|style| style.text_color(rgb(0xffffff)))
                                        .underline()
                                        .cursor_pointer()
                                        .relative()
                                        .track_focus(&self.select_all)
                                        .on_click(cx.listener(|page, _, _, cx| page.select_all(cx)))
                                        .child(if all { "Deselect All" } else { "Select All" })
                                        // The page's `:focus-visible` outline: 2px, 2px out.
                                        .when(egpui::focus::is_focus_visible(&self.select_all, window, cx), |button| {
                                            button.child(
                                                div()
                                                    .absolute()
                                                    .top(px(-4.))
                                                    .left(px(-4.))
                                                    .right(px(-4.))
                                                    .bottom(px(-4.))
                                                    .rounded(px(4.))
                                                    .border_2()
                                                    .border_color(theme.indicator_active),
                                            )
                                        }),
                                ),
                        )
                        .child(div().flex().flex_col().gap_1p5().children(rows)),
                )
                .child(
                    SelectionBasket::new("basket", self.selected.len())
                        .mode(SelectionBasketMode::Contained)
                        .total_count(ITEMS.len())
                        .on_clear_selection(cx.listener(|page, _, _, cx| {
                            page.selected.clear();
                            cx.notify();
                        }))
                        .on_select_all(cx.listener(|page, _, _, cx| page.select_all(cx))),
                ),
        )
    }
}
