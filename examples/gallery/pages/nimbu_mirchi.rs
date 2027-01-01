// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::NimbuMirchi;
use gpui::{AnyView, App, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| NimbuMirchiPage).into()
}

struct NimbuMirchiPage;

impl Render for NimbuMirchiPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().flex().justify_center().child(
            div().w_full().max_w(gpui::rems(28.)).child(
                NimbuMirchi::new("nimbu-mirchi")
                    .max_rotation(13.)
                    .stiffness_x(55.)
                    .stiffness_y(45.)
                    .damping(9.)
                    .caption("Hanging nimbu-mirchi charm"),
            ),
        )
    }
}
