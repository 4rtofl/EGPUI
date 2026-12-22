// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::CircularOrbit;
use gpui::{AnyView, App, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CircularOrbitPage).into()
}

struct CircularOrbitPage;

impl Render for CircularOrbitPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().flex().justify_center().child(
            div().w_full().max_w(gpui::rems(42.)).child(
                CircularOrbit::new("orbit")
                    .title("Orbit")
                    .speed(0.00022)
                    .radius(240.)
                    .pause_on_hover(true),
            ),
        )
    }
}
