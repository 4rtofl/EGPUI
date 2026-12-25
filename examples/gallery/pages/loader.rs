// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::focus::is_focus_visible;
use egpui::{ActiveTheme, Loader, LoaderVariant};
use gpui::{AnyView, App, Context, Div, ElementId, FontWeight, Pixels, Stateful, Window, div, prelude::*, px, rgb};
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
    cx.new(|_| LoaderPage {
        variant: LoaderVariant::Arc,
        size: 36.,
    })
    .into()
}

struct LoaderPage {
    variant: LoaderVariant,
    size: f32,
}

const VARIANTS: [(&str, LoaderVariant); 4] = [
    ("arc", LoaderVariant::Arc),
    ("dots", LoaderVariant::Dots),
    ("line", LoaderVariant::Line),
    ("rings", LoaderVariant::Rings),
];

impl Render for LoaderPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let variants = VARIANTS.map(|(name, variant)| {
            let selected = self.variant == variant;
            demo_button(name, theme.rounded_lg(), 0., window, cx)
                .px_2p5()
                .py_1()
                .rounded(theme.rounded_lg())
                .tw_text_xs()
                .font_family(theme.font_mono.clone())
                .cursor_pointer()
                .when(selected, |button| {
                    button
                        .bg(rgb(0xfafafa))
                        .text_color(rgb(0x050505))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tw_shadow_xs()
                })
                .when(!selected, |button| {
                    button
                        .text_color(rgb(0x8a8a8a))
                        .hover(|style| style.text_color(rgb(0xffffff)))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.variant = variant;
                    cx.notify();
                }))
                .child(name)
        });
        let sizes = [24., 32., 40., 48.].map(|size: f32| {
            let selected = self.size == size;
            demo_button(("size", size as usize), theme.rounded(), 1., window, cx)
                .px_2()
                .py_0p5()
                .rounded(theme.rounded())
                .border_1()
                .cursor_pointer()
                .when(selected, |button| {
                    button
                        .bg(rgb(0xfafafa))
                        .text_color(rgb(0x050505))
                        .border_color(rgb(0xfafafa))
                })
                .when(!selected, |button| {
                    button
                        .border_color(theme.border)
                        .bg(theme.surface_raised)
                        .text_color(rgb(0x8a8a8a))
                        .hover(|style| style.text_color(rgb(0xffffff)))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.size = size;
                    cx.notify();
                }))
                .child(format!("{size}px"))
        });

        div()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .child(
                div()
                    .p_8()
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .tw_shadow_md()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_6()
                    .child(Loader::new("loader").variant(self.variant).size(px(self.size)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .p_1()
                                    .rounded(theme.rounded_xl())
                                    .bg(theme.surface_raised)
                                    .border_1()
                                    .border_color(theme.border)
                                    .children(variants),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .tw_text_xs()
                                    .font_family(theme.font_mono.clone())
                                    .text_color(theme.text_subtle)
                                    .child("Size:")
                                    .children(sizes),
                            ),
                    ),
            )
            .child(
                div()
                    .tw_text_xs()
                    .text_color(theme.text_subtle)
                    .child("Calm, continuous motion indicators with zero visual stress"),
            )
    }
}
