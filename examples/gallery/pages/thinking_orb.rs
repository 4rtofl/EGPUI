// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, Appearance, Theme, ThinkingOrb, ThinkingOrbState, TrackedText};
use gpui::{AnyView, App, Context, Div, FontWeight, Hsla, SharedString, Stateful, Window, div, prelude::*, px, rgb};

use super::meteors::demo_button;
use egpui::TailwindShadow;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    let appearance = cx.theme().appearance;
    cx.new(|_| ThinkingOrbPage {
        state: ThinkingOrbState::Working,
        size: 80.,
        speed: 1.,
        paused: false,
        dark: appearance == Appearance::Dark,
        appearance,
    })
    .into()
}

struct ThinkingOrbPage {
    state: ThinkingOrbState,
    size: f32,
    speed: f32,
    paused: bool,
    dark: bool,
    /// The theme last seen: the demo follows the site's theme when it changes.
    appearance: Appearance,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn capitalized(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A small option button of the control panel.
fn option(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let button = demo_button(id.into(), theme.rounded(), 1., window, cx)
        .flex_1()
        .flex()
        .justify_center()
        .py_1()
        .text_size(px(11.))
        .rounded(theme.rounded())
        .border_1()
        .cursor_pointer()
        .child(label.into());
    if active {
        button
            .bg(theme.text_primary)
            .text_color(theme.bg)
            .font_weight(FontWeight::BOLD)
            .border_color(theme.text_primary)
    } else {
        let hover = theme.text_primary;
        button
            .bg(theme.surface_raised)
            .border_color(theme.border)
            .text_color(theme.text_secondary)
            .hover(move |button| button.text_color(hover))
    }
}

/// The label is an inline span in a block, so `space-y-*` gives it no margin and its line is the block's 24px
/// line; on the shared baseline its 13px box sits 7.5px down (measured on easyui.site). `tracking` is its
/// `tracking-*` in em.
fn label(text: impl Into<SharedString>, tracking: f32, theme: &Theme) -> Div {
    div()
        .h(px(24.))
        .pt(px(7.5))
        .text_size(px(10.))
        .line_height(px(13.))
        .font_family(theme.font_mono.clone())
        .text_color(theme.text_muted)
        .child(TrackedText::new(text.into().to_uppercase(), tracking))
}

impl Render for ThinkingOrbPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        if theme.appearance != self.appearance {
            self.appearance = theme.appearance;
            self.dark = theme.is_dark();
        }
        let dark = self.dark;

        let display = div()
            .w_full()
            .max_w(gpui::rems(32.))
            .min_h(px(260.))
            .rounded(theme.rounded_2xl())
            .border_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p_8()
            .map(|display| {
                if dark {
                    display.bg(hex(0x070709)).border_color(hex(0x222227))
                } else {
                    display.bg(hex(0xf4f4f6)).border_color(hex(0xe2e2e8))
                }
            })
            .child(
                ThinkingOrb::new("orb")
                    .state(self.state)
                    .size(self.size)
                    .speed(self.speed)
                    .dark(dark)
                    .paused(self.paused),
            )
            .child(
                div().mt_6().flex().items_center().gap_2().child(
                    div()
                        .flex()
                        .text_size(px(11.))
                        .font_family(theme.font_mono.clone())
                        .px_3()
                        .py_1()
                        .rounded(theme.rounded_md())
                        .border_1()
                        .map(|pill| {
                            if dark {
                                pill.bg(hex(0x121216))
                                    .border_color(hex(0x27272f))
                                    .text_color(hex(0xd4d4d4))
                            } else {
                                pill.bg(hex(0xffffff))
                                    .border_color(hex(0xd4d4d4))
                                    .text_color(hex(0x262626))
                            }
                        })
                        // `tracking-wider`.
                        .child(TrackedText::new("state: ", 0.05))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(TrackedText::new(self.state.name(), 0.05)),
                        )
                        .child(TrackedText::new(format!(" • {}px • {}x", self.size, self.speed), 0.05)),
                ),
            );

        let states = div()
            .flex()
            .flex_col()
            .child(label("Cognitive State Preset", 0.05, &theme))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1p5()
                    .children(ThinkingOrbState::ALL.map(|state| {
                        let active = state == self.state;
                        let button = demo_button(
                            state.name(),
                            theme.rounded_lg(),
                            if active { 0. } else { 1. },
                            window,
                            cx,
                        )
                        .px_2p5()
                        .py_1()
                        .rounded(theme.rounded_lg())
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state = state;
                            cx.notify();
                        }))
                        .child(capitalized(state.name()));
                        if active {
                            button
                                .bg(theme.text_primary)
                                .text_color(theme.bg)
                                .font_weight(FontWeight::SEMIBOLD)
                                .tw_shadow_xs()
                        } else {
                            let (hover_text, hover_border) = (theme.text_primary, theme.border_hover);
                            button
                                .bg(theme.surface_raised)
                                .border_1()
                                .border_color(theme.border)
                                .text_color(theme.text_secondary)
                                .hover(move |button| button.text_color(hover_text).border_color(hover_border))
                        }
                    })),
            );

        let sizes = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(label(format!("Size ({}px)", self.size), 0., &theme))
            .child(div().flex().gap_1().children([40., 64., 80., 110.].map(|size: f32| {
                option(
                    format!("size-{size}"),
                    size.to_string(),
                    self.size == size,
                    &theme,
                    window,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.size = size;
                    cx.notify();
                }))
            })));
        let speeds = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(label("Speed", 0., &theme))
            .child(div().flex().gap_1().children([0.5, 1., 1.5, 2.].map(|speed: f32| {
                option(
                    format!("speed-{speed}"),
                    format!("{speed}x"),
                    self.speed == speed,
                    &theme,
                    window,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.speed = speed;
                    cx.notify();
                }))
            })));
        let atmosphere = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(label("Atmosphere", 0., &theme))
            .child(
                option(
                    "atmosphere",
                    if dark { "Dark (White)" } else { "Light (Dark)" },
                    dark,
                    &theme,
                    window,
                    cx,
                )
                .font_weight(FontWeight::MEDIUM)
                .when(!dark, |button| button.text_color(theme.text_primary))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dark = !this.dark;
                    cx.notify();
                })),
            );
        let playback = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(label("Playback", 0., &theme))
            .child(
                option(
                    "playback",
                    if self.paused { "Paused" } else { "Playing" },
                    self.paused,
                    &theme,
                    window,
                    cx,
                )
                .font_weight(FontWeight::MEDIUM)
                .when(!self.paused, |button| button.text_color(theme.text_primary))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.paused = !this.paused;
                    cx.notify();
                })),
            );

        // taffy 0.9 lays a flex box of no set width out at its width before `max_w`, and keeps those heights, so
        // the box takes `max_w` as a block and the flex box inside fills it.
        let controls = div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(theme.rounded_xl())
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .child(states)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(theme.border)
                    .child(sizes)
                    .child(speeds)
                    .child(atmosphere)
                    .child(playback),
            );

        div().w_full().py_2().child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_6()
                .py_6()
                .child(display)
                .child(div().w_full().max_w(gpui::rems(32.)).child(controls)),
        )
    }
}
