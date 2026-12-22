// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, Icon, IconName, RainbowButton, RainbowButtonSize, RainbowButtonVariant};
use gpui::{
    AnyView, App, Bounds, Context, FontWeight, MouseButton, Pixels, SharedString, Window, canvas, div, prelude::*, px,
    rgb,
};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RainbowButtonPage {
        variant: RainbowButtonVariant::Default,
        size: RainbowButtonSize::Default,
        speed: 3,
        glow: true,
        clicks: 0,
        track: Bounds::default(),
    })
    .into()
}

/// EasyUI's `RainbowButtonLiveShowcase`: the variant, the size, the glow and the speed of the button, and how many
/// times it was clicked.
struct RainbowButtonPage {
    variant: RainbowButtonVariant,
    size: RainbowButtonSize,
    speed: u32,
    glow: bool,
    clicks: u32,
    /// Where the speed's range was drawn, to turn a pointer's position into a speed.
    track: Bounds<Pixels>,
}

impl RainbowButtonPage {
    fn set_speed_at(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let width = f32::from(self.track.size.width).max(1.);
        let t = (f32::from(x - self.track.origin.x) / width).clamp(0., 1.);
        self.speed = (1. + t * 5.).round() as u32;
        cx.notify();
    }
}

/// A button of a segmented control in EasyUI's toolbar.
fn segment(id: SharedString, label: SharedString, selected: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded(px(11.2))
        .text_size(px(11.))
        .cursor_pointer()
        .map(|item| {
            if selected {
                item.bg(rgb(0xffffff))
                    .text_color(rgb(0x000000))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tw_shadow_sm()
            } else {
                item.font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(0xa3a3a3))
                    .hover(|item| item.text_color(rgb(0xffffff)))
            }
        })
        .child(label)
}

fn group() -> gpui::Div {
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

impl Render for RainbowButtonPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let glow_focus = super::effect_controls::focus_handle("glow", window, cx);
        let glow_visible = egpui::focus::is_focus_visible(&glow_focus, window, cx);
        let indicator = theme.indicator_active;
        let variants = [
            (RainbowButtonVariant::Default, "default"),
            (RainbowButtonVariant::Outline, "outline"),
        ];
        let sizes = [
            (RainbowButtonSize::Sm, "SM"),
            (RainbowButtonSize::Default, "DEFAULT"),
            (RainbowButtonSize::Lg, "LG"),
        ];
        let page = cx.entity().downgrade();
        let fraction = (self.speed as f32 - 1.) / 5.;

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .p_3()
            .rounded(px(19.6))
            .bg(rgb(0x202020))
            .border_1()
            .border_color(rgb(0x363636))
            .tw_text_xs()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(group().children(variants.map(|(variant, label)| {
                        segment(format!("variant-{label}").into(), label.into(), self.variant == variant).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.variant = variant;
                                cx.notify();
                            }),
                        )
                    })))
                    .child(group().children(sizes.map(|(size, label)| {
                        segment(format!("size-{label}").into(), label.into(), self.size == size).on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.size = size;
                                cx.notify();
                            },
                        ))
                    }))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .text_color(rgb(0xa3a3a3))
                    .child(
                        // `<input type="checkbox">`: a tab stop that Space toggles, and not Enter.
                        div()
                            .id("glow")
                            .track_focus(&glow_focus)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, event, _, cx| {
                                if egpui::focus::clicked_by(event, gpui::KeyboardButton::Space) {
                                    this.glow = !this.glow;
                                    cx.notify();
                                }
                            }))
                            .child(
                                div()
                                    .relative()
                                    .size(px(13.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(3.))
                                    .border_1()
                                    .border_color(rgb(0x767676))
                                    .when(self.glow, |check| {
                                        check
                                            .bg(rgb(0xffffff))
                                            .border_color(rgb(0xffffff))
                                            .child(Icon::new(IconName::Check).size(px(11.)).color(rgb(0x000000)))
                                    })
                                    .when(glow_visible, |check| {
                                        check.child(egpui::focus::outline(px(0.), 2., 2., indicator))
                                    }),
                            )
                            .child(div().text_size(px(12.)).child("Ambient Glow")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_size(px(12.))
                            .child("Speed:")
                            .child(
                                div()
                                    .id("speed")
                                    .relative()
                                    .w(px(64.))
                                    .h(px(16.))
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                            this.set_speed_at(event.position.x, cx)
                                        }),
                                    )
                                    .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                                        if event.pressed_button == Some(MouseButton::Left) {
                                            this.set_speed_at(event.position.x, cx);
                                        }
                                    }))
                                    .child(
                                        canvas(
                                            move |bounds, _, cx| {
                                                page.update(cx, |page, _| page.track = bounds).ok();
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full(),
                                    )
                                    .child(div().w_full().h(px(4.)).rounded_full().bg(rgb(0x4a4a4a)))
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(fraction * 52.))
                                            .size(px(12.))
                                            .rounded_full()
                                            .bg(rgb(0xffffff)),
                                    ),
                            )
                            .child(
                                div()
                                    .w_4()
                                    .font_family(theme.font_mono.clone())
                                    .text_size(px(11.))
                                    .text_color(theme.text_primary)
                                    .child(format!("{}s", self.speed)),
                            ),
                    ),
            );

        let count = (self.clicks > 0).then(|| {
            let times = if self.clicks == 1 { "time" } else { "times" };
            div()
                .tw_text_xs()
                .font_family(theme.font_mono.clone())
                .text_color(theme.text_primary)
                .bg(rgb(0x242424))
                .border_1()
                .border_color(rgb(0x363636))
                .px_3()
                .py_1()
                .rounded_full()
                .child(format!("Clicked {} {times}", self.clicks))
        });

        let showcase = div()
            .relative()
            .w_full()
            .min_h(px(280.))
            .rounded(px(25.2))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(0x363636))
            .bg(theme.bg)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p_8()
            .gap_6()
            .tw_shadow_2xl()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .child(
                        RainbowButton::new("access")
                            .variant(self.variant)
                            .size(self.size)
                            .speed(self.speed as f32)
                            .glow(self.glow)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clicks += 1;
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::Sparkles).color(rgb(0xffffff)))
                            .child("Get Unlimited Access"),
                    )
                    .child(
                        RainbowButton::new("docs")
                            .variant(RainbowButtonVariant::Outline)
                            .size(self.size)
                            .speed(self.speed as f32)
                            .glow(self.glow)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clicks += 1;
                                cx.notify();
                            }))
                            .child("Explore Documentation")
                            .child(Icon::new(IconName::ArrowRight).color(rgb(egpui::tailwind::SLATE_100))),
                    ),
            )
            .children(count);

        div().w_full().flex().flex_col().gap_4().child(toolbar).child(showcase)
    }
}
