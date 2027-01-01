// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TrackedText;
use std::time::Duration;

use egpui::{ActiveTheme, CarDirection, CarSize, CarSmokePageTransition, SmokeDensity, TailwindText, tailwind};
use gpui::{AnyView, App, Context, FontWeight, SharedString, Task, Window, div, prelude::*, px, rgb};

use super::effect_controls::focusable;
use egpui::TailwindShadow;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CarSmokePageTransitionPage {
        direction: CarDirection::LeftToRight,
        smoke_density: SmokeDensity::Medium,
        car_size: CarSize::Md,
        status: None,
        clear: None,
    })
    .into()
}

struct CarSmokePageTransitionPage {
    direction: CarDirection,
    smoke_density: SmokeDensity,
    car_size: CarSize,
    status: Option<SharedString>,
    clear: Option<Task<()>>,
}

impl CarSmokePageTransitionPage {
    fn complete(&mut self, cx: &mut Context<Self>) {
        self.status = Some("Transition completed".into());
        self.clear = Some(cx.spawn(async move |page, cx| {
            cx.background_executor().timer(Duration::from_millis(2500)).await;
            page.update(cx, |page, cx| {
                page.status = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

/// One of the showcase's segmented controls: `p-0.5 rounded-xl bg-surface border`.
fn segmented<T: Copy + PartialEq + 'static>(
    id: &'static str,
    options: &[(T, &'static str)],
    selected: T,
    padding_x: f32,
    window: &mut Window,
    cx: &mut Context<CarSmokePageTransitionPage>,
    pick: fn(&mut CarSmokePageTransitionPage, T),
) -> impl IntoElement {
    let theme = cx.theme().clone();
    div()
        .flex()
        .items_center()
        .p_0p5()
        .rounded(theme.rounded_xl())
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .children(options.iter().enumerate().map(|(index, &(value, label))| {
            let chosen = value == selected;
            let button = div()
                .id((id, index))
                .px(px(padding_x))
                .py_1()
                .rounded(theme.rounded_lg())
                // `text-[11px]` keeps the bar's `text-xs` line height, 4/3 of the size.
                .text_size(px(11.))
                .line_height(px(11. * 4. / 3.))
                .cursor_pointer()
                .when(chosen, |button| {
                    button
                        .bg(theme.text_primary)
                        .text_color(theme.bg)
                        .font_weight(FontWeight::SEMIBOLD)
                        .tw_shadow_xs()
                })
                .when(!chosen, |button| {
                    let hover = theme.text_primary;
                    button
                        .text_color(theme.text_muted)
                        .hover(move |button| button.text_color(hover))
                })
                .on_click(cx.listener(move |page, _, _, cx| {
                    pick(page, value);
                    cx.notify();
                }))
                .child(label);
            focusable(button, (id, index), theme.rounded_lg(), window, cx)
        }))
}

impl Render for CarSmokePageTransitionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let small = f32::from(window.viewport_size().width) >= 640.;
        let label = |text: &'static str| {
            div()
                .px_1()
                .text_size(px(10.))
                .line_height(px(10. * 4. / 3.))
                .text_color(theme.text_muted)
                .child(text)
        };
        let divider = || small.then(|| div().w_px().h_4().bg(theme.border));
        // The showcase's trigger: a `<button>` inside the component's own, so a second tab stop.
        let launch = div()
            .id("launch")
            .flex()
            .items_center()
            .gap_2()
            .rounded(theme.rounded_xl())
            .px_6()
            .py_3()
            .bg(theme.text_primary)
            .text_color(theme.bg)
            .font_weight(FontWeight::MEDIUM)
            .map(|button| {
                if small {
                    button.tw_text_sm()
                } else {
                    button.tw_text_xs()
                }
            })
            .tw_shadow_md()
            .cursor_pointer()
            .hover(|button| button.opacity(0.9))
            // `tracking-tight`: -0.025em of 14px, which the 12px arrow takes in px.
            .child(TrackedText::new("Launch Transition", -0.025))
            .child(
                div()
                    .font_family(theme.font_mono.clone())
                    .tw_text_xs()
                    .opacity(0.6)
                    .child(TrackedText::px("→", px(-0.35))),
            );
        let launch = focusable(launch, "launch", theme.rounded_xl(), window, cx);
        div()
            .w_full()
            .py_4()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .py(px(if small { 64. } else { 48. }))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_8()
                    .w_full()
                    .px_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                CarSmokePageTransition::new("car-smoke-page-transition")
                                    .direction(self.direction)
                                    .smoke_density(self.smoke_density)
                                    .car_size(self.car_size)
                                    .on_transition_complete({
                                        let page = cx.entity();
                                        move |_, cx| page.update(cx, |page, cx| page.complete(cx))
                                    })
                                    .child(launch),
                            )
                            .child(
                                div()
                                    .font_family(theme.font_mono.clone())
                                    .tw_text_xs()
                                    .text_color(theme.text_muted)
                                    .child(match &self.status {
                                        Some(status) => div()
                                            .text_color(rgb(tailwind::EMERALD_400))
                                            .child(format!("✓ {status}"))
                                            .into_any_element(),
                                        None => "Click to trigger Ferrari drift & smoke transition".into_any_element(),
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_center()
                            .gap_3()
                            .p_1p5()
                            .rounded(theme.rounded_2xl())
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .font_family(theme.font_mono.clone())
                            .tw_text_xs()
                            .child(segmented(
                                "direction",
                                &[(CarDirection::LeftToRight, "LTR"), (CarDirection::RightToLeft, "RTL")],
                                self.direction,
                                10.,
                                window,
                                cx,
                                |page, value| page.direction = value,
                            ))
                            .children(divider())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(label("SMOKE"))
                                    .child(segmented(
                                        "smoke",
                                        &[
                                            (SmokeDensity::Low, "Low"),
                                            (SmokeDensity::Medium, "Medium"),
                                            (SmokeDensity::High, "High"),
                                        ],
                                        self.smoke_density,
                                        8.,
                                        window,
                                        cx,
                                        |page, value| page.smoke_density = value,
                                    )),
                            )
                            .children(divider())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(label("SIZE"))
                                    .child(segmented(
                                        "size",
                                        &[(CarSize::Sm, "SM"), (CarSize::Md, "MD"), (CarSize::Lg, "LG")],
                                        self.car_size,
                                        8.,
                                        window,
                                        cx,
                                        |page, value| page.car_size = value,
                                    )),
                            ),
                    ),
            )
    }
}
