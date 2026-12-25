// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, Combobox, ComboboxAlign, ComboboxOption, IconName};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};

use super::{page, row, section};
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| ComboboxPage::new(window, cx)).into()
}

/// easyui.site's `COMBOBOX_DEMO_OPTIONS`.
fn demo_options() -> Vec<ComboboxOption> {
    vec![
        ComboboxOption::new("next", "Next.js").description("React framework"),
        ComboboxOption::new("remix", "Remix").description("Web standards"),
        ComboboxOption::new("astro", "Astro")
            .description("Content sites")
            .keywords(["islands"]),
        ComboboxOption::new("vite", "Vite")
            .description("Dev server")
            .disabled(true),
        ComboboxOption::new("svelte", "SvelteKit").description("Compiler-based"),
    ]
}

struct ComboboxPage {
    demo: Entity<Combobox>,
    icons: Entity<Combobox>,
    disabled: Entity<Combobox>,
    picked: SharedString,
}

impl ComboboxPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let page = cx.entity().downgrade();
        let demo = cx.new(|cx| {
            Combobox::new(window, cx)
                .options(demo_options())
                .default_value("next")
                .placeholder("Framework")
                .on_value_change(move |value, _, cx| {
                    let value = value.clone();
                    page.update(cx, |page, cx| {
                        page.picked = value;
                        cx.notify();
                    })
                    .ok();
                })
        });
        let icons = cx.new(|cx| {
            Combobox::new(window, cx)
                .options([
                    ComboboxOption::new("public", "Public").icon(IconName::Globe),
                    ComboboxOption::new("team", "Team only").icon(IconName::User),
                    ComboboxOption::new("private", "Private").icon(IconName::Lock),
                    ComboboxOption::new("invite", "By invite")
                        .description("Sends an email")
                        .icon(IconName::Mail),
                ])
                .placeholder("Visibility")
                .search_placeholder("Find a setting…")
                .empty_text("Nothing matches.")
                .align(ComboboxAlign::End)
        });
        let disabled = cx.new(|cx| {
            Combobox::new(window, cx)
                .options(demo_options())
                .default_value("astro")
                .disabled(true)
        });
        Self {
            demo,
            icons,
            disabled,
            picked: "next".into(),
        }
    }
}

impl Render for ComboboxPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().text_secondary;
        page()
            // easyui.site's demo (`combobox.demo.tsx`).
            .child(
                div().w_full().flex().justify_center().child(
                    div()
                        .flex()
                        .h(px(380.))
                        .w_full()
                        .max_w(px(384.))
                        .items_start()
                        .justify_center()
                        .pt_2()
                        .child(self.demo.clone()),
                ),
            )
            .child(
                div()
                    .tw_text_sm()
                    .text_color(muted)
                    .child(format!("onValueChange: \"{}\"", self.picked)),
            )
            .child(section(
                "Icons, align end and an empty search",
                cx,
                div().h(px(300.)).child(self.icons.clone()),
            ))
            .child(section("Disabled", cx, row([self.disabled.clone()])))
    }
}
