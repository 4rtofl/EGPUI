// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::tailwind::EMERALD_500;
use egpui::{ActiveTheme, Icon, IconName, ProductTour, TourPlacement, TourStep, TourTarget};
use gpui::{AnyView, App, Context, FontWeight, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ProductTourPage { open: false }).into()
}

struct ProductTourPage {
    open: bool,
}

fn steps() -> [TourStep; 5] {
    [
        TourStep::new(
            "Welcome aboard",
            "A quick tour of the essentials. Tap Next to move around (← → and Esc work too).",
        ),
        TourStep::new(
            "Search anything",
            "Jump to any project, person or setting from one place.",
        )
        .target("stage-search")
        .placement(TourPlacement::Bottom),
        TourStep::new(
            "Start something new",
            "Projects live here. Create your first one in a click.",
        )
        .target("stage-new")
        .placement(TourPlacement::Left),
        TourStep::new(
            "Numbers at a glance",
            "Revenue, active users and churn update in real time.",
        )
        .target("stage-stats")
        .placement(TourPlacement::Bottom),
        TourStep::new("Stay in the loop", "Everything your team does lands in this live feed.")
            .target("stage-activity")
            .placement(TourPlacement::Top),
    ]
}

impl Render for ProductTourPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let sm = window.viewport_size().width >= px(640.);
        let shadow_2xs = vec![egpui::theme::shadow(0., 1., 0., 0., gpui::black().alpha(0.05))];
        let card = || {
            div()
                .relative()
                .rounded(theme.rounded_2xl())
                .border_1()
                .border_color(theme.border)
                .bg(theme.surface)
                .p(px(if sm { 16. } else { 12. }))
        };
        let stat = |label: &'static str, value: &'static str| {
            card()
                .child(div().text_size(px(11.)).text_color(theme.text_muted).child(label))
                .child(
                    div()
                        .mt_0p5()
                        .map(|text| if sm { text.tw_text_lg() } else { text.tw_text_base() })
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(value),
                )
        };
        div()
            .w_full()
            .max_w(px(672.))
            .flex()
            .flex_col()
            .gap_4()
            .p(px(if sm { 16. } else { 8. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .relative()
                            .flex()
                            .h_9()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .rounded(theme.rounded_xl())
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.surface)
                            .px_3()
                            .tw_text_xs()
                            .text_color(theme.text_muted)
                            .child(TourTarget::new("stage-search").radius(theme.rounded_xl()))
                            .child(Icon::new(IconName::Search).size(px(14.)).color(theme.text_muted))
                            .when(sm, |search| search.child(div().truncate().child("Search projects…"))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("start-tour")
                                    .h_9()
                                    .flex()
                                    .items_center()
                                    .rounded(theme.rounded_xl())
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.surface)
                                    .hover(|button| button.bg(theme.surface_hover))
                                    .px(px(if sm { 14. } else { 12. }))
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_primary)
                                    .shadow(shadow_2xs.clone())
                                    .cursor_pointer()
                                    .whitespace_nowrap()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open = true;
                                        cx.notify();
                                    }))
                                    .child("Start tour"),
                            )
                            .child(
                                div()
                                    .relative()
                                    .h_9()
                                    .flex()
                                    .items_center()
                                    .rounded(theme.rounded_xl())
                                    .bg(theme.text_primary)
                                    .px(px(if sm { 14. } else { 12. }))
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.bg)
                                    .shadow(shadow_2xs)
                                    .whitespace_nowrap()
                                    .child(TourTarget::new("stage-new").radius(theme.rounded_xl()))
                                    .child("+ New project"),
                            ),
                    ),
            )
            .child(
                div()
                    .relative()
                    .grid()
                    .grid_cols(3)
                    .gap(px(if sm { 12. } else { 8. }))
                    .child(TourTarget::new("stage-stats"))
                    .child(stat("Revenue", "$48.2k"))
                    .child(stat("Active users", "2,841"))
                    .child(stat("Growth", "+24.8%")),
            )
            .child(
                card()
                    .min_h_24()
                    .child(TourTarget::new("stage-activity").radius(theme.rounded_2xl()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pb_2()
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_primary)
                                    .child("Recent Activity"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(EMERALD_500))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("● Live"),
                            ),
                    )
                    .child(
                        div()
                            .mt_2()
                            .tw_text_xs()
                            .text_color(theme.text_muted)
                            .child("Deployed release v2.4.0 to production · 2 minutes ago"),
                    ),
            )
            .child(
                div()
                    .px_2()
                    .tw_text_xs()
                    .text_color(theme.text_muted)
                    .text_center()
                    .child(
                        "Click \"Start tour\" to launch the spotlight walkthrough with spring physics and responsive \
                         card docking.",
                    ),
            )
            // Out of the flow, so that the tour adds no gap under the page.
            .child(
                div().absolute().child(
                    ProductTour::new("product-tour")
                        .open(self.open)
                        .steps(steps())
                        .on_close(cx.listener(|this, _, _, cx| {
                            this.open = false;
                            cx.notify();
                        })),
                ),
            )
    }
}
