// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::tailwind::NEUTRAL_900;
use egpui::{ActiveTheme, IconName, Sidebar, SidebarChild, SidebarItem, SidebarSection, SidebarTrigger};
use gpui::{AnyView, App, Context, FontWeight, SharedString, Window, black, div, prelude::*, px, rgb, white};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SidebarPage {
        active: "home".into(),
        mobile_open: false,
    })
    .into()
}

struct SidebarPage {
    active: SharedString,
    mobile_open: bool,
}

// EasyUI's demo uses lucide's House, Inbox, Folder, Users and Settings, which EGPUI's icons do not have yet.
fn sections() -> [SidebarSection; 2] {
    [
        SidebarSection::new([
            SidebarItem::new("home", "Home").icon(IconName::House),
            SidebarItem::new("inbox", "Inbox").icon(IconName::Inbox).badge(4),
        ]),
        SidebarSection::new([
            SidebarItem::new("projects", "Projects")
                .icon(IconName::Folder)
                .children([
                    SidebarChild::new("projects-active", "Active").badge(12),
                    SidebarChild::new("projects-archived", "Archived"),
                ]),
            SidebarItem::new("team", "Team").icon(IconName::Users),
            SidebarItem::new("settings", "Settings").icon(IconName::Settings),
        ])
        .title("Workspace"),
    ]
}

impl Render for SidebarPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let logo_radius = theme.rounded_md();
        let header = move |collapsed: bool| {
            div()
                .flex()
                .items_center()
                .when(!collapsed, |row| row.gap_2p5())
                .child(
                    div()
                        .size_6()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(logo_radius)
                        .bg(if dark { white() } else { rgb(NEUTRAL_900).into() })
                        .tw_text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if dark { rgb(NEUTRAL_900).into() } else { white() })
                        .child("e"),
                )
                .when(!collapsed, |row| {
                    row.child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child("easyui"))
                })
        };
        let kbd = div()
            .rounded(theme.rounded())
            .border_1()
            .border_color(if dark { white().alpha(0.15) } else { black().alpha(0.1) })
            .px_1()
            .font_family(theme.font_mono.clone())
            .text_size(px(10.))
            .line_height(px(40. / 3.))
            .child("⌘B");
        div().w_full().child(
            div()
                .flex()
                .h(px(340.))
                .w_full()
                .max_w(px(576.))
                .mx_auto()
                .overflow_hidden()
                .rounded(theme.rounded_2xl())
                .border_1()
                .border_color(if dark { white().alpha(0.08) } else { black().alpha(0.06) })
                .bg(if dark { rgb(0x0e0e10).into() } else { white() })
                .child(
                    Sidebar::new("sidebar")
                        .sections(sections())
                        .active_id(self.active.clone())
                        .on_active_change(cx.listener(|this, id: &SharedString, _, cx| {
                            this.active = id.clone();
                            cx.notify();
                        }))
                        .header(header)
                        .mobile_open(self.mobile_open)
                        .on_mobile_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.mobile_open = *open;
                            cx.notify();
                        }))
                        // GPUI does not clip to the rounded corners of the frame.
                        .rounded_l(theme.rounded_2xl() - px(1.)),
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .flex_col()
                        .items_start()
                        .gap_3()
                        .p_4()
                        .child(
                            SidebarTrigger::new("sidebar-trigger").on_click(cx.listener(|this, _, _, cx| {
                                this.mobile_open = true;
                                cx.notify();
                            })),
                        )
                        // The `<p>` wraps around the `<kbd>`: GPUI cannot put a box in a run of text, so each word is an
                        // item of a wrapping row, a space (3px of 12px Geist) apart.
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_x(px(3.))
                                .tw_text_xs()
                                .text_color(theme.text_muted)
                                .child("Press")
                                .child(kbd)
                                .children(
                                    "to collapse — or shrink the window for the mobile drawer."
                                        .split(' ')
                                        .map(|word| div().child(word)),
                                ),
                        ),
                ),
        )
    }
}
