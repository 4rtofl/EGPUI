use egpui::sheet::{Sheet, SheetBody, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle};
use egpui::tailwind::{NEUTRAL_200, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800, NEUTRAL_900, WHITE};
use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, Context, FontWeight, Hsla, SharedString, Window, div, prelude::*, rgb};

use super::{page, row, section};
use egpui::TailwindText;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SheetPage {
        open: false,
        side: SheetSide::Right,
    })
    .into()
}

struct SheetPage {
    open: bool,
    side: SheetSide,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// A field of the demo's form: a label over a box with its text (GPUI has no text field to put here yet).
fn field(label: &'static str, value: &'static str, lines: usize, theme: &Theme) -> impl IntoElement {
    let dark = theme.is_dark();
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(
            div()
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(hex(if dark { NEUTRAL_400 } else { NEUTRAL_600 }))
                .child(label),
        )
        .child(
            div()
                .w_full()
                .when(lines == 1, |field| field.h_9().flex().items_center())
                .when(lines > 1, |field| field.py_2().h(gpui::px(20. * lines as f32 + 18.)))
                .rounded(theme.rounded_lg())
                .border_1()
                .border_color(hex(if dark { NEUTRAL_800 } else { NEUTRAL_200 }))
                .px_3()
                .tw_text_sm()
                .child(value),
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let trigger = |id: &'static str, label: &'static str, side: SheetSide, cx: &mut Context<Self>| {
            div()
                .id(id)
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

        let demo = trigger("open-sheet", "Open sheet", SheetSide::Right, cx);
        let others = sides.map(|(id, label, side)| trigger(id, label, side, cx));
        page()
            .child(section("Demo", cx, demo))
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
                    .child(SheetHeader::new().child(SheetTitle::new().child("Edit profile")).child(
                        SheetDescription::new().child(SharedString::from(
                            "Make changes, then save. Drag the sheet right — or swipe on touch — to dismiss.",
                        )),
                    ))
                    .child(
                        SheetBody::new().child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_4()
                                .child(field("Name", "Suraj Maurya", 1, &theme))
                                .child(field("Email", "suraj@easyui.site", 1, &theme))
                                .child(field(
                                    "Bio",
                                    "Building tactile, micro-animated React components.",
                                    3,
                                    &theme,
                                )),
                        ),
                    )
                    .child(
                        SheetFooter::new()
                            .child(
                                div()
                                    .id("cancel")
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
                                div()
                                    .id("save")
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
