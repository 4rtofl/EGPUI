// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use egpui::tailwind::{AMBER_500, ORANGE_400, TailwindText};
use egpui::{
    ActiveTheme, DynamicIsland, DynamicIslandMetadataItem, DynamicIslandSocialItem, DynamicIslandSocialPlatform,
    DynamicIslandState, Icon, IconName, Theme,
};
use gpui::{AnyView, App, Context, Div, FontWeight, Stateful, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DynamicIslandPage {
        state: DynamicIslandState::Collapsed,
        picked: None,
    })
    .into()
}

struct DynamicIslandPage {
    /// What the island of the added options shows, and the item picked in its list.
    state: DynamicIslandState,
    picked: Option<usize>,
}

const ITEMS: [(&str, IconName); 4] = [
    ("Files", IconName::Folder),
    ("Pull requests", IconName::GitPullRequest),
    ("Inbox", IconName::Inbox),
    ("Terminal", IconName::Terminal),
];

/// A round button of the expanded island, 28px high.
fn round(id: &'static str, theme: &Theme) -> Stateful<Div> {
    let (hover, ground) = (theme.text_primary, theme.text_primary.alpha(0.1));
    div()
        .id(id)
        .h(px(28.))
        .min_w(px(28.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .text_color(theme.text_muted)
        .hover(move |button| button.bg(ground).text_color(hover))
}

/// An expanded island laid over lines of text.
fn over_text(id: &'static str, opaque: bool, theme: &Theme) -> Div {
    div()
        .relative()
        .w(px(360.))
        .p_3()
        .rounded(theme.rounded_lg())
        .bg(theme.bg)
        .tw_text_sm()
        .font_weight(FontWeight::BOLD)
        .text_color(theme.text_primary)
        .children((0..6).map(|_| div().child("The island floats over a conversation. Its words")))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .font_weight(FontWeight::NORMAL)
                .child(
                    DynamicIsland::new(id)
                        .default_state(DynamicIslandState::Expanded)
                        .opaque(opaque),
                ),
        )
}

impl DynamicIslandPage {
    fn show(&mut self, state: DynamicIslandState, cx: &mut Context<Self>) {
        self.state = state;
        cx.notify();
    }

    /// The options EasyUI does not have: content of the page's own in the avatar and beside it, a list the island turns
    /// into, and the pointer that opens it.
    fn with_added_options(&self, cx: &mut Context<Self>) -> DynamicIsland {
        let theme = cx.theme().clone();
        let page = cx.entity();
        let icon = |name, size| Icon::new(name).size(px(size)).color(theme.text_secondary);
        let mark = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(IconName::Sparkles).size(px(14.)).color(rgb(ORANGE_400)))
            .child(
                div()
                    .absolute()
                    .right(px(-1.))
                    .bottom(px(-1.))
                    .size(px(8.))
                    .rounded_full()
                    .bg(rgb(AMBER_500)),
            );
        let row = div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                div()
                    .pr_2()
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child("feat/dynamic-island"),
            )
            .child(
                round("island-list", &theme)
                    .pl(px(7.))
                    .pr(px(5.))
                    .gap_px()
                    .child(icon(IconName::Folder, 15.))
                    .child(icon(IconName::ChevronDown, 11.))
                    .on_click(cx.listener(|page, _, _, cx| page.show(DynamicIslandState::List, cx))),
            )
            .child(round("island-check", &theme).child(icon(IconName::Check, 15.)))
            .child(div().w_px().h(px(14.)).mx_0p5().bg(theme.border))
            .child(
                round("island-close", &theme)
                    .child(icon(IconName::X, 14.))
                    .on_click(cx.listener(|page, _, _, cx| page.show(DynamicIslandState::Collapsed, cx))),
            );
        let ground = theme.text_primary.alpha(0.08);
        let list = div()
            .flex()
            .flex_col()
            .gap_0p5()
            .children(ITEMS.into_iter().enumerate().map(|(n, (label, name))| {
                div()
                    .id(label)
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .h(px(34.))
                    .px_2p5()
                    .rounded(px(12.))
                    .cursor_pointer()
                    .text_size(px(13.))
                    .hover(move |item| item.bg(ground))
                    .child(icon(name, 15.))
                    .child(div().flex_1().child(label))
                    .when(self.picked == Some(n), |item| {
                        item.child(Icon::new(IconName::Check).size(px(14.)).color(theme.text_primary))
                    })
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.picked = Some(n);
                        page.show(DynamicIslandState::Expanded, cx);
                    }))
            }));
        DynamicIsland::new("dynamic-island-added")
            .state(self.state)
            .on_state_change(move |state, _, cx| page.update(cx, |page, cx| page.show(*state, cx)))
            .avatar_content(mark)
            .expanded_content(row)
            .list_title("Project")
            .list_content(px(264.), list)
            .expand_on_hover(Duration::from_millis(250))
    }
}

impl Render for DynamicIslandPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use DynamicIslandSocialPlatform::*;
        let added = self.with_added_options(cx);
        let theme = cx.theme().clone();
        let muted = theme.text_muted;
        let demo = div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .min_h(px(340.))
            .child(
                DynamicIsland::new("dynamic-island")
                    .name("Suraj Maurya")
                    .role("Frontend Developer")
                    .description("Building thoughtful interfaces with React, Next.js, and Framer Motion.")
                    .status_text("Available for hire")
                    .metadata([
                        DynamicIslandMetadataItem::new("Role", "Lead Engineer"),
                        DynamicIslandMetadataItem::new("Location", "Remote / Global"),
                    ])
                    .socials([
                        DynamicIslandSocialItem::new(Github, "https://github.com/Surajmaurya1"),
                        DynamicIslandSocialItem::new(X, "https://x.com"),
                        DynamicIslandSocialItem::new(Linkedin, "https://linkedin.com"),
                        DynamicIslandSocialItem::new(Instagram, "https://instagram.com"),
                        DynamicIslandSocialItem::new(Email, "mailto:suraj@example.com"),
                    ]),
            );
        div().flex().flex_col().child(demo).child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .px_4()
                .child(
                    div()
                        .w_full()
                        .max_w(px(560.))
                        .text_center()
                        .tw_text_xs()
                        .text_color(muted)
                        .child(
                            "Not in EasyUI: content of your own in the avatar and beside it, a list the island turns \
                             into, and the pointer that opens it. It closes 250ms after the pointer leaves, unless its \
                             + was pressed. A press outside closes the list, and does not collapse the expanded \
                             island, as it does above; Esc does.",
                        ),
                )
                // As high as the list, so that the page stays still.
                .child(div().h(px(280.)).child(added))
                .child(
                    div()
                        .w_full()
                        .max_w(px(560.))
                        .text_center()
                        .tw_text_xs()
                        .text_color(muted)
                        .child(
                            "Not in EasyUI: an opaque ground (right). EasyUI blurs what is behind its ground of 95% \
                             (left), which GPUI cannot do, and text behind the island shows through.",
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap_4()
                        .child(over_text("dynamic-island-translucent", false, &theme))
                        .child(over_text("dynamic-island-opaque", true, &theme)),
                ),
        )
    }
}
