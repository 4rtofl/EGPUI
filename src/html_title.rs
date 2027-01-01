// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text of an HTML `title`, which a browser shows next to the pointer resting over the element: the effects
//! pass it to [`gpui::StatefulInteractiveElement::tooltip`].

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

struct Title(SharedString);

impl Render for Title {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px_2()
            .py_1()
            .rounded(px(4.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface_raised)
            .tw_text_xs()
            .text_color(theme.text_primary)
            .tw_shadow_md()
            .child(self.0.clone())
    }
}

/// The tooltip of an element whose HTML `title` is `title`.
pub(crate) fn tooltip(title: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| Title(title.clone())).into()
}
