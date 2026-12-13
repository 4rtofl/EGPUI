use std::time::Duration;

use egpui::TailwindText;
use egpui::{ActiveTheme, AnimatedNumber, motion::Easing, tailwind};
use gpui::{
    Animation, AnimationExt, AnyView, App, Context, FontWeight, SharedString, Task, Window, div, prelude::*, px, rems,
    rgb,
};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AnimatedNumberPage {
        revenue: 12450.,
        growth: 24.5,
        ticker: None,
        seed: seed(),
    })
    .into()
}

struct AnimatedNumberPage {
    revenue: f64,
    growth: f64,
    ticker: Option<Task<()>>,
    seed: u64,
}

fn seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |time| time.as_nanos() as u64);
    nanos | 1
}

impl AnimatedNumberPage {
    /// A number in [0, 1), as `Math.random()`.
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    fn tick(&mut self) {
        self.revenue += (self.random() * 350.).floor() + 50.;
        let growth = self.growth + (self.random() * 0.4 - 0.15);
        self.growth = (growth * 10.).round() / 10.;
    }

    fn toggle_ticker(&mut self, cx: &mut Context<Self>) {
        if self.ticker.take().is_some() {
            return;
        }
        self.ticker = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(1800)).await;
                let ticked = this.update(cx, |this, cx| {
                    this.tick();
                    cx.notify();
                });
                if ticked.is_err() {
                    break;
                }
            }
        }));
    }
}

impl Render for AnimatedNumberPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let live = self.ticker.is_some();

        let control = |id: &'static str, label: &'static str, muted: bool| {
            div()
                .id(id)
                .px_3()
                .py_1p5()
                .rounded(theme.rounded_lg())
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
                .tw_text_xs()
                .font_family(theme.font_mono.clone())
                .text_color(if muted { theme.text_subtle } else { theme.text_primary })
                .text_center()
                .cursor_pointer()
                .hover(|style| {
                    let style = style.bg(theme.surface_raised).border_color(theme.border_hover);
                    if muted {
                        style.text_color(rgb(tailwind::WHITE))
                    } else {
                        style
                    }
                })
                .child(label)
        };

        let dot = div().size_1p5().rounded_full().bg(if live {
            rgb(tailwind::EMERALD_400)
        } else {
            rgb(0x6b6b6b)
        });
        let dot = if live {
            // Tailwind's `animate-pulse`: down to half opacity and back, every 2s.
            dot.with_animation(
                "pulse",
                Animation::new(Duration::from_secs(2))
                    .repeat()
                    .with_easing(|t| Easing::CubicBezier(0.4, 0., 0.6, 1.).apply(1. - (2. * t - 1.).abs())),
                |dot, t| dot.opacity(1. - 0.5 * t),
            )
            .into_any_element()
        } else {
            dot.into_any_element()
        };

        div()
            .py_6()
            .px_2()
            .w_full()
            .max_w(px(512.))
            .mx_auto()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .p_8()
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .shadow_xs()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_family(theme.font_mono.clone())
                            .text_color(theme.text_subtle)
                            .child("LIVE PRODUCTION ARR"),
                    )
                    .child(
                        div()
                            .text_size(rems(3.))
                            .line_height(rems(3.))
                            .font_weight(FontWeight::BOLD)
                            .flex()
                            .justify_center()
                            .child(AnimatedNumber::new("revenue", self.revenue).prefix("$")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .tw_text_xs()
                            .font_family(theme.font_mono.clone())
                            .text_color(rgb(tailwind::EMERALD_400))
                            .child("+")
                            .child(AnimatedNumber::new("growth", self.growth).suffix("%").decimals(1))
                            .child(div().text_color(theme.text_subtle).child("annualized expansion")),
                    ),
            )
            .child(
                div()
                    .p(px(14.))
                    .rounded(theme.rounded_xl())
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_family(theme.font_mono.clone())
                                    .text_color(theme.text_subtle)
                                    .child("Live Playground"),
                            )
                            .child(
                                div()
                                    .id("ticker")
                                    .px_2p5()
                                    .py_1()
                                    .rounded(theme.rounded_md())
                                    .text_size(px(10.))
                                    .font_family(theme.font_mono.clone())
                                    .border_1()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .cursor_pointer()
                                    .map(|button| {
                                        if live {
                                            button
                                                .bg(gpui::Hsla::from(rgb(tailwind::EMERALD_500)).alpha(0.1))
                                                .border_color(gpui::Hsla::from(rgb(tailwind::EMERALD_500)).alpha(0.3))
                                                .text_color(rgb(tailwind::EMERALD_400))
                                        } else {
                                            button
                                                .bg(theme.surface)
                                                .border_color(theme.border)
                                                .text_color(theme.text_secondary)
                                                .hover(|style| style.text_color(rgb(tailwind::WHITE)))
                                        }
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_ticker(cx);
                                        cx.notify();
                                    }))
                                    .child(dot)
                                    .child(SharedString::from(if live {
                                        "Ticker Active"
                                    } else {
                                        "Simulate Ticker"
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(control("add", "+$1,000", false).on_click(cx.listener(|this, _, _, cx| {
                                this.revenue += 1000.;
                                cx.notify();
                            })))
                            .child(
                                control("subtract", "-$500", false).on_click(cx.listener(|this, _, _, cx| {
                                    this.revenue = (this.revenue - 500.).max(100.);
                                    cx.notify();
                                })),
                            )
                            .child(
                                control("randomize", "Randomize", false).on_click(cx.listener(|this, _, _, cx| {
                                    this.revenue = (this.random() * 88000.).floor() + 12000.;
                                    cx.notify();
                                })),
                            )
                            .child(control("reset", "Reset", true).on_click(cx.listener(|this, _, _, cx| {
                                this.revenue = 12450.;
                                this.growth = 24.5;
                                cx.notify();
                            }))),
                    ),
            )
    }
}
