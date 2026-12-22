// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{BeforeAfterImage, BeforeAfterSlider};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BeforeAfterSliderPage).into()
}

const LOFT: &str = "https://images.unsplash.com/photo-1600210492486-724fe5c67fb0?auto=format&fit=crop&w=1400&q=85";

struct BeforeAfterSliderPage;

impl Render for BeforeAfterSliderPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // `max-w-xl px-4 py-4`
        div()
            .w_full()
            .max_w(px(576.))
            .mx_auto()
            .p_4()
            .child(BeforeAfterSlider::new(
                "loft",
                BeforeAfterImage::new(LOFT, "Interior before color grading")
                    .label("Before")
                    .saturate(0.5)
                    .brightness(0.9)
                    .contrast(0.95),
                BeforeAfterImage::new(LOFT, "Interior after color grading").label("After"),
            ))
    }
}
