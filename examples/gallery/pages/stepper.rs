// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::tailwind::{EMERALD_400, EMERALD_600, NEUTRAL_50, NEUTRAL_100, NEUTRAL_800, NEUTRAL_900, WHITE};
use egpui::{ActiveTheme, Step, StepPanels, Stepper, StepperOrientation};
use gpui::{AnyView, App, Context, FontWeight, Hsla, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StepperPage {
        step: 0,
        orientation: StepperOrientation::Horizontal,
    })
    .into()
}

struct StepperPage {
    step: usize,
    orientation: StepperOrientation,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

const STEPS: usize = 4;

impl Render for StepperPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let (strong_bg, strong_text) = if dark {
            (hsla(WHITE), hsla(NEUTRAL_900))
        } else {
            (hsla(NEUTRAL_900), hsla(WHITE))
        };
        let choice = |label: &'static str, orientation: StepperOrientation, cx: &mut Context<Self>| {
            let selected = self.orientation == orientation;
            div()
                .id(label)
                .px_2p5()
                .py_1()
                .rounded(theme.rounded_md())
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .map(|button| {
                    if selected {
                        button.bg(strong_bg).text_color(strong_text)
                    } else {
                        button
                            .border_1()
                            .border_color(theme.border)
                            .text_color(theme.text_secondary)
                            .hover(|button| button.text_color(theme.text_primary))
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.orientation = orientation;
                    cx.notify();
                }))
                .child(label)
        };
        let panel = |title: &'static str, text: &'static str, color: Hsla| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .tw_text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color)
                        .child(title),
                )
                .child(div().tw_text_xs().text_color(theme.text_muted).child(text))
        };
        let done = hsla(if dark { EMERALD_400 } else { EMERALD_600 });
        let step = self.step;

        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p_4()
            .w_full()
            .max_w(px(576.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .tw_text_xs()
                    .text_color(theme.text_muted)
                    .child("Orientation:")
                    .child(choice("Horizontal", StepperOrientation::Horizontal, cx))
                    .child(choice("Vertical", StepperOrientation::Vertical, cx)),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .rounded(theme.rounded_2xl())
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.bg)
                    .p_6()
                    .tw_shadow_xs()
                    .child(
                        Stepper::new("stepper")
                            .steps([
                                Step::new("Account").description("Personal info"),
                                Step::new("Workspace").description("Name project"),
                                Step::new("Invite").description("Add team"),
                                Step::new("Launch").description("Done"),
                            ])
                            .current(step)
                            .orientation(self.orientation)
                            .on_step_change(cx.listener(|this, index: &usize, _, cx| {
                                this.step = *index;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .rounded(theme.rounded_xl())
                            .border_1()
                            .border_color(theme.border)
                            .bg(if dark {
                                hsla(NEUTRAL_900).alpha(0.5)
                            } else {
                                hsla(NEUTRAL_50).alpha(0.5)
                            })
                            .p_6()
                            .min_h(px(140.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_center()
                            .child(
                                div().w_full().child(
                                    StepPanels::new("panels", step)
                                        .child(panel(
                                            "Step 1: Your Account",
                                            "Configure your profile details and preferences.",
                                            theme.text_primary,
                                        ))
                                        .child(panel(
                                            "Step 2: Workspace Setup",
                                            "Name your workspace and pick a region.",
                                            theme.text_primary,
                                        ))
                                        .child(panel(
                                            "Step 3: Invite Team Members",
                                            "Send email invitations to colleagues (optional).",
                                            theme.text_primary,
                                        ))
                                        .child(panel("All Done!", "Your workspace is ready to go.", done)),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .id("back")
                                    .h_8()
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .rounded(theme.rounded_lg())
                                    .border_1()
                                    .border_color(theme.border)
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .map(|button| {
                                        if step == 0 {
                                            button.opacity(0.4).cursor_not_allowed()
                                        } else {
                                            button
                                                .cursor_pointer()
                                                .hover(|button| {
                                                    button.bg(hsla(if dark { NEUTRAL_800 } else { NEUTRAL_100 }))
                                                })
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.step -= 1;
                                                    cx.notify();
                                                }))
                                        }
                                    })
                                    .child("Back"),
                            )
                            .child(
                                div()
                                    .id("next")
                                    .h_8()
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .rounded(theme.rounded_lg())
                                    .bg(strong_bg)
                                    .text_color(strong_text)
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .map(|button| {
                                        if step == STEPS - 1 {
                                            button.opacity(0.4).cursor_not_allowed()
                                        } else {
                                            button.cursor_pointer().hover(|button| button.opacity(0.9)).on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.step += 1;
                                                    cx.notify();
                                                }),
                                            )
                                        }
                                    })
                                    .child(if step == STEPS - 2 { "Finish" } else { "Next Step" }),
                            ),
                    ),
            )
    }
}
