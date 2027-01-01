// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::focus::is_focus_visible;
use egpui::{ActiveTheme, MorphingDialog};
use gpui::{AnyView, App, Context, Div, ElementId, FontWeight, Pixels, Stateful, Window, div, prelude::*, px};
use std::sync::Arc;

/// A `<button>` of the demo: a tab stop, with `index.css`'s `:focus-visible` outline (2px of `indicator_active`, 2px
/// out). `border` is the button's own border, inside which GPUI places the outline.
fn demo_button(
    id: impl Into<ElementId>,
    radius: Pixels,
    border: f32,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let focus = window
        .use_keyed_state(
            ElementId::NamedChild(Arc::new(id.clone()), "focus".into()),
            cx,
            |_, cx| cx.focus_handle().tab_stop(true),
        )
        .read(cx)
        .clone();
    let visible = is_focus_visible(&focus, window, cx);
    let out = px(4. + border);
    let color = cx.theme().indicator_active;
    div().id(id).track_focus(&focus).children(visible.then(|| {
        div()
            .absolute()
            .top(-out)
            .left(-out)
            .right(-out)
            .bottom(-out)
            .rounded(radius + px(4.))
            .border_2()
            .border_color(color)
    }))
}

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MorphingDialogPage).into()
}

struct MorphingDialogPage;

impl Render for MorphingDialogPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let button = demo_button("open-morphing-dialog", theme.rounded_xl(), 1., window, cx);
        div()
            .py_10()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                MorphingDialog::new("detail-morph", "Authentication Settings")
                    .subtitle("Configure multi-factor tokens and OAuth2 providers.")
                    .trigger({
                        let theme = theme.clone();
                        move |open| {
                            button
                                .px_5()
                                .py_2p5()
                                .rounded(theme.rounded_xl())
                                .bg(theme.surface_raised)
                                .border_1()
                                .border_color(theme.border)
                                .hover(|style| style.border_color(theme.border_hover))
                                .tw_text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_primary)
                                .cursor_pointer()
                                .on_click(move |_, window, cx| open(window, cx))
                                .child("Open Morphing Dialog")
                        }
                    })
                    .child(
                        div()
                            .p_4()
                            .rounded(theme.rounded_xl())
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .tw_text_xs()
                            .text_color(theme.text_secondary)
                            .child("Continuous layoutId expansion without jarring modal popping."),
                    ),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(theme.text_subtle)
                    .child("Click trigger to see smooth shared layout transition"),
            )
    }
}
