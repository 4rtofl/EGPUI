// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TrackedText;
use egpui::{ActiveTheme, SparkleCursorMode, SparkleShape, SparklesCore};
use gpui::{AnyView, App, Context, FontWeight, SharedString, Window, div, prelude::*, px, rgb};

use super::effect_controls::{Slider, focusable, muted, page_ground, round_corners, toolbar};
use egpui::TailwindShadow;
use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SparklesCorePage {
        shape: SparkleShape::Mixed,
        cursor_mode: SparkleCursorMode::Repulse,
        density: 110.,
    })
    .into()
}

struct SparklesCorePage {
    shape: SparkleShape,
    cursor_mode: SparkleCursorMode,
    density: f32,
}

const SHAPES: [(SparkleShape, &str); 4] = [
    (SparkleShape::Circle, "CIRCLE"),
    (SparkleShape::Star, "STAR"),
    (SparkleShape::Cross, "CROSS"),
    (SparkleShape::Mixed, "MIXED"),
];

const CURSOR_MODES: [(SparkleCursorMode, &str); 4] = [
    (SparkleCursorMode::Repulse, "repulse"),
    (SparkleCursorMode::Attract, "attract"),
    (SparkleCursorMode::Sparkle, "sparkle"),
    (SparkleCursorMode::None, "none"),
];

/// `flex items-center gap-1 p-1 rounded-lg bg-[#242424] border border-[#363636]`
pub fn tabs() -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .p_1()
        .rounded(px(14.))
        .bg(rgb(0x242424))
        .border_1()
        .border_color(rgb(0x363636))
}

/// `px-2.5 py-1 rounded-md text-[11px] font-medium`, white when `selected`.
pub fn tab(id: SharedString, label: &'static str, selected: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px_2p5()
        .py_1()
        .rounded(px(11.2))
        .text_size(px(11.))
        // `text-[11px]` keeps the line height of the bar's `text-xs`: 4/3 of the size.
        .line_height(px(11. * 4. / 3.))
        .whitespace_nowrap()
        .cursor_pointer()
        .when(selected, |tab| {
            tab.bg(gpui::white())
                .text_color(gpui::black())
                .font_weight(FontWeight::SEMIBOLD)
                .tw_shadow_sm()
        })
        .when(!selected, |tab| {
            tab.font_weight(FontWeight::MEDIUM)
                .text_color(rgb(0xa3a3a3))
                .hover(|tab| tab.text_color(gpui::white()))
        })
        .child(label)
}

impl Render for SparklesCorePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let entity = cx.entity();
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
                            .gap_3()
                            .child(tabs().children(SHAPES.map(|(shape, label)| {
                                let id: SharedString = format!("shape-{label}").into();
                                let tab = tab(id.clone(), label, self.shape == shape).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.shape = shape;
                                        cx.notify();
                                    },
                                ));
                                focusable(tab, id, px(11.2), window, cx)
                            })))
                            .child(tabs().children(CURSOR_MODES.map(|(mode, label)| {
                                let id: SharedString = format!("cursor-{label}").into();
                                let tab = tab(id.clone(), label, self.cursor_mode == mode).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.cursor_mode = mode;
                                        cx.notify();
                                    },
                                ));
                                focusable(tab, id, px(11.2), window, cx)
                            }))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_size(px(12.))
                            .child(muted("Density:"))
                            .child(Slider::new(
                                "density",
                                self.density,
                                (50., 180.),
                                px(64.),
                                move |value, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.density = value;
                                        cx.notify();
                                    })
                                },
                            ))
                            .child(
                                div()
                                    .w_6()
                                    .font_family(theme.font_mono.clone())
                                    .text_size(px(11.))
                                    .text_color(theme.text_primary)
                                    .child(format!("{}", self.density)),
                            ),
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
                        SparklesCore::new("sparkles-core")
                            .background(rgb(0x151515))
                            .min_size(0.6)
                            .max_size(2.4)
                            .particle_density(self.density)
                            .particle_shape(self.shape)
                            .cursor_mode(self.cursor_mode)
                            .twinkle_speed(1.)
                            .particle_colors([0xffffff, 0xe5e5e5, 0xd4d4d4, 0xa3a3a3, 0x737373].map(rgb))
                            .child(
                                div()
                                    .relative()
                                    .h_full()
                                    .max_w(px(512.))
                                    .mx_auto()
                                    .px_6()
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
                                            .bg(gpui::Hsla::from(rgb(0x242424)).opacity(0.9))
                                            .tw_shadow_sm()
                                            .font_family(theme.font_mono.clone())
                                            .text_size(px(11.))
                                            .line_height(px(16.5))
                                            .text_color(rgb(0xa3a3a3))
                                            // `uppercase tracking-wider`
                                            .child(TrackedText::new("PARTICLE SPARKLES ENGINE", 0.05)),
                                    )
                                    .child(
                                        div()
                                            .tw_text_5xl()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            // `tracking-tight`
                                            .child(TrackedText::new("Sparkles Core", -0.025)),
                                    )
                                    .child(
                                        div()
                                            .mt_3()
                                            .max_w(px(384.))
                                            .tw_text_sm()
                                            .text_center()
                                            .text_color(rgb(0xa3a3a3))
                                            .child(
                                                "Multi-shape geometry, continuous twinkling phase modulation, and \
                                                 cursor repulsion dynamics.",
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
