use egpui::TailwindText;
use egpui::{ActiveTheme, WavePalette, WaveSource, WaveTransition, WaveType, theme};
use gpui::{
    AnyView, App, Context, Div, FontWeight, Hsla, SharedString, TextRun, Window, canvas, div, hsla, point, prelude::*,
    px, rgb,
};

use super::meteors::demo_button;

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| WaveTransitionPage {
        paid: false,
        confirm: WaveSource::new(),
    })
    .into()
}

struct WaveTransitionPage {
    paid: bool,
    confirm: WaveSource,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// White or black at `alpha`: the demo's `black/[…]` in light and `white/[…]` in dark.
fn ink(dark: bool, alpha: f32) -> Hsla {
    hsla(0., 0., if dark { 1. } else { 0. }, alpha)
}

fn recipient(dark: bool) -> Div {
    div()
        .flex()
        .size_10()
        .items_center()
        .justify_center()
        .rounded_full()
        .tw_text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .map(|badge| {
            if dark {
                badge.bg(hex(0xffffff)).text_color(hex(0x202024))
            } else {
                badge.bg(hex(0x202024)).text_color(hex(0xffffff))
            }
        })
        .child("E")
}

fn rows(dark: bool, padding: f32, rows: &[(&'static str, &'static str)]) -> Div {
    div()
        .flex()
        .w_full()
        .flex_1()
        .flex_col()
        .justify_center()
        .rounded(px(22.))
        .border_1()
        .border_color(ink(dark, if dark { 0.09 } else { 0.08 }))
        .bg(ink(dark, 0.025))
        .px(px(14.))
        .children(rows.iter().enumerate().map(|(index, &(label, value))| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .py(px(padding))
                .tw_text_xs()
                .when(index + 1 < rows.len(), |row| {
                    row.border_b_1().border_color(ink(dark, if dark { 0.08 } else { 0.07 }))
                })
                .child(div().text_color(ink(dark, 0.5)).child(label))
                .child(div().font_weight(FontWeight::MEDIUM).child(value))
        }))
}

fn card(dark: bool) -> Div {
    div()
        .flex()
        .min_h(px(402.))
        .flex_col()
        .items_center()
        .rounded(px(32.))
        .p(px(18.))
        .map(|card| {
            if dark {
                card.bg(hex(0x202020)).text_color(hex(0xffffff))
            } else {
                card.bg(hex(0xffffff)).text_color(hex(0x171719))
            }
        })
        .child(div().mt_1().child(recipient(dark)))
}

/// `text-[31px] leading-tight tracking-[-0.045em]`. GPUI's text has no letter spacing, so the line is shaped whole and
/// its glyphs are painted 0.045em closer each, in the color the text would take.
fn amount(window: &mut Window, font_family: SharedString) -> Div {
    let (text, size) = ("$49.00", px(31.));
    let spacing = f32::from(size) * -0.045;
    let run = TextRun {
        len: text.len(),
        font: gpui::font(font_family),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(text.into(), size, &[run], None);
    let glyphs: Vec<_> = line
        .runs
        .iter()
        .flat_map(|run| {
            run.glyphs
                .iter()
                .map(move |glyph| (run.font_id, glyph.id, glyph.position.x))
        })
        .collect();
    let width = f32::from(line.width) + spacing * glyphs.len() as f32;
    let (ascent, descent) = (line.ascent, line.descent);
    let height = px(31. * 1.25);
    div().mt_1().child(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let color = window.text_style().color;
                let baseline = bounds.origin.y + (height - ascent - descent) / 2. + ascent;
                for (index, &(font_id, id, x)) in glyphs.iter().enumerate() {
                    let origin = point(bounds.origin.x + x + px(spacing * index as f32), baseline);
                    let _ = window.paint_glyph(origin, font_id, id, size, color);
                }
            },
        )
        .w(px(width))
        .h(height),
    )
}

impl Render for WaveTransitionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let sans = cx.theme().font_sans.clone();
        let base = card(dark)
            .child(
                div()
                    .mt_3()
                    .flex()
                    .tw_text_xs()
                    .text_color(ink(dark, 0.55))
                    .child("Purchasing\u{a0}")
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if dark { hex(0xffffff) } else { ink(false, 0.9) })
                            .child("EasyUI Sponsor"),
                    ),
            )
            .child(amount(window, sans.clone()))
            .child(div().mt_4().flex().flex_1().w_full().child(rows(
                dark,
                10.,
                &[
                    ("From", "Everyday ·· 4821"),
                    ("Duration", "1 month"),
                    ("Plan", "EasyUI Sponsor"),
                    ("Fee", "Free"),
                ],
            )));
        let revealed = card(dark)
            .child(
                div()
                    .mt_3()
                    .tw_text_xs()
                    .text_color(ink(dark, 0.55))
                    .child("EasyUI sponsorship"),
            )
            .child(amount(window, sans.clone()))
            .child(div().mt_5().flex().flex_1().w_full().child(rows(
                dark,
                11.,
                &[("Plan", "EasyUI Sponsor"), ("Duration", "1 month")],
            )));

        let label: SharedString = if self.paid { "Done" } else { "Confirm" }.into();
        // `focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#3B82F6]`: the same outline as
        // `index.css`'s, whose `indicator_active` is #3B82F6.
        let button = demo_button("confirm", px(9999.), 0., window, cx)
            .flex()
            .w_full()
            .justify_center()
            .rounded_full()
            .px_5()
            .py(px(13.))
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .map(|button| {
                if dark {
                    button
                        .bg(hex(0xf7f7f8))
                        .text_color(hex(0x111114))
                        .hover(|button| button.bg(hex(0xffffff)))
                } else {
                    button
                        .bg(hex(0x000000))
                        .text_color(hex(0xffffff))
                        .hover(|button| button.bg(hsla(0., 0., 0., 0.9)))
                }
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.paid = !this.paid;
                cx.notify();
            }))
            .child(label)
            .child(self.confirm.marker());
        let overlay = div().flex().h_full().items_end().p(px(17.)).child(button);

        let shadow = theme::shadow(0., 18., 55., -34., hsla(0., 0., 0., if dark { 0.75 } else { 0.3 }));
        div().flex().w_full().justify_center().py_5().child(
            WaveTransition::new("payment", self.paid)
                .revealed_content(revealed)
                .wave_type(WaveType::Center)
                .palette(WavePalette::Rainbow)
                .source(&self.confirm)
                .duration(1.5)
                .overlay(overlay)
                .min_h(px(402.))
                .w_full()
                .max_w(px(344.))
                .rounded(px(32.))
                .border_1()
                .border_color(ink(dark, if dark { 0.09 } else { 0.08 }))
                .bg(if dark { hex(0x202020) } else { hex(0xffffff) })
                .shadow(vec![shadow])
                .child(base),
        )
    }
}
