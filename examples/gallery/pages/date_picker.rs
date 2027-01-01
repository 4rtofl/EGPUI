// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{DatePicker, DateRangePicker};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DatePickerPage).into()
}

struct DatePickerPage;

impl Render for DatePickerPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .h(px(400.))
            .w_full()
            .max_w(px(672.))
            .mx_auto()
            .items_start()
            .justify_center()
            .gap_6()
            .pt_4()
            .child(
                DatePicker::new("date")
                    .placeholder("Pick a date")
                    .w(px(288.))
                    .max_w_full(),
            )
            .child(
                DateRangePicker::new("range")
                    .placeholder("Pick a range")
                    .w(px(288.))
                    .max_w_full(),
            )
    }
}
