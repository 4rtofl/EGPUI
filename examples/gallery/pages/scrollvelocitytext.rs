use std::time::Instant;

use egpui::TailwindText;
use egpui::{ActiveTheme, Icon, IconName, ScrollVelocityText, motion::Easing};
use gpui::{
    AnyView, App, Context, FontWeight, Hsla, ScrollHandle, SharedString, Window, div, point, prelude::*, px, rgb,
};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ScrollVelocityTextPage {
        scroll: ScrollHandle::new(),
        glide: None,
        intensity: 1.2,
    })
    .into()
}

/// A smooth scroll (`behavior: "smooth"`) under way: from, to, and when it began.
struct Glide {
    from: f32,
    to: f32,
    started: Instant,
}

struct ScrollVelocityTextPage {
    scroll: ScrollHandle,
    glide: Option<Glide>,
    intensity: f32,
}

const GLIDE_SECONDS: f32 = 0.4;

impl ScrollVelocityTextPage {
    /// Scrolls smoothly to `to` pixels down (`None` for `by` pixels from where it is).
    fn glide(&mut self, to: Option<f32>, by: f32, cx: &mut Context<Self>) {
        let now = -f32::from(self.scroll.offset().y);
        let max = f32::from(self.scroll.max_offset().height);
        let to = to.unwrap_or(now + by).clamp(0., max);
        self.glide = Some(Glide {
            from: now,
            to,
            started: Instant::now(),
        });
        cx.notify();
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for ScrollVelocityTextPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        if let Some(glide) = &self.glide {
            let t = (glide.started.elapsed().as_secs_f32() / GLIDE_SECONDS).min(1.);
            let y = glide.from + (glide.to - glide.from) * Easing::EASE_IN_OUT.apply(t);
            self.scroll.set_offset(point(px(0.), px(-y)));
            if t >= 1. {
                self.glide = None;
            } else {
                window.request_animation_frame();
            }
        }

        let button = |id: &'static str, icon: IconName, label: &'static str, primary: bool| {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap_1()
                .when(primary, |button| {
                    button.gap_1p5().px_3().font_weight(FontWeight::MEDIUM)
                })
                .when(!primary, |button| button.px_2p5())
                .py_1p5()
                .rounded(theme.rounded_lg())
                .bg(hex(0x242424))
                .border_1()
                .border_color(hex(0x363636))
                .tw_text_xs()
                .text_color(if primary { theme.text_primary } else { hex(0xa3a3a3) })
                .cursor_pointer()
                .hover(move |button| {
                    if primary {
                        button.bg(hex(0x2c2c2c))
                    } else {
                        button.text_color(hex(0xffffff))
                    }
                })
                .child(
                    Icon::new(icon)
                        .size(px(if primary { 14. } else { 12. }))
                        .color(if primary { hex(0xffffff) } else { hex(0xa3a3a3) }),
                )
                .child(label)
        };
        // EasyUI's range input (0.5 to 2.5, by 0.1) as two steps.
        let step = |id: &'static str, label: &'static str, delta: f32, cx: &mut Context<Self>| {
            div()
                .id(id)
                .px_1p5()
                .rounded(theme.rounded())
                .border_1()
                .border_color(hex(0x363636))
                .cursor_pointer()
                .hover(|button| button.text_color(hex(0xffffff)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.intensity = ((this.intensity + delta) * 10.).round().clamp(5., 25.) / 10.;
                    cx.notify();
                }))
                .child(label)
        };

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
            .tw_text_xs()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        button("down", IconName::MoveDown, "Scroll Down", true)
                            .on_click(cx.listener(|this, _, _, cx| this.glide(None, 120., cx))),
                    )
                    .child(
                        button("up", IconName::MoveUp, "Scroll Up", true)
                            .on_click(cx.listener(|this, _, _, cx| this.glide(None, -120., cx))),
                    )
                    .child(
                        button("reset", IconName::RotateCw, "Reset", false)
                            .on_click(cx.listener(|this, _, _, cx| this.glide(Some(0.), 0., cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_color(hex(0xa3a3a3))
                    .child("Intensity:")
                    .child(step("weaker", "−", -0.1, cx))
                    .child(
                        div()
                            .w_6()
                            .font_family(theme.font_mono.clone())
                            .text_size(px(11.))
                            .text_color(theme.text_primary)
                            .child(SharedString::from(format!("{}x", self.intensity))),
                    )
                    .child(step("stronger", "+", 0.1, cx)),
            );

        let track = div()
            .min_h(px(900.))
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .py_12()
            .child(
                div()
                    .px_3()
                    .py_1()
                    .rounded(theme.rounded_md())
                    .bg(hex(0x202020))
                    .border_1()
                    .border_color(hex(0x363636))
                    .text_size(px(11.))
                    .font_family(theme.font_mono.clone())
                    .text_color(hex(0xa3a3a3))
                    .child("Scroll the container down and up to observe kinetic velocity physics"),
            )
            .child(
                div()
                    .py_16()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .w_full()
                    .child(
                        ScrollVelocityText::new("velocity", "BUILD THE FUTURE")
                            .scroll_handle(&self.scroll)
                            .expand_distance(300.)
                            .intensity(self.intensity)
                            .min_letter_spacing(0.02)
                            .max_letter_spacing(0.6)
                            .max_scale(1.4)
                            .fade_start(0.6)
                            .text_size(gpui::rems(3.75))
                            .line_height(gpui::relative(1.))
                            .font_weight(FontWeight::BLACK)
                            .text_color(theme.text_primary)
                            .font_family(theme.font_mono.clone()),
                    )
                    .child(
                        div()
                            .max_w(gpui::rems(24.))
                            .px_2()
                            .tw_text_sm()
                            .text_center()
                            .text_color(hex(0xa3a3a3))
                            .child(
                                "Direction-aware letter-spacing expanding on downward momentum with zero per-frame \
                                 React re-renders.",
                            ),
                    ),
            )
            .child(
                div()
                    .tw_text_xs()
                    .font_family(theme.font_mono.clone())
                    .text_color(hex(0x737373))
                    .child("End of velocity track · Scroll back up to restore rest state"),
            );

        let area = div()
            .id("track")
            .relative()
            .w_full()
            .h(px(380.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(hex(0x363636))
            .bg(theme.bg)
            .p_6()
            .shadow_2xl()
            .child(track);

        div().w_full().flex().flex_col().gap_4().child(toolbar).child(area)
    }
}
