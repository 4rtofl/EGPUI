// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::RocketPartyPopper;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RocketPartyPopperPage).into()
}

struct RocketPartyPopperPage;

impl Render for RocketPartyPopperPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // easyui.site's preview (`min-h-[440px] p-8 flex items-center`) sets the demo in the middle of its height,
        // which leaves the rocket's flight and the confetti above it room in the page.
        div().min_h(px(376.)).flex().items_center().child(
            div().w_full().py_8().flex().justify_center().child(
                RocketPartyPopper::new("rocket-party-popper")
                    .title("Mission Accomplished")
                    .description("All registry sync, lint, and SEO checks passed.")
                    .metric("58 Components Live"),
            ),
        )
    }
}
