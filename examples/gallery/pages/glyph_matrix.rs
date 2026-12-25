// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TrackedText;
use egpui::{ActiveTheme, GlyphMatrix};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*, px, rgb};

use super::effect_controls::{drop_shadow_text, focusable, focusable_with_border, page_ground, round_corners};
use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::theme::shadow;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GlyphMatrixPage {
        color: 0x00ff66,
        speed: 1.2,
        paused: false,
    })
    .into()
}

struct GlyphMatrixPage {
    color: u32,
    speed: f32,
    paused: bool,
}

const COLORS: [u32; 4] = [0x00ff66, 0x00e5ff, 0xff007f, 0xffb000];

impl Render for GlyphMatrixPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let white = gpui::white();
        let mono = theme.font_mono.clone();
        let label = |text: &'static str| {
            div()
                .tw_text_xs()
                .text_color(theme.text_muted)
                .font_family(mono.clone())
                .child(text)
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
                        GlyphMatrix::new("glyph-matrix")
                            .color(rgb(self.color))
                            .head_color(rgb(0xffffff))
                            .speed(self.speed)
                            .paused(self.paused)
                            .interactive(true)
                            .child(
                                div()
                                    .relative()
                                    .h_full()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .px_4()
                                    // `tracking-tight drop-shadow-md`: 0 3px 3px black/0.12.
                                    .child(drop_shadow_text(
                                        || {
                                            div()
                                                .tw_text_4xl()
                                                .font_weight(FontWeight::EXTRA_BOLD)
                                                .font_family(mono.clone())
                                                .text_color(white)
                                                .child(TrackedText::new("Wake up, Neo...", -0.025))
                                        },
                                        0.,
                                        3.,
                                        3.,
                                        gpui::black().opacity(0.12),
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
                                            .font_family(mono.clone())
                                            .text_color(white.opacity(0.8))
                                            .child("Interactive Canvas • Move cursor to scatter glyphs"),
                                    ),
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
                            .child(label("Color:"))
                            .children(COLORS.map(|color| {
                                let selected = self.color == color;
                                let id = ("color", color as usize);
                                let swatch = div()
                                    .id(id)
                                    .size(px(if selected { 26.4 } else { 24. }))
                                    .when(selected, |swatch| swatch.m(px(-1.2)))
                                    .flex_none()
                                    .rounded_full()
                                    .border_2()
                                    .bg(rgb(color))
                                    .cursor_pointer()
                                    .when(selected, |swatch| {
                                        swatch.border_color(white).shadow(vec![shadow(
                                            0.,
                                            0.,
                                            0.,
                                            2.,
                                            white.opacity(0.2),
                                        )])
                                    })
                                    .when(!selected, |swatch| {
                                        swatch
                                            .border_color(gpui::transparent_black())
                                            .opacity(0.7)
                                            .hover(|swatch| swatch.opacity(1.))
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.color = color;
                                        cx.notify();
                                    }));
                                focusable_with_border(swatch, id, px(13.2), 2., window, cx)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(focusable_with_border(
                                div()
                                    .id("pause")
                                    .px_3()
                                    .py_1()
                                    .rounded(theme.rounded_lg())
                                    .bg(theme.surface)
                                    .border_1()
                                    .border_color(theme.border)
                                    .tw_text_xs()
                                    .font_family(mono.clone())
                                    .text_color(theme.text_primary)
                                    .cursor_pointer()
                                    .hover(|button| button.bg(theme.surface_hover))
                                    .child(if self.paused { "▶ Resume" } else { "⏸ Pause" })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.paused = !this.paused;
                                        cx.notify();
                                    })),
                                "pause",
                                theme.rounded_lg(),
                                1.,
                                window,
                                cx,
                            ))
                            .child(div().flex().items_center().gap_2().child(label("Speed:")).children(
                                [0.8, 1.2, 2.0].map(|speed: f32| {
                                    let selected = self.speed == speed;
                                    let id = ("speed", (speed * 10.) as usize);
                                    let chip = div()
                                        .id(id)
                                        .px_2()
                                        .py_0p5()
                                        .rounded(theme.rounded())
                                        .tw_text_xs()
                                        .font_family(mono.clone())
                                        .cursor_pointer()
                                        .when(selected, |chip| chip.bg(theme.text_primary).text_color(theme.bg))
                                        .when(!selected, |chip| {
                                            chip.text_color(theme.text_secondary)
                                                .hover(|chip| chip.text_color(theme.text_primary))
                                        })
                                        .child(format!("{speed}x"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.speed = speed;
                                            cx.notify();
                                        }));
                                    focusable(chip, id, theme.rounded(), window, cx)
                                }),
                            )),
                    ),
            )
    }
}
