// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TrackedText;
use egpui::{ActiveTheme, DotShader};
use gpui::{AnyView, App, Context, FontWeight, Hsla, SharedString, Window, div, prelude::*, px, rgb, rgba};

use super::effect_controls::{Slider, focusable_with_border, muted, page_ground, round_corners, swatch, toolbar};
use egpui::TailwindShadow;
use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DotShaderPage {
        accent_color: 0xf5f5f5,
        spacing: 20.,
        cursor_radius: 160.,
    })
    .into()
}

struct DotShaderPage {
    accent_color: u32,
    spacing: f32,
    cursor_radius: f32,
}

const PRESETS: [u32; 5] = [0xf5f5f5, 0xa3a3a3, 0x00f0ff, 0x10b981, 0xf59e0b];

impl DotShaderPage {
    /// `<label>` with a range input and its value.
    fn range(
        &self,
        cx: &mut Context<Self>,
        (id, label): (&'static str, &'static str),
        value: f32,
        range: (f32, f32),
        value_width: f32,
        set: fn(&mut Self, f32),
    ) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .flex()
            .items_center()
            .gap_1p5()
            .child(label)
            .child(Slider::new(id, value, range, px(80.), move |value, _, cx| {
                entity.update(cx, |this, cx| {
                    set(this, value);
                    cx.notify();
                })
            }))
            .child(
                div()
                    .w(px(value_width))
                    .font_family(cx.theme().font_mono.clone())
                    .text_size(px(11.))
                    .text_color(cx.theme().text_primary)
                    .child(SharedString::from(format!("{value}"))),
            )
    }
}

impl Render for DotShaderPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                toolbar()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(muted("Accent:").font_weight(FontWeight::MEDIUM))
                            .child(div().flex().items_center().gap_1p5().children(PRESETS.map(|color| {
                                let id = ("accent", color as usize);
                                let swatch = swatch(id, color, self.accent_color == color).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.accent_color = color;
                                        cx.notify();
                                    },
                                ));
                                focusable_with_border(swatch, id, px(11.), 1., window, cx)
                            }))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_4()
                            .text_color(rgb(0xa3a3a3))
                            .child(self.range(
                                cx,
                                ("spacing", "Spacing:"),
                                self.spacing,
                                (14., 30.),
                                20.,
                                |this, value| this.spacing = value,
                            ))
                            .child(self.range(
                                cx,
                                ("radius", "Radius:"),
                                self.cursor_radius,
                                (100., 240.),
                                24.,
                                |this, value| this.cursor_radius = value,
                            )),
                    ),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(380.))
                    .rounded(theme.rounded_2xl())
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(0x363636))
                    .bg(theme.bg)
                    .tw_shadow_2xl()
                    .child(
                        DotShader::new("dot-shader")
                            .dot_color(rgba(0xffffff24))
                            .accent_color(rgb(self.accent_color))
                            .spacing(self.spacing)
                            .dot_size(1.5)
                            .cursor_radius(self.cursor_radius)
                            .distortion_strength(0.4)
                            .max_scale(2.4)
                            .child(
                                div()
                                    .relative()
                                    .max_w(px(512.))
                                    .mx_auto()
                                    .p_6()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .mb_3()
                                            .px_3()
                                            .py_1()
                                            .rounded(theme.rounded_md())
                                            .border_1()
                                            .border_color(rgb(0x363636))
                                            .bg(Hsla::from(rgb(0x242424)).opacity(0.9))
                                            .tw_shadow_sm()
                                            .font_family(theme.font_mono.clone())
                                            .text_size(px(11.))
                                            .line_height(px(16.5))
                                            .text_color(rgb(0xa3a3a3))
                                            // `uppercase tracking-wider`
                                            .child(TrackedText::new("POINT PRIMITIVE DOT MATRIX", 0.05)),
                                    )
                                    .child(
                                        div()
                                            .tw_text_4xl()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            // `tracking-tight`
                                            .child(TrackedText::new("Interactive Dot Shader", -0.025)),
                                    )
                                    .child(
                                        div()
                                            .mt_2()
                                            .max_w(px(448.))
                                            .tw_text_sm()
                                            .text_center()
                                            .text_color(rgb(0xa3a3a3))
                                            .child(
                                                "Move your pointer across the canvas to experience magnetic cursor \
                                                 repulsion and proximity illumination.",
                                            ),
                                    ),
                            ),
                    )
                    .child(round_corners(
                        theme.rounded_2xl(),
                        page_ground(cx),
                        rgb(0x363636).into(),
                    )),
            )
    }
}
