// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{SplitButton, SplitButtonOption, SplitButtonSize, SplitButtonVariant};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    let split = |label: &'static str, variant, options: &[(&'static str, &'static str)], cx: &mut App| {
        let options: Vec<_> = options
            .iter()
            .map(|(value, label)| SplitButtonOption::new(*value, *label))
            .collect();
        cx.new(|cx| {
            SplitButton::new(label, cx)
                .variant(variant)
                .size(SplitButtonSize::Md)
                .options(options)
        })
    };
    let buttons = [
        split(
            "Deploy",
            SplitButtonVariant::Primary,
            &[
                ("preview", "Deploy Preview"),
                ("staging", "Deploy Staging"),
                ("rollback", "Rollback Build"),
            ],
            cx,
        ),
        split(
            "Save Draft",
            SplitButtonVariant::Secondary,
            &[
                ("publish", "Publish now"),
                ("schedule", "Schedule post"),
                ("export", "Export JSON"),
            ],
            cx,
        ),
        split(
            "Delete",
            SplitButtonVariant::Danger,
            &[("archive", "Archive instead"), ("purge", "Hard purge")],
            cx,
        ),
    ];
    cx.new(|_| SplitButtonPage { buttons }).into()
}

struct SplitButtonPage {
    buttons: [Entity<SplitButton>; 3],
}

impl Render for SplitButtonPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().flex().justify_center().child(
            div()
                .py_12()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_4()
                .w_full()
                .max_w(px(576.))
                .children(self.buttons.clone()),
        )
    }
}
