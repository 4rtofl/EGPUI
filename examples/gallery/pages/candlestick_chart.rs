// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::chart::SegmentedControl;
use egpui::tailwind::{
    EMERALD_400, EMERALD_500, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600,
    NEUTRAL_800, NEUTRAL_900, WHITE,
};
use egpui::theme::{ActiveTheme, shadow};
use egpui::{CandlestickChart, CandlestickChartTheme, TrackedText};
use gpui::{AnyView, App, Context, Div, FocusHandle, Hsla, Window, div, prelude::*, px, rgb, rgba};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| CandlestickPage {
        preview: Preview::Live,
        theme: CandlestickChartTheme::Auto,
        width: Width::Desktop,
        show_grid: true,
        show_volume: true,
        chips: [cx.focus_handle().tab_stop(true), cx.focus_handle().tab_stop(true)],
    })
    .into()
}

#[derive(Clone, Copy, PartialEq)]
enum Preview {
    Live,
    Loading,
    Empty,
    Error,
}

#[derive(Clone, Copy, PartialEq)]
enum Width {
    Desktop,
    Mobile,
}

struct CandlestickPage {
    preview: Preview,
    theme: CandlestickChartTheme,
    width: Width,
    show_grid: bool,
    show_volume: bool,
    /// The toggle chips' focus: they are `<button>`s.
    chips: [FocusHandle; 2],
}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// CSS's `outline` and `ring` around a box with corners of `radius`.
fn outline(radius: f32, width: f32, offset: f32, color: Hsla) -> Div {
    egpui::focus::outline(px(radius), width, offset, color)
}

/// The demo's `ToggleChip`.
fn toggle_chip(
    id: &'static str,
    label: &'static str,
    pressed: bool,
    focus: &FocusHandle,
    window: &Window,
    cx: &mut Context<CandlestickPage>,
    on_click: impl Fn(&mut CandlestickPage) + 'static,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let dark = theme.is_dark();
    let pick = |light: u32, dark_color: u32| color(if dark { dark_color } else { light });
    let focus_visible = egpui::focus::is_focus_visible(focus, window, cx);
    let mut chip = div()
        .id(id)
        .track_focus(focus)
        .relative()
        .flex()
        .h_8()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_3()
        .text_size(px(12.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(div().size_1p5().rounded_full().bg(if pressed {
            pick(EMERALD_400, EMERALD_500)
        } else {
            pick(NEUTRAL_300, NEUTRAL_600)
        }))
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| {
            on_click(this);
            cx.notify();
        }));
    if pressed {
        chip = chip
            .bg(pick(NEUTRAL_900, WHITE))
            .text_color(pick(WHITE, NEUTRAL_900))
            .shadow(vec![shadow(0., 1., 2., 0., rgba(0x0000000d).into())]);
    } else {
        let ring: Hsla = if dark { rgba(0xffffff17) } else { rgba(0x00000012) }.into();
        let hover_ground: Hsla = if dark { rgba(0xffffff0f) } else { rgba(0x0000000a) }.into();
        let hover_text = pick(NEUTRAL_800, NEUTRAL_200);
        chip = chip
            .text_color(color(NEUTRAL_500))
            .hover(move |style| style.bg(hover_ground).text_color(hover_text));
        // `ring-1`, which `focus-visible:ring-2` takes the place of: a line, as a GPUI box shadow would also paint
        // under the chip.
        if !focus_visible {
            chip = chip.child(outline(9999., 1., 0., ring));
        }
    }
    if focus_visible {
        // `focus-visible:ring-2 focus-visible:ring-neutral-400/70 dark:focus-visible:ring-white/40`, and the page's
        // outline: 2px of `indicator_active`, 2px out.
        let ring: Hsla = if dark {
            rgba(0xffffff66).into()
        } else {
            color(NEUTRAL_400).opacity(0.7)
        };
        chip = chip
            .child(outline(9999., 2., 0., ring))
            .child(outline(9999., 2., 2., theme.indicator_active));
    }
    chip
}

impl Render for CandlestickPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let mobile = self.width == Width::Mobile;
        let [grid_focus, volume_focus] = self.chips.clone();
        let mut chart = CandlestickChart::new("candles")
            .theme(self.theme)
            .height(if mobile { 300. } else { 360. })
            .show_grid(self.show_grid)
            .show_volume(self.show_volume)
            .loading(self.preview == Preview::Loading)
            .on_retry({
                let page = cx.entity().downgrade();
                move |_, cx| {
                    let _ = page.update(cx, |this, cx| {
                        this.preview = Preview::Live;
                        cx.notify();
                    });
                }
            });
        if self.preview == Preview::Error {
            chart = chart.error("The market data feed is unavailable right now. Check the connection and try again.");
        }
        if self.preview == Preview::Empty {
            chart = chart.data(Vec::new());
        }
        let mut frame = div().w_full();
        if mobile {
            frame = frame.mx_auto().max_w(px(380.));
        }
        div()
            .w_full()
            .max_w(px(896.))
            .min_w_0()
            .child(
                div()
                    .mb_3()
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .justify_between()
                    .gap_x_4()
                    .gap_y_3()
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(color(NEUTRAL_500))
                                    .child(TrackedText::new("MARKET DATA · NASDAQ", 0.16)),
                            )
                            .child(
                                div()
                                    .mt_0p5()
                                    .text_size(px(14.))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(color(if dark { NEUTRAL_100 } else { NEUTRAL_900 }))
                                    .child(TrackedText::new("Candlestick chart preview", -0.01)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                SegmentedControl::new("candle-theme", self.theme)
                                    .option(CandlestickChartTheme::Auto, "Auto")
                                    .option(CandlestickChartTheme::Light, "Light")
                                    .option(CandlestickChartTheme::Dark, "Dark")
                                    .on_change(cx.listener(|this, theme: &CandlestickChartTheme, _, cx| {
                                        this.theme = *theme;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                SegmentedControl::new("candle-width", self.width)
                                    .option(Width::Desktop, "Desktop")
                                    .option(Width::Mobile, "Mobile")
                                    .on_change(cx.listener(|this, width: &Width, _, cx| {
                                        this.width = *width;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(frame.child(chart))
            .child(
                div()
                    .mt_3()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_x_4()
                    .gap_y_2()
                    .child(
                        SegmentedControl::new("candle-state", self.preview)
                            .option(Preview::Live, "Live")
                            .option(Preview::Loading, "Loading")
                            .option(Preview::Empty, "Empty")
                            .option(Preview::Error, "Error")
                            .on_change(cx.listener(|this, preview: &Preview, _, cx| {
                                this.preview = *preview;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_1p5()
                            .child(toggle_chip(
                                "candle-grid",
                                "Grid",
                                self.show_grid,
                                &grid_focus,
                                window,
                                cx,
                                |this| this.show_grid = !this.show_grid,
                            ))
                            .child(toggle_chip(
                                "candle-volume",
                                "Volume",
                                self.show_volume,
                                &volume_focus,
                                window,
                                cx,
                                |this| this.show_volume = !this.show_volume,
                            )),
                    ),
            )
    }
}
