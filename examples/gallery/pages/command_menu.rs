// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{ActiveTheme, CommandMenu};
use gpui::{AnyView, App, Context, Entity, Subscription, Window, div, prelude::*, px};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| CommandMenuPage {
        menu: cx.new(|cx| CommandMenu::new(window, cx)),
    })
    .into()
}

struct CommandMenuPage {
    menu: Entity<CommandMenu>,
}

/// easyui.site's ⌘K listener, while the page is shown: kept in the page's element state, which GPUI drops when the
/// page is not drawn.
struct Shortcut(#[allow(dead_code)] Subscription);

impl Render for CommandMenuPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let menu = self.menu.clone();
        // ⌘K opens the menu; while it is open, the menu's own listener closes it.
        window.use_keyed_state("command-menu-shortcut", cx, move |_, cx| {
            Shortcut(cx.intercept_keystrokes(move |event, window, cx| {
                let keystroke = &event.keystroke;
                if keystroke.modifiers.secondary(cx) && keystroke.key == "k" {
                    menu.update(cx, |menu, cx| {
                        if !menu.is_open() {
                            menu.set_open(true, window, cx);
                        }
                    });
                }
            }))
        });

        // The page's demo (`command-menu.demo.tsx`).
        div()
            .py_10()
            .flex()
            .justify_center()
            .child(
                div()
                    .mb_3()
                    .flex()
                    .items_center()
                    .gap_1()
                    .tw_text_xs()
                    .text_color(theme.text_secondary)
                    .child("Press")
                    .child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded(theme.rounded())
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .font_family(theme.font_mono.clone())
                            .text_color(gpui::white())
                            .child("⌘K"),
                    )
                    .child("anywhere on the page to open."),
            )
            .child(self.menu.clone())
            .min_h(px(0.))
    }
}
