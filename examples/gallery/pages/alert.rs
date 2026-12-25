// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, Alert, AlertDescription, AlertTitle, AlertTone, tailwind};
use gpui::{AnyView, App, Context, ElementId, FontWeight, Hsla, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AlertPage {
        shown: [true; 3],
        resets: 0,
    })
    .into()
}

struct AlertPage {
    /// Success, warning and danger.
    shown: [bool; 3],
    /// How many times the alerts came back, so each one starts open again.
    resets: usize,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for AlertPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let key = |name: &str| ElementId::Name(format!("alert-{name}-{}", self.resets).into());
        let page = cx.entity().downgrade();
        let dismiss = |index: usize| {
            let page = page.clone();
            move |_: &mut Window, cx: &mut App| {
                page.update(cx, |page, cx| {
                    page.shown[index] = false;
                    cx.notify();
                })
                .ok();
            }
        };

        let mut alerts = Vec::new();
        if self.shown[0] {
            alerts.push(
                Alert::new(key("success"))
                    .tone(AlertTone::Success)
                    .dismissible(true)
                    .on_dismiss(dismiss(0))
                    .child(AlertTitle::new().child("Operation successful"))
                    .child(AlertDescription::new().child("Your components have been deployed cleanly to production.")),
            );
        }
        if self.shown[1] {
            let review = div()
                .id("review")
                .h_7()
                .flex()
                .items_center()
                .rounded(theme.rounded_md())
                .border_1()
                .border_color(if dark {
                    hsla(tailwind::AMBER_600).opacity(0.4)
                } else {
                    hsla(tailwind::AMBER_300)
                })
                .px_2p5()
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(hsla(if dark { tailwind::AMBER_200 } else { tailwind::AMBER_900 }))
                .cursor_pointer()
                .hover(move |button| {
                    button.bg(if dark {
                        hsla(tailwind::AMBER_500).opacity(0.1)
                    } else {
                        hsla(tailwind::AMBER_100).opacity(0.5)
                    })
                })
                .child("Review");
            alerts.push(
                Alert::new(key("warning"))
                    .tone(AlertTone::Warning)
                    .dismissible(true)
                    .action(review)
                    .on_dismiss(dismiss(1))
                    .child(AlertTitle::new().child("Subscription renewing soon"))
                    .child(AlertDescription::new().child("Your team plan will automatically renew in 3 days.")),
            );
        }
        if self.shown[2] {
            alerts.push(
                Alert::new(key("danger"))
                    .tone(AlertTone::Danger)
                    .dismissible(true)
                    .on_dismiss(dismiss(2))
                    .child(AlertTitle::new().child("Payment failed"))
                    .child(
                        AlertDescription::new()
                            .child("Your card was declined. Content collapses smoothly when dismissed."),
                    ),
            );
        }

        let reset = self.shown.contains(&false).then(|| {
            div()
                .id("reset")
                .h_8()
                .px_4()
                .flex()
                .items_center()
                .rounded(theme.rounded_lg())
                .bg(hsla(if dark { tailwind::WHITE } else { tailwind::NEUTRAL_900 }))
                .text_color(hsla(if dark { tailwind::NEUTRAL_900 } else { tailwind::WHITE }))
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .hover(|button| button.opacity(0.9))
                .on_click(cx.listener(|page, _, _, cx| {
                    page.shown = [true; 3];
                    page.resets += 1;
                    cx.notify();
                }))
                .child("Reset dismissed alerts")
        });

        div().w_full().flex().justify_center().child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_4()
                .p_4()
                .w_full()
                .max_w(px(576.))
                .child(div().w_full().flex().flex_col().gap_3().children(alerts))
                .children(reset),
        )
    }
}
