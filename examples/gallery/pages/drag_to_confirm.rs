// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::{ActiveTheme, DragConfirmActionType, DragConfirmSize, DragToConfirm, tailwind};
use gpui::{AnyView, App, Context, Entity, FontWeight, SharedString, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let mut page = DragToConfirmPage {
            action_type: DragConfirmActionType::Delete,
            size: DragConfirmSize::Md,
            status: None,
            slider: None,
        };
        page.remake(cx);
        page
    })
    .into()
}

struct Preset {
    title: &'static str,
    label: &'static str,
    confirmed_label: &'static str,
    desc: &'static str,
}

fn preset(action_type: DragConfirmActionType) -> Preset {
    match action_type {
        DragConfirmActionType::Confirm => Preset {
            title: "Deployment Release",
            label: "Slide to confirm release →",
            confirmed_label: "Production Deployed ✓",
            desc: "High-stakes multi-region deployments with spring tactile slider",
        },
        DragConfirmActionType::Unlock => Preset {
            title: "Access Security",
            label: "Slide to unlock vault →",
            confirmed_label: "Vault Unlocked ✓",
            desc: "Safeguards privileged API credentials and hardware tokens",
        },
        DragConfirmActionType::Archive => Preset {
            title: "Archive Project",
            label: "Slide to archive project →",
            confirmed_label: "Project Archived ✓",
            desc: "Bulk state transitions with elastic snapback resistance",
        },
        DragConfirmActionType::Submit => Preset {
            title: "Transfer Funds",
            label: "Slide to transfer funds →",
            confirmed_label: "Transfer Completed ✓",
            desc: "Financial payments and irrevocable wire settlements",
        },
        DragConfirmActionType::Continue => Preset {
            title: "Proceed Step",
            label: "Slide to continue →",
            confirmed_label: "Step Completed ✓",
            desc: "Multi-step provisioning wizards and deployment checks",
        },
        _ => Preset {
            title: "Destructive Action",
            label: "Slide to delete database →",
            confirmed_label: "Database Deleted ✓",
            desc: "Protects critical databases with explicit drag confirmation",
        },
    }
}

const ACTIONS: [(DragConfirmActionType, &str); 5] = [
    (DragConfirmActionType::Delete, "Delete"),
    (DragConfirmActionType::Confirm, "Confirm"),
    (DragConfirmActionType::Unlock, "Unlock"),
    (DragConfirmActionType::Archive, "Archive"),
    (DragConfirmActionType::Submit, "Submit"),
];

const SIZES: [(DragConfirmSize, &str); 3] = [
    (DragConfirmSize::Sm, "SM"),
    (DragConfirmSize::Md, "MD"),
    (DragConfirmSize::Lg, "LG"),
];

struct DragToConfirmPage {
    action_type: DragConfirmActionType,
    size: DragConfirmSize,
    status: Option<SharedString>,
    slider: Option<Entity<DragToConfirm>>,
}

impl DragToConfirmPage {
    /// EasyUI remounts the slider (a new `key`) whenever the action, the size or Reset changes.
    fn remake(&mut self, cx: &mut Context<Self>) {
        let preset = preset(self.action_type);
        let (confirmed, reset) = (cx.entity().downgrade(), cx.entity().downgrade());
        let (action_type, size) = (self.action_type, self.size);
        self.slider = Some(cx.new(|cx| {
            DragToConfirm::new(cx)
                .action_type(action_type)
                .size(size)
                .label(preset.label)
                .confirmed_label(preset.confirmed_label)
                .on_confirm(move |_, cx| {
                    confirmed
                        .update(cx, |page, cx| {
                            page.status = Some(format!("Confirmed: {}", preset.title).into());
                            cx.notify();
                        })
                        .ok();
                })
                .on_reset(move |_, cx| {
                    reset
                        .update(cx, |page, cx| {
                            page.status = None;
                            cx.notify();
                        })
                        .ok();
                })
        }));
    }
}

