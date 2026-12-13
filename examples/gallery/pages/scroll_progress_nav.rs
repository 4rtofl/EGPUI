use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, NavSectionItem, ScrollProgressNav, ScrollProgressNavMode};
use gpui::{AnyView, App, Context, FontWeight, ScrollHandle, Window, div, prelude::*, px, relative};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ScrollProgressNavPage {
        scroll: ScrollHandle::new(),
    })
    .into()
}

struct ScrollProgressNavPage {
    scroll: ScrollHandle,
}

const SECTIONS: [(&str, &str, &str, &str, &str); 5] = [
    (
        "sec-overview",
        "01",
        "Overview",
        "Edge First Motion Architecture",
        "EasyUI is engineered from the ground up for minimal latency, zero-jank spring physics, and Apple-grade micro interactions.",
    ),
    (
        "sec-architecture",
        "02",
        "Architecture",
        "Neutral Dark Design Tokens",
        "Strict grayscale elevation hierarchy using #050505 canvas, #0E0E0E surface, and calibrated 1px #1F1F1F borders.",
    ),
    (
        "sec-components",
        "03",
        "Components",
        "44 Production UI Elements",
        "Every component supports keyboard shortcuts, touch gestures, screen-reader semantics, and prefers-reduced-motion.",
    ),
    (
        "sec-telemetry",
        "04",
        "Telemetry",
        "Real-Time Event Streams",
        "Sub-millisecond latency tracking and automated canary deployments across 32 regional edge nodes worldwide.",
    ),
    (
        "sec-pricing",
        "05",
        "Pricing",
        "Open Source & Free Forever",
        "Install any component with the CLI. No subscriptions, no lock-in, 100% copy-pasteable TypeScript code.",
    ),
];

impl Render for ScrollProgressNavPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .w_full()
            .max_w(px(576.))
            .mx_auto()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_1()
                    .tw_text_xs()
                    .text_color(theme.text_subtle)
                    .font_family(theme.font_mono.clone())
                    .child("Simulated Scroll Viewport")
                    .child("Scroll or click pills to test navigation"),
            )
            .child(
                div()
                    .relative()
                    .rounded(theme.rounded_2xl())
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.surface)
                    .overflow_hidden()
                    .tw_shadow_md()
                    .child(
                        div()
                            .p_3()
                            .bg(theme.surface.alpha(0.9))
                            .border_b_1()
                            .border_color(theme.border)
                            .flex()
                            .justify_center()
                            .child(
                                ScrollProgressNav::new("scroll-progress-nav", self.scroll.clone())
                                    .mode(ScrollProgressNavMode::Inline)
                                    .sections(
                                        SECTIONS.map(|(id, index, label, _, _)| {
                                            NavSectionItem::new(id, label).index(index)
                                        }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("scroll-body")
                            .h(px(300.))
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .p_5()
                            .flex()
                            .flex_col()
                            .gap_6()
                            .children(SECTIONS.map(|(_, index, label, title, text)| {
                                div()
                                    .flex_none()
                                    .p_5()
                                    .rounded(theme.rounded_xl())
                                    .bg(theme.surface_raised)
                                    .border_1()
                                    .border_color(theme.border)
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .font_family(theme.font_mono.clone())
                                            .text_color(gpui::white().alpha(0.5))
                                            .child(format!("{index} {}", label.to_uppercase())),
                                    )
                                    .child(
                                        div()
                                            .tw_text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary)
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .tw_text_xs()
                                            .line_height(relative(1.625))
                                            .text_color(theme.text_secondary)
                                            .child(text),
                                    )
                            })),
                    ),
            )
    }
}
