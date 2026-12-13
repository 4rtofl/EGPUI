use egpui::TrackedText;
use egpui::{ActiveTheme, ShootingStars};
use gpui::{AnyView, App, Context, FontWeight, Hsla, Window, div, prelude::*, px, rgb};

use super::effect_controls::{
    Slider, checkbox, focusable_with_border, muted, page_ground, round_corners, swatch, toolbar,
};
use egpui::TailwindShadow;
use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ShootingStarsPage {
        star_count: 120.,
        trail_color: 0xe5e5e5,
        parallax: true,
    })
    .into()
}

struct ShootingStarsPage {
    star_count: f32,
    trail_color: u32,
    parallax: bool,
}

const PALETTES: [u32; 4] = [0xe5e5e5, 0x94a3b8, 0x38bdf8, 0xc084fc];

/// `text-[11px] font-mono text-[#A3A3A3] border border-[#363636] px-3 py-1 rounded-md`
fn label_chip(font: gpui::SharedString, text: impl IntoElement) -> gpui::Div {
    div()
        .px_3()
        .py_1()
        .rounded(px(11.2))
        .border_1()
        .border_color(rgb(0x363636))
        .font_family(font)
        .text_size(px(11.))
        .line_height(px(16.5))
        .text_color(rgb(0xa3a3a3))
        .child(text)
}

impl Render for ShootingStarsPage {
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
                            .gap_2()
                            .child(muted("Trail Tint:").font_weight(FontWeight::MEDIUM))
                            .child(div().flex().items_center().gap_1p5().children(PALETTES.map(|color| {
                                let id = ("tint", color as usize);
                                let swatch = swatch(id, color, self.trail_color == color).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.trail_color = color;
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
                            .child(
                                checkbox("parallax", self.parallax, "Mouse Parallax", window, cx).on_click(
                                    cx.listener(|this, event, _, cx| {
                                        if egpui::focus::clicked_by(event, gpui::KeyboardButton::Space) {
                                            this.parallax = !this.parallax;
                                            cx.notify();
                                        }
                                    }),
                                ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child("Stars:")
                                    .child(Slider::new(
                                        "stars",
                                        self.star_count,
                                        (60., 200.),
                                        px(64.),
                                        move |value, _, cx| {
                                            entity.update(cx, |this, cx| {
                                                this.star_count = value;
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
                                            .child(format!("{}", self.star_count)),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(420.))
                    .rounded(theme.rounded_2xl())
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(0x363636))
                    .bg(theme.bg)
                    .tw_shadow_2xl()
                    .child(
                        ShootingStars::new("shooting-stars")
                            .background(rgb(0x151515))
                            .star_count(self.star_count as usize)
                            .interval(1600.)
                            .star_colors([0xffffff, 0xe5e5e5, 0xd4d4d4, 0xa3a3a3].map(rgb))
                            .trail_color(rgb(self.trail_color))
                            .head_color(rgb(0xffffff))
                            .nebula(false)
                            .parallax(self.parallax)
                            .click_to_spawn(true)
                            .child(
                                div()
                                    .relative()
                                    // A width the heading can wrap in: taffy lays out the children of a box whose
                                    // width is not set at the width before `max_w` narrows it.
                                    .w_full()
                                    .max_w(px(512.))
                                    .mx_auto()
                                    .p_6()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .text_center()
                                    .child(
                                        // `uppercase tracking-wider`
                                        label_chip(
                                            theme.font_mono.clone(),
                                            TrackedText::new("CELESTIAL SHOOTING STARS", 0.05),
                                        )
                                        .mb_3()
                                        .bg(Hsla::from(rgb(0x242424)).opacity(0.9))
                                        .tw_shadow_sm(),
                                    )
                                    .child(
                                        div()
                                            .tw_text_5xl()
                                            .font_weight(FontWeight::EXTRA_BOLD)
                                            .text_color(theme.text_primary)
                                            .text_center()
                                            // The box's 464px, where Chrome's h1 wraps. A wrapping `TrackedText` is as
                                            // wide as its unbroken line where the layout asks for its content's width
                                            // (centered, or in a block `div`), so it is stretched in a flex column.
                                            .w_full()
                                            .flex()
                                            .flex_col()
                                            // `tracking-tight`
                                            .child(TrackedText::new("Shooting Stars Canvas", -0.025).wrap()),
                                    )
                                    .child(
                                        div()
                                            .mt_3()
                                            .max_w(px(448.))
                                            .tw_text_sm()
                                            .text_center()
                                            .text_color(rgb(0xa3a3a3))
                                            .child(
                                                "Twinkling celestial starfield, smooth linear gradients, and \
                                                 shooting stars with ember stardust shedding.",
                                            ),
                                    )
                                    .child(
                                        label_chip(theme.font_mono.clone(), "Click or tap anywhere to summon a meteor")
                                            .mt_4()
                                            .bg(rgb(0x202020)),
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
