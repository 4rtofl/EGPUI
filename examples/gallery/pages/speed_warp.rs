// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TrackedText;
use egpui::{ActiveTheme, SpeedWarp};
use gpui::{AnyView, App, Context, FontWeight, SharedString, Window, div, prelude::*, px};

use super::effect_controls::{drop_shadow_text, focusable, page_ground, round_corners};
use egpui::TailwindShadow;
use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SpeedWarpPage {
        speed: 28.,
        star_count: 650,
    })
    .into()
}

struct SpeedWarpPage {
    speed: f32,
    star_count: usize,
}

impl Render for SpeedWarpPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let white = gpui::white();
        let chip = |id: SharedString, label: SharedString, selected: bool| {
            div()
                .id(id)
                .rounded(theme.rounded_lg())
                .tw_text_xs()
                .font_family(theme.font_mono.clone())
                .cursor_pointer()
                .when(selected, |chip| chip.bg(theme.text_primary).text_color(theme.bg))
                .when(!selected, |chip| {
                    chip.text_color(theme.text_secondary)
                        .hover(|chip| chip.text_color(theme.text_primary))
                })
                .child(label)
        };

        div()
            .w_full()
            .max_w(px(768.))
            .mx_auto()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .relative()
                    .h(px(440.))
                    .w_full()
                    .overflow_hidden()
                    .rounded(theme.rounded_2xl())
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.bg)
                    .tw_shadow_2xl()
                    .child(
                        SpeedWarp::new("speed-warp")
                            .speed(self.speed)
                            .star_count(self.star_count),
                    )
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .px_4()
                            // `drop-shadow-lg`: 0 4px 4px black/0.15.
                            .child(drop_shadow_text(
                                || {
                                    div()
                                        .tw_text_5xl()
                                        .font_weight(FontWeight::EXTRA_BOLD)
                                        .text_color(white)
                                        // `tracking-tight`
                                        .child(TrackedText::new("Engage Warp Drive", -0.025))
                                },
                                0.,
                                4.,
                                4.,
                                gpui::black().opacity(0.15),
                            ))
                            .child(
                                div()
                                    .mt_3()
                                    .px_3()
                                    .py_1()
                                    .rounded_full()
                                    .bg(gpui::black().opacity(0.6))
                                    .border_1()
                                    .border_color(white.opacity(0.1))
                                    .tw_text_sm()
                                    .font_family(theme.font_mono.clone())
                                    .text_color(white.opacity(0.8))
                                    .child(format!(
                                        "3D Perspective Hyperspace Simulation • {} Stars",
                                        self.star_count
                                    )),
                            ),
                    )
                    .child(round_corners(theme.rounded_2xl(), page_ground(cx), theme.border)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .p_3()
                    .rounded(theme.rounded_xl())
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .tw_text_xs()
                                    .text_color(theme.text_muted)
                                    .font_family(theme.font_mono.clone())
                                    .child("Warp Speed:"),
                            )
                            .children([12., 28., 48., 70.].into_iter().enumerate().map(|(index, speed)| {
                                let id: SharedString = format!("speed-{index}").into();
                                let chip = chip(id.clone(), format!("Warp {}", index + 1).into(), self.speed == speed)
                                    .px_2p5()
                                    .py_1()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.speed = speed;
                                        cx.notify();
                                    }));
                                focusable(chip, id, theme.rounded_lg(), window, cx)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .tw_text_xs()
                                    .text_color(theme.text_muted)
                                    .font_family(theme.font_mono.clone())
                                    .child("Star Density:"),
                            )
                            .children([300, 650, 1000].map(|count| {
                                let id: SharedString = format!("count-{count}").into();
                                let chip = chip(id.clone(), count.to_string().into(), self.star_count == count)
                                    .rounded(theme.rounded())
                                    .px_2()
                                    .py_0p5()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.star_count = count;
                                        cx.notify();
                                    }));
                                focusable(chip, id, theme.rounded(), window, cx)
                            })),
                    ),
            )
    }
}
