// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::motion::{self, Easing, Tween};
use egpui::theme::shadow;
use egpui::{ActiveTheme, Badge, BadgeTone, BadgeVariant, tailwind};
use gpui::{
    AnyView, App, Context, ElementId, FontWeight, Hsla, MouseButton, SharedString, Window, div, prelude::*, px,
    relative, rgb,
};

const TAGS: [&str; 4] = ["Next.js", "Framer Motion", "Tailwind", "EasyUI"];

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BadgePage {
        count: 3,
        tags: TAGS.iter().map(|tag| (*tag).into()).collect(),
        leaving: Vec::new(),
        resets: 0,
        pressed: None,
    })
    .into()
}

struct BadgePage {
    count: u32,
    tags: Vec<SharedString>,
    /// Removed tags, still on screen while they fade out.
    leaving: Vec<SharedString>,
    /// How many times the tags came back, so their chips fade in again.
    resets: usize,
    /// The counter button held down: EasyUI's `active:scale-90`.
    pressed: Option<&'static str>,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl BadgePage {
    fn counter_button(
        &self,
        name: &'static str,
        text: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme().clone();
        let press = motion::animate(
            window,
            cx,
            ElementId::Name(format!("badge-press-{name}").into()),
            if self.pressed == Some(name) { 1. } else { 0. },
            Tween::new(0.15, Easing::CubicBezier(0.4, 0., 0.2, 1.)),
        );
        let inset = relative((1. - motion::lerp(1., 0.9, press)) / 2.);
        let hover_bg = hsla(if theme.is_dark() {
            tailwind::NEUTRAL_800
        } else {
            tailwind::NEUTRAL_100
        });
        div()
            .id(name)
            .group(name)
            .relative()
            .size_7()
            .flex()
            .items_center()
            .justify_center()
            .tw_text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.text_muted)
            .hover(|button| button.text_color(theme.text_primary))
            .cursor_pointer()
            .child(
                div()
                    .absolute()
                    .top(inset)
                    .bottom(inset)
                    .left(inset)
                    .right(inset)
                    .rounded_full()
                    .group_hover(name, move |ground| ground.bg(hover_bg)),
            )
            .child(div().relative().child(text))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |page, _, _, cx| {
                    page.pressed = Some(name);
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |page, _, _, cx| {
                page.count = if name == "increase" {
                    page.count + 1
                } else {
                    page.count.saturating_sub(1)
                };
                cx.notify();
            }))
    }
}

impl Render for BadgePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let samples = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap_3()
            .child(
                Badge::new("live")
                    .tone(BadgeTone::Success)
                    .dot(true)
                    .pulse(true)
                    .text("Live status"),
            )
            .child(
                Badge::new("beta")
                    .variant(BadgeVariant::Outline)
                    .tone(BadgeTone::Warning)
                    .text("Beta release"),
            )
            .child(
                Badge::new("standard")
                    .variant(BadgeVariant::Soft)
                    .tone(BadgeTone::Neutral)
                    .text("Standard"),
            );

        let decrease = self.counter_button("decrease", "-", window, cx);
        let increase = self.counter_button("increase", "+", window, cx);
        let counter = div()
            .flex()
            .items_center()
            .gap_2()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme.bg)
            .p_1()
            .shadow(vec![shadow(0., 1., 0., 0., hsla(0x000000).opacity(0.05))])
            .child(decrease)
            .child(
                Badge::new("count")
                    .variant(BadgeVariant::Solid)
                    .tone(BadgeTone::Danger)
                    .text(self.count.to_string()),
            )
            .child(increase);

        // Each chip fades in (`initial`) and out (`exit`) with framer-motion's default for opacity: 0.3s, eased.
        let fade = Tween::new(0.3, Easing::CubicBezier(0.25, 0.1, 0.35, 1.));
        let mut chips = Vec::new();
        let mut gone = Vec::new();
        for tag in TAGS {
            let shown = self.tags.iter().any(|t| t == tag);
            let leaving = self.leaving.iter().any(|t| t == tag);
            if !shown && !leaving {
                continue;
            }
            let key = ElementId::Name(format!("badge-chip-{tag}-{}", self.resets).into());
            let progress = if shown {
                motion::animate_from(window, cx, key, 0., 1., fade)
            } else {
                let exit = motion::animate_from(window, cx, key, 1., 0., fade);
                if exit <= 0. {
                    gone.push(tag);
                }
                exit
            };
            chips.push(
                div().opacity(progress.clamp(0., 1.)).child(
                    Badge::new(ElementId::Name(format!("badge-tag-{tag}").into()))
                        .text(tag)
                        .on_remove(cx.listener(move |page, _, _, cx| {
                            page.tags.retain(|t| t != tag);
                            page.leaving.push(tag.into());
                            cx.notify();
                        })),
                ),
            );
        }
        if !gone.is_empty() {
            self.leaving.retain(|t| !gone.contains(&t.as_ref()));
        }

        let reset = self.tags.is_empty().then(|| {
            div()
                .id("reset-tags")
                .mt_1()
                .tw_text_xs()
                .text_color(hsla(tailwind::SKY_500))
                .cursor_pointer()
                .hover(|button| button.underline())
                .on_click(cx.listener(|page, _, _, cx| {
                    page.tags = TAGS.iter().map(|tag| (*tag).into()).collect();
                    page.leaving.clear();
                    page.resets += 1;
                    cx.notify();
                }))
                .child("Reset tags")
        });

        let chips_box = div()
            .w_full()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.bg)
            .p_4()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(
                div()
                    .tw_text_xs()
                    .text_color(theme.text_muted)
                    .font_weight(FontWeight::MEDIUM)
                    .child("Removable Chips (with exit animations):"),
            )
            .child(div().flex().flex_wrap().gap_2().justify_center().children(chips))
            .children(reset);

        div().w_full().flex().justify_center().child(
            div()
                .id("badge-page")
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_6()
                .p_4()
                .w_full()
                .max_w(px(576.))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|page, _, _, cx| {
                        page.pressed = None;
                        cx.notify();
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|page, _, _, cx| {
                        page.pressed = None;
                        cx.notify();
                    }),
                )
                .child(samples)
                .child(counter)
                .child(chips_box),
        )
    }
}
