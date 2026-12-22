// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, OTPInput};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};

use super::{page, section};
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| OTPInputPage::new(window, cx)).into()
}

struct OTPInputPage {
    code: Entity<OTPInput>,
    short: Entity<OTPInput>,
    disabled: Entity<OTPInput>,
    typed: SharedString,
    completed: Option<SharedString>,
}

impl OTPInputPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let page = cx.entity().downgrade();
        let complete_page = page.clone();
        let code = cx.new(|cx| {
            OTPInput::new(window, cx)
                .length(6)
                .auto_focus(true)
                .on_change(move |code, _, cx| {
                    let code = SharedString::from(code.to_owned());
                    page.update(cx, |page, cx| {
                        page.typed = code;
                        cx.notify();
                    })
                    .ok();
                })
                // easyui.site's demo shows the code with `alert`.
                .on_complete(move |code, _, cx| {
                    let code = SharedString::from(code.to_owned());
                    complete_page
                        .update(cx, |page, cx| {
                            page.completed = Some(code);
                            cx.notify();
                        })
                        .ok();
                })
        });
        let short = cx.new(|cx| OTPInput::new(window, cx).length(4).value("12"));
        let disabled = cx.new(|cx| OTPInput::new(window, cx).length(4).value("4821").disabled(true));
        Self {
            code,
            short,
            disabled,
            typed: SharedString::default(),
            completed: None,
        }
    }
}

impl Render for OTPInputPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().text_secondary;
        page()
            // easyui.site's demo (`otp-input.demo.tsx`).
            .child(
                div()
                    .h(px(400.))
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.code.clone()),
            )
            .child(
                div()
                    .tw_text_sm()
                    .text_color(muted)
                    .child(format!("onChange: \"{}\"", self.typed))
                    .children(self.completed.clone().map(|code| format!("  onComplete: \"{code}\""))),
            )
            .child(section("Four boxes, with a value", cx, self.short.clone()))
            .child(section("Disabled", cx, self.disabled.clone()))
    }
}
