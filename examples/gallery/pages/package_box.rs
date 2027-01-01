// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::focus::is_focus_visible;
use egpui::theme::shadow;
use egpui::{ActiveTheme, PackageBox, PackageBoxColors};
use gpui::{AnyView, App, Context, FocusHandle, FontWeight, Hsla, Rgba, Window, div, prelude::*, px, relative};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| PackageBoxPage {
        mode: 0,
        focus: [(); 3].map(|_| cx.focus_handle().tab_stop(true)),
    })
    .into()
}

const MODES: [&str; 3] = ["Cardboard", "Cream", "Dark"];

fn color(hex: u32) -> Hsla {
    Rgba {
        r: ((hex >> 16) & 0xff) as f32 / 255.,
        g: ((hex >> 8) & 0xff) as f32 / 255.,
        b: (hex & 0xff) as f32 / 255.,
        a: 1.,
    }
    .into()
}

fn colors(mode: usize) -> PackageBoxColors {
    match mode {
        1 => PackageBoxColors {
            box_color: color(0xc7a379),
            tape: color(0xe8dcbe),
            paper: color(0xfffdfa),
            ink: color(0x1f1d1a),
            accent: color(0xd9532f),
        },
        2 => PackageBoxColors {
            box_color: color(0x3b322a),
            tape: color(0x5e5246),
            paper: color(0x1f1e1c),
            ink: color(0xf2ece4),
            accent: color(0xe0683b),
        },
        _ => PackageBoxColors::default(),
    }
}

struct PackageBoxPage {
    mode: usize,
    /// The theme `<button>`s, each a tab stop.
    focus: [FocusHandle; 3],
}

impl Render for PackageBoxPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let pills = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .p_1()
            .rounded_full()
            .bg(theme.surface_raised)
            .border_1()
            .border_color(theme.border)
            .text_size(px(11.))
            .line_height(relative(1.5))
            .children(MODES.iter().enumerate().map(|(i, name)| {
                let ring = is_focus_visible(&self.focus[i], window, cx);
                let pill = div()
                    .id(("package-box-mode", i))
                    .track_focus(&self.focus[i])
                    .relative()
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.mode = i;
                        cx.notify();
                    }))
                    .child(*name)
                    // The page's `:focus-visible` outline: 2px of `--indicator-active`, 2px out.
                    .when(ring, |pill| {
                        pill.child(
                            div()
                                .absolute()
                                .top(px(-4.))
                                .left(px(-4.))
                                .right(px(-4.))
                                .bottom(px(-4.))
                                .rounded_full()
                                .border_2()
                                .border_color(theme.indicator_active),
                        )
                    });
                if self.mode == i {
                    pill.bg(theme.text_primary).text_color(theme.bg).shadow(vec![shadow(
                        0.,
                        1.,
                        2.,
                        0.,
                        gpui::hsla(0., 0., 0., 0.05),
                    )])
                } else {
                    let hover = theme.text_primary;
                    pill.text_color(theme.text_muted).hover(move |s| s.text_color(hover))
                }
            }));

        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .p_4()
            .w_full()
            .max_w(px(576.))
            .mx_auto()
            .child(pills)
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    // A new id per theme starts a new box, as React's `key` does.
                    .child(
                        PackageBox::new(("package-box", self.mode))
                            .colors(colors(self.mode))
                            .max_width(440.),
                    ),
            )
            .child(
                div()
                    .px_2()
                    .text_size(px(11.))
                    .text_center()
                    .text_color(theme.text_muted)
                    .child(
                        "Click or tap the box or button to unfold 3D flaps and reveal packing slip. Fully responsive on mobile.",
                    ),
            )
    }
}
