// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, DrawCheckbox};
use gpui::{AnyView, App, Context, SharedString, Window, div, prelude::*};

use super::{page, row, section};
use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DrawCheckboxPage {
        controlled: false,
        changed: None,
    })
    .into()
}

struct DrawCheckboxPage {
    controlled: bool,
    changed: Option<SharedString>,
}

impl Render for DrawCheckboxPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().text_secondary;
        page()
            // easyui.site's demo (`draw-checkbox.demo.tsx`).
            .child(
                div().py_12().px_4().flex().flex_col().items_center().gap_4().child(
                    div()
                        .flex()
                        .items_center()
                        .gap_5()
                        .child(
                            DrawCheckbox::new("updates")
                                .default_checked(true)
                                .label("Product updates")
                                .on_change(cx.listener(|this, checked, _, cx| {
                                    this.changed = Some(format!("Product updates: {checked}").into());
                                    cx.notify();
                                })),
                        )
                        .child(DrawCheckbox::new("newsletter").label("Newsletter"))
                        .child(DrawCheckbox::new("beta").indeterminate(true).label("Beta features")),
                ),
            )
            .child(section(
                "Description, controlled and disabled",
                cx,
                row([
                    DrawCheckbox::new("described")
                        .label("Weekly digest")
                        .description("A summary every Monday.")
                        .into_any_element(),
                    DrawCheckbox::new("controlled")
                        .checked(self.controlled)
                        .label("Controlled")
                        .on_change(cx.listener(|this, checked, _, cx| {
                            this.controlled = *checked;
                            cx.notify();
                        }))
                        .into_any_element(),
                    DrawCheckbox::new("disabled-on")
                        .default_checked(true)
                        .disabled(true)
                        .label("Disabled")
                        .into_any_element(),
                    DrawCheckbox::new("disabled-off")
                        .disabled(true)
                        .label("Disabled")
                        .into_any_element(),
                ]),
            ))
            .children(
                self.changed
                    .clone()
                    .map(|text| div().tw_text_sm().text_color(muted).child(text)),
            )
    }
}
