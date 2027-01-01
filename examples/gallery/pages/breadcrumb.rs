// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::tailwind::{NEUTRAL_900, WHITE};
use egpui::{ActiveTheme, Breadcrumb, BreadcrumbItem, BreadcrumbSeparator, IconName};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BreadcrumbPage {
        separator: BreadcrumbSeparator::Chevron,
    })
    .into()
}

struct BreadcrumbPage {
    separator: BreadcrumbSeparator,
}

impl Render for BreadcrumbPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let choice = |label: &'static str, separator: BreadcrumbSeparator, cx: &mut Context<Self>| {
            let selected = self.separator == separator;
            let (bg, text) = if theme.is_dark() {
                (rgb(WHITE), rgb(NEUTRAL_900))
            } else {
                (rgb(NEUTRAL_900), rgb(WHITE))
            };
            div()
                .id(label)
                .px_2p5()
                .py_1()
                .rounded(theme.rounded_md())
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .map(|button| {
                    if selected {
                        button.bg(bg).text_color(text)
                    } else {
                        button
                            .border_1()
                            .border_color(theme.border)
                            .text_color(theme.text_secondary)
                            .hover(|button| button.text_color(theme.text_primary))
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.separator = separator;
                    cx.notify();
                }))
                .child(label)
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_6()
            .p_4()
            .w_full()
            .max_w(px(576.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .tw_text_xs()
                    .text_color(theme.text_muted)
                    .child("Separator style:")
                    .child(choice("Chevron", BreadcrumbSeparator::Chevron, cx))
                    .child(choice("Slash", BreadcrumbSeparator::Slash, cx)),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .justify_center()
                    .p_4()
                    .rounded(theme.rounded_xl())
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.bg)
                    .tw_shadow_xs()
                    .child(
                        Breadcrumb::new("breadcrumb")
                            .items([
                                BreadcrumbItem::new("Home").href("#").icon(IconName::House),
                                BreadcrumbItem::new("Components").href("#"),
                                BreadcrumbItem::new("Navigation").href("#"),
                                BreadcrumbItem::new("EasyUI").href("#"),
                                BreadcrumbItem::new("Breadcrumb"),
                            ])
                            .separator(self.separator)
                            .max_items(4),
                    ),
            )
    }
}
