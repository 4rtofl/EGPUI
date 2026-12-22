// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::ActiveTheme;
use egpui::TextInput;
use egpui::TrackedText;
use egpui::focus::is_focus_visible;
use egpui::sheet::{Sheet, SheetBody, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle};
use egpui::tailwind::{NEUTRAL_200, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800, NEUTRAL_900, WHITE};
use gpui::{
    AnyView, App, BoxShadow, Context, Div, ElementId, Entity, Focusable, FontWeight, Hsla, Pixels, SharedString,
    Stateful, Window, div, point, prelude::*, px, rgb,
};
use std::sync::Arc;

use super::{page, row, section};
use egpui::TailwindText;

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

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        // Tab inside the sheet goes to the sheet, which keeps the focus in it.
        let mut input = |value: &str, multiline: bool| {
            cx.new(|cx| {
                TextInput::new(window, cx)
                    .default_value(value)
                    .multiline(multiline)
                    .tab_navigation(false)
            })
        };
        SheetPage {
            open: false,
            side: SheetSide::Right,
            name: input("Suraj Maurya", false),
            email: input("suraj@easyui.site", false),
            bio: input("Building tactile, micro-animated React components.", true),
        }
    })
    .into()
}

struct SheetPage {
    open: bool,
    side: SheetSide,
    name: Entity<TextInput>,
    email: Entity<TextInput>,
    bio: Entity<TextInput>,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// A field of the demo's form: a label over an `<input>` (or a `<textarea>` of `lines` rows). While it has the focus
/// it shows `focus-visible:ring-2` (`ring-neutral-400/40`, `dark:ring-neutral-600/50`) and `index.css`'s outline.
fn field(label: &'static str, input: &Entity<TextInput>, lines: usize, window: &Window, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let dark = theme.is_dark();
    let focus = input.read(cx).focus_handle(cx);
    let focused = focus.is_focused(window);
    let ring = if dark {
        hex(NEUTRAL_600).opacity(0.5)
    } else {
        hex(NEUTRAL_400).opacity(0.4)
    };
    // The `<label>` is inline, so `space-y-1.5` puts no margin under it: it sits on the block's 24px line, its baseline
    // on the 16px text's.
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .h_6()
                .pt(px(5.25))
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(hex(if dark { NEUTRAL_400 } else { NEUTRAL_600 }))
                .child(label),
        )
        .child(
            div()
                .relative()
                .w_full()
                .when(lines == 1, |field| field.h_9().flex().items_center())
                .when(lines > 1, |field| field.py_2().h(px(20. * lines as f32 + 18.)))
                .rounded(theme.rounded_lg())
                .border_1()
                .border_color(hex(if dark { NEUTRAL_800 } else { NEUTRAL_200 }))
                .px_3()
                .tw_text_sm()
                .cursor_text()
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| window.focus(&focus, cx))
                .when(focused, |field| {
                    field.shadow(vec![BoxShadow {
                        inset: false,
                        color: ring,
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(2.),
                    }])
                })
                .children(focused.then(|| {
                    div()
                        .absolute()
                        .top(px(-5.))
                        .left(px(-5.))
                        .right(px(-5.))
                        .bottom(px(-5.))
                        .rounded(theme.rounded_lg() + px(4.))
                        .border_2()
                        .border_color(theme.indicator_active)
                }))
                .child(input.clone()),
        )
}

impl SheetPage {
    fn open(&mut self, side: SheetSide, cx: &mut Context<Self>) {
        self.side = side;
        self.open = true;
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }
}

impl Render for SheetPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let trigger =
            |id: &'static str, label: &'static str, side: SheetSide, window: &mut Window, cx: &mut Context<Self>| {
                demo_button(id, theme.rounded_lg(), 0., window, cx)
                    .h_9()
                    .flex()
                    .items_center()
                    .rounded(theme.rounded_lg())
                    .bg(theme.text_primary)
                    .px_4()
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.bg)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open(side, cx)))
                    .child(label)
            };
        let sides = [
            ("side-left", "Left", SheetSide::Left),
            ("side-top", "Top", SheetSide::Top),
            ("side-bottom", "Bottom", SheetSide::Bottom),
        ];

        let demo = trigger("open-sheet", "Open sheet", SheetSide::Right, window, cx);
        let others = sides.map(|(id, label, side)| trigger(id, label, side, window, cx));
        page()
            // The demo on easyui.site: the button alone, without a heading.
            .child(demo)
            .child(section(
                "Other sides (drag a top or bottom sheet by its handle)",
                cx,
                row(others),
            ))
            .child(
                Sheet::new("sheet")
                    .open(self.open)
                    .side(self.side)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        if !*open {
                            this.close(cx);
                        }
                    }))
                    .child(
                        SheetHeader::new()
                            .child(SheetTitle::new().child(TrackedText::new("Edit profile", -0.025)))
                            .child(SheetDescription::new().child(SharedString::from(
                                "Make changes, then save. Drag the sheet right — or swipe on touch — to dismiss.",
                            ))),
                    )
                    .child(
                        SheetBody::new().child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_4()
                                .child(field("Name", &self.name, 1, window, cx))
                                .child(field("Email", &self.email, 1, window, cx))
                                .child(field("Bio", &self.bio, 3, window, cx)),
                        ),
                    )
                    .child(
                        SheetFooter::new()
                            .child(
                                demo_button("cancel", theme.rounded_lg(), 0., window, cx)
                                    .h_9()
                                    .flex()
                                    .items_center()
                                    .rounded(theme.rounded_lg())
                                    .px_3()
                                    .tw_text_sm()
                                    .text_color(hex(NEUTRAL_500))
                                    .cursor_pointer()
                                    .hover(|style| style.text_color(hex(if dark { WHITE } else { NEUTRAL_900 })))
                                    .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
                                    .child("Cancel"),
                            )
                            .child(
                                demo_button("save", theme.rounded_lg(), 0., window, cx)
                                    .h_9()
                                    .flex()
                                    .items_center()
                                    .rounded(theme.rounded_lg())
                                    .bg(hex(if dark { WHITE } else { NEUTRAL_900 }))
                                    .px_4()
                                    .tw_text_sm()
                                    .text_color(hex(if dark { NEUTRAL_900 } else { WHITE }))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
                                    .child("Save"),
                            ),
                    ),
            )
    }
}
