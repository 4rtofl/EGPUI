// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, TorqueDial};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    let dial = cx.new(|cx| {
        TorqueDial::new(48., cx)
            .min(0.)
            .max(100.)
            .unit("%")
            .label("Master Output Gain")
    });
    cx.new(|_| TorqueDialPage { dial }).into()
}

struct TorqueDialPage {
    dial: Entity<TorqueDial>,
}

impl Render for TorqueDialPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .child(
                div()
                    .p_8()
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .tw_shadow_md()
                    .child(self.dial.clone())
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(theme.text_subtle)
                            .child("Click and drag or use mouse wheel to rotate dial with physical momentum"),
                    ),
            )
    }
}
