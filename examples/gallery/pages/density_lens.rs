// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, DensityLens, tailwind};
use gpui::{AnyElement, AnyView, App, Context, FontWeight, Window, div, prelude::*, px, relative, rems, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DensityLensPage).into()
}

struct DensityLensPage;

/// The card under the lens, sized in rems so that the lens magnifies all of it.
fn topology(_: &mut Window, cx: &mut App) -> AnyElement {
    let theme = cx.theme().clone();
    let node = |name: &'static str| {
        div()
            .p_2()
            .rounded(rems(0.25))
            .bg(theme.surface_raised)
            .border_1()
            .border_color(theme.border)
            .text_color(theme.text_secondary)
            // taffy sizes a grid row to nothing for an item that clips its overflow: the item's text clips it.
            .child(div().truncate().child(name))
    };
    div()
        .p_8()
        .rounded(rems(1.575))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .tw_shadow_md()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_1p5()
                .border_b_1()
                .border_color(theme.border)
                .pb_2p5()
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .font_family(theme.font_mono.clone())
                        .line_height(relative(1.25))
                        .child("Microservice Cluster Topology"),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(rems(0.625))
                        .font_family(theme.font_mono.clone())
                        .text_color(rgb(tailwind::EMERALD_400))
                        .child("STATUS: HEALTHY"),
                ),
        )
        .child(
            div()
                .tw_text_xs()
                .text_color(theme.text_secondary)
                .line_height(relative(1.625))
                .child(
                    "Hover your cursor across this surface to inspect sub-pixel details, high-density telemetry \
                     data, and underlying node architecture without expanding layout.",
                ),
        )
        .child(
            div()
                .grid()
                .grid_cols(3)
                .gap_2()
                .text_center()
                .text_size(rems(0.625))
                .font_family(theme.font_mono.clone())
                .text_color(theme.text_subtle)
                .child(node("NODE_US_EAST_1"))
                .child(node("NODE_EU_CENTRAL"))
                .child(node("NODE_AP_SOUTH")),
        )
        .into_any_element()
}

impl Render for DensityLensPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_6()
            .w_full()
            .max_w(px(576.))
            .mx_auto()
            .overflow_hidden()
            .child(DensityLens::new("lens", topology).lens_size(140.).zoom_scale(2.))
    }
}
