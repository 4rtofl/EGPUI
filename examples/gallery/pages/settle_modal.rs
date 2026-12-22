// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::focus::is_focus_visible;
use egpui::{ActiveTheme, SettleModal, SettleModalSize, TrackedText};
use gpui::{AnyView, App, Context, Div, FocusHandle, FontWeight, Pixels, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SettleModalPage {
        open: false,
        trigger: cx.focus_handle().tab_stop(true),
        cancel: cx.focus_handle().tab_stop(true),
        archive: cx.focus_handle().tab_stop(true),
    })
    .into()
}

struct SettleModalPage {
    open: bool,
    trigger: FocusHandle,
    cancel: FocusHandle,
    archive: FocusHandle,
}

/// `index.css`'s `:focus-visible` outline of a `<button>`: 2px of `indicator_active`, 2px out.
fn focus_outline(focus: &FocusHandle, radius: Pixels, window: &Window, cx: &App) -> Option<Div> {
    is_focus_visible(focus, window, cx).then(|| egpui::focus::focus_visible(radius, cx.theme().indicator_active))
}

impl SettleModalPage {
    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        cx.notify();
    }
}

impl Render for SettleModalPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let this = cx.entity();
        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("open-modal")
                    .track_focus(&self.trigger)
                    .children(focus_outline(&self.trigger, theme.rounded_lg(), window, cx))
                    .px_4()
                    .py_2()
                    .rounded(theme.rounded_lg())
                    .bg(theme.text_primary)
                    .text_color(theme.bg)
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.set_open(true, cx)))
                    .child("Open modal"),
            )
            .child(
                SettleModal::new("settle-modal")
                    .open(self.open)
                    .on_close(move |_, cx| this.update(cx, |this, cx| this.set_open(false, cx)))
                    .title(TrackedText::new("Confirm archive", -0.025).wrap())
                    .description("This will archive the project and notify collaborators.")
                    .size(SettleModalSize::Sm)
                    .footer(
                        div()
                            .id("cancel")
                            .track_focus(&self.cancel)
                            .children(focus_outline(&self.cancel, theme.rounded_lg(), window, cx))
                            .px_3()
                            .py_1p5()
                            .rounded(theme.rounded_lg())
                            .tw_text_xs()
                            .text_color(theme.text_secondary)
                            .cursor_pointer()
                            .hover(|style| style.text_color(theme.text_primary).bg(theme.surface_raised))
                            .on_click(cx.listener(|this, _, _, cx| this.set_open(false, cx)))
                            .child("Cancel"),
                    )
                    .footer(
                        div()
                            .id("archive")
                            .track_focus(&self.archive)
                            .children(focus_outline(&self.archive, theme.rounded_lg(), window, cx))
                            .px_3()
                            .py_1p5()
                            .rounded(theme.rounded_lg())
                            .bg(theme.text_primary)
                            .text_color(theme.bg)
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.set_open(false, cx)))
                            .child("Archive"),
                    ),
            )
    }
}