impl Render for DragToConfirmPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let preset = preset(self.action_type);

        let actions = ACTIONS.iter().map(|&(action_type, name)| {
            let active = self.action_type == action_type;
            div()
                .id(name)
                .px_2p5()
                .py_1()
                .rounded(theme.rounded_lg())
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(11.))
                .cursor_pointer()
                .border_1()
                .map(|button| {
                    if active {
                        button
                            .bg(if dark {
                                theme.surface_raised
                            } else {
                                rgb(tailwind::WHITE).into()
                            })
                            .text_color(theme.text_primary)
                            .border_color(theme.border)
                            .tw_shadow_xs()
                    } else {
                        button
                            .border_color(gpui::transparent_black())
                            .text_color(theme.text_muted)
                            .hover(|button| button.text_color(theme.text_primary))
                    }
                })
                .on_click(cx.listener(move |page, _, _, cx| {
                    page.action_type = action_type;
                    page.status = None;
                    page.remake(cx);
                    cx.notify();
                }))
                .child(name)
        });
        let sizes = SIZES.iter().map(|&(size, name)| {
            let active = self.size == size;
            div()
                .id(name)
                .px_2()
                .py_0p5()
                .rounded(theme.rounded_md())
                .font_family(theme.font_mono.clone())
                .text_size(px(10.))
                .cursor_pointer()
                .map(|button| {
                    if active {
                        button
                            .bg(theme.text_primary)
                            .text_color(theme.bg)
                            .font_weight(FontWeight::SEMIBOLD)
                            .tw_shadow_xs()
                    } else {
                        button
                            .text_color(theme.text_muted)
                            .hover(|button| button.text_color(theme.text_primary))
                    }
                })
                .on_click(cx.listener(move |page, _, _, cx| {
                    page.size = size;
                    page.remake(cx);
                    cx.notify();
                }))
                .child(name)
        });

        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2p5()
            .p_2()
            .rounded(theme.rounded_2xl())
            .bg(if dark {
                theme.surface
            } else {
                rgb(tailwind::NEUTRAL_100).into()
            })
            .border_1()
            .border_color(theme.border)
            .tw_text_xs()
            .child(div().flex().items_center().gap_1().p_0p5().children(actions))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .border_l_1()
                    .border_color(theme.border)
                    .pl_2()
                    .children(sizes),
            );

        let status = match &self.status {
            Some(status) => div()
                .text_color(rgb(if dark {
                    tailwind::EMERALD_400
                } else {
                    tailwind::EMERALD_600
                }))
                .font_weight(FontWeight::MEDIUM)
                .child(status.clone()),
            None => div().child("Drag slider or press Enter / Space to trigger"),
        };
        let card = div()
            .p_8()
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border)
            .bg(rgb(if dark { 0x121214 } else { tailwind::WHITE }))
            .tw_shadow_xs()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .min_h(px(160.))
            .child(
                div()
                    .w_full()
                    .max_w(px(384.))
                    .flex()
                    .justify_center()
                    .children(self.slider.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pt_1()
                    .tw_text_xs()
                    .font_family(theme.font_mono.clone())
                    .text_color(theme.text_muted)
                    .child(status),
            );

        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .px_1()
            .tw_text_xs()
            .font_family(theme.font_mono.clone())
            .text_color(theme.text_muted)
            .child(div().min_w_0().truncate().pr_2().child(preset.desc))
            .child(
                div()
                    .id("reset")
                    .flex_none()
                    .underline()
                    .cursor_pointer()
                    .hover(|button| button.text_color(theme.text_primary))
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.status = None;
                        page.remake(cx);
                        cx.notify();
                    }))
                    .child("Reset"),
            );

        div().w_full().flex().justify_center().child(
            div()
                .w_full()
                .max_w(px(512.))
                .py_8()
                .flex()
                .flex_col()
                .gap_5()
                .child(toolbar)
                .child(card)
                .child(footer),
        )
    }
}
