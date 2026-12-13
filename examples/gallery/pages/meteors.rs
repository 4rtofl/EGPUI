use egpui::TailwindText;
use egpui::{ActiveTheme, Meteors, motion::Easing};
use gpui::{
    Animation, AnimationExt, AnyView, App, Context, FontWeight, Hsla, SharedString, Window, div, prelude::*, px, rgb,
};

struct Preset {
    label: &'static str,
    head: u32,
    trail: u32,
}

const PRESETS: [Preset; 4] = [
    Preset {
        label: "Monochrome Light",
        head: 0xe5e5e5,
        trail: 0x525252,
    },
    Preset {
        label: "Slate Blue",
        head: 0x94a3b8,
        trail: 0x475569,
    },
    Preset {
        label: "Sky Tint",
        head: 0x38bdf8,
        trail: 0x0284c7,
    },
    Preset {
        label: "Amber Tint",
        head: 0xfbbf24,
        trail: 0xd97706,
    },
];

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MeteorsPage { count: 25, preset: 0 }).into()
}

struct MeteorsPage {
    count: usize,
    preset: usize,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for MeteorsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let preset = &PRESETS[self.preset];
        let (head, trail) = (hex(preset.head), hex(preset.trail));

        let palette = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hex(0xa3a3a3))
                    .child("Palette:"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .children(PRESETS.iter().enumerate().map(|(index, item)| {
                        let selected = index == self.preset;
                        div()
                            .id(SharedString::from(item.label))
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .px_2p5()
                            .py_1()
                            .rounded(theme.rounded_md())
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .border_1()
                            .cursor_pointer()
                            .map(|button| {
                                if selected {
                                    button
                                        .border_color(hex(0xffffff))
                                        .bg(hex(0x242424))
                                        .text_color(theme.text_primary)
                                        .shadow_sm()
                                } else {
                                    button
                                        .border_color(hex(0x363636))
                                        .text_color(hex(0xa3a3a3))
                                        .hover(|button| button.text_color(hex(0xffffff)))
                                }
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.preset = index;
                                cx.notify();
                            }))
                            .child(div().size_2p5().rounded_full().bg(hex(item.head)))
                            .child(item.label)
                    })),
            );

        // EasyUI's range input (10 to 40) as two steps of 5.
        let step = |id: &'static str, label: &'static str, delta: isize, cx: &mut Context<Self>| {
            div()
                .id(id)
                .px_1p5()
                .rounded(theme.rounded())
                .border_1()
                .border_color(hex(0x363636))
                .cursor_pointer()
                .hover(|button| button.text_color(hex(0xffffff)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.count = (this.count as isize + delta).clamp(10, 40) as usize;
                    cx.notify();
                }))
                .child(label)
        };
        let count = div()
            .flex()
            .items_center()
            .gap_1p5()
            .tw_text_xs()
            .text_color(hex(0xa3a3a3))
            .child("Count:")
            .child(step("fewer", "−", -5, cx))
            .child(
                div()
                    .w_5()
                    .font_family(theme.font_mono.clone())
                    .text_size(px(11.))
                    .text_color(theme.text_primary)
                    .child(self.count.to_string()),
            )
            .child(step("more", "+", 5, cx));

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .p_3()
            .rounded(theme.rounded_xl())
            .bg(hex(0x202020))
            .border_1()
            .border_color(hex(0x363636))
            .child(palette)
            .child(count);

        let card = |bg: u32| {
            div()
                .relative()
                .flex_1()
                .min_h(px(260.))
                .flex()
                .flex_col()
                .justify_between()
                .p_8()
                .rounded(theme.rounded_2xl())
                .overflow_hidden()
                .bg(hex(bg))
                .border_1()
                .border_color(hex(0x363636))
                .shadow_2xl()
        };

        let ping = div().relative().size_2().child(
            div()
                .absolute()
                .size_2()
                .rounded_full()
                .bg(hex(0xe5e5e5))
                .with_animation(
                    "ping",
                    Animation::new(std::time::Duration::from_secs(1))
                        .repeat()
                        .with_easing(|t| Easing::CubicBezier(0., 0., 0.2, 1.).apply(t)),
                    |dot, delta| {
                        // `animate-ping`: scale 2 and opacity 0 at 75%, held to 100%.
                        let progress = (delta / 0.75).min(1.);
                        let size = 8. * (1. + progress);
                        dot.size(px(size))
                            .left(px(4. - size / 2.))
                            .top(px(4. - size / 2.))
                            .opacity(1. - progress)
                    },
                ),
        );

        let stream = card(0x202020)
            .child(
                Meteors::new("stream")
                    .number(self.count)
                    .color(head)
                    .trail_color(trail)
                    .angle(215.)
                    .tail_length(65.),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .px_2p5()
                            .py_1()
                            .rounded(theme.rounded_md())
                            .border_1()
                            .border_color(hex(0x363636))
                            .bg(hex(0x242424).opacity(0.9))
                            .font_family(theme.font_mono.clone())
                            .tw_text_xs()
                            .text_color(hex(0xa3a3a3))
                            .child("METEORS STREAM"),
                    )
                    .child(ping),
            )
            .child(
                div()
                    .relative()
                    .mt_6()
                    .child(
                        div()
                            .tw_text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Meteor Stream Engine"),
                    )
                    .child(div().mt_2().tw_text_sm().text_color(hex(0xa3a3a3)).child(
                        "Hardware-accelerated CSS keyframe streaks streaming seamlessly across cards and hero containers.",
                    )),
            );

        let micro = card(0x242424)
            .child(
                Meteors::new("micro")
                    .number((self.count as f32 * 0.7).round() as usize)
                    .color(head)
                    .trail_color(trail)
                    .angle(215.)
                    .tail_length(45.),
            )
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .font_family(theme.font_mono.clone())
                            .tw_text_xs()
                            .text_color(hex(0x737373))
                            .child("CARD MICRO-MOTION"),
                    )
                    .child(
                        div()
                            .mt_1()
                            .tw_text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Zero JavaScript Runtime"),
                    )
                    .child(div().mt_2().tw_text_xs().text_color(hex(0xa3a3a3)).child(
                        "Pure CSS keyframe transforms with randomized distribution and automatic prefers-reduced-motion support.",
                    )),
            )
            .child(
                div().relative().flex().items_center().gap_2().pt_4().child(
                    div()
                        .id("explore")
                        .px_4()
                        .py_2()
                        .rounded(theme.rounded_xl())
                        .tw_text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(hex(0xffffff))
                        .text_color(hex(0x000000))
                        .shadow_md()
                        .cursor_pointer()
                        .hover(|button| button.bg(hex(0xe5e5e5)))
                        .child("Explore Component"),
                ),
            );

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(toolbar)
            .child(div().flex().gap_4().child(stream).child(micro))
    }
}
