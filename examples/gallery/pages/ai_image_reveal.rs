// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use std::{f32::consts::TAU, time::Duration};

use egpui::focus::is_focus_visible;
use egpui::{AIImageReveal, ActiveTheme, Icon, IconName, tailwind};
use gpui::{
    Animation, AnimationExt, AnyView, App, Context, ImageSource, SharedUri, Task, Window, div, prelude::*, px, rgb,
};

use super::effect_controls::{focus_handle, outline};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let mut page = AIImageRevealPage {
            index: 0,
            src: None,
            busy: false,
            timer: None,
        };
        page.generate(window, cx);
        page
    })
    .into()
}

/// The demo's three prompts and their photos.
const SAMPLES: [(&str, &str); 3] = [
    (
        "Mountain lake at sunset, soft haze",
        "https://images.unsplash.com/photo-1470770841072-f978cf4d019e?auto=format&fit=crop&w=900&q=85",
    ),
    (
        "Aurora over a still lake, stars, mountains",
        "https://images.unsplash.com/photo-1511497584788-876760111969?auto=format&fit=crop&w=900&q=85",
    ),
    (
        "A quiet mountain lake beneath a clear sky",
        "https://images.unsplash.com/photo-1501785888041-af3ef285b470?auto=format&fit=crop&w=900&q=85",
    ),
];

struct AIImageRevealPage {
    index: usize,
    src: Option<&'static str>,
    busy: bool,
    timer: Option<Task<()>>,
}

impl AIImageRevealPage {
    /// A fake "generate": back to the particle cloud, until the "API" answers 2.4 s later.
    fn generate(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let next = (self.index + usize::from(self.src.is_some())) % SAMPLES.len();
        self.index = next;
        self.src = None;
        self.busy = true;
        self.timer = Some(cx.spawn(async move |page, cx| {
            cx.background_executor().timer(Duration::from_millis(2400)).await;
            page.update(cx, |page, cx| {
                page.src = Some(SAMPLES[next].1);
                page.busy = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for AIImageRevealPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let busy = self.busy;
        let icon_color = if dark {
            rgb(tailwind::NEUTRAL_900)
        } else {
            rgb(0xffffff)
        };
        let icon = if busy {
            div()
                .with_animation(
                    "spin",
                    Animation::new(Duration::from_secs(1)).repeat(),
                    move |icon, delta| {
                        icon.child(
                            Icon::new(IconName::RefreshCw)
                                .size(px(16.))
                                .color(icon_color)
                                .rotate(gpui::radians(delta * TAU)),
                        )
                    },
                )
                .into_any_element()
        } else {
            Icon::new(IconName::RefreshCw)
                .size(px(16.))
                .color(icon_color)
                .into_any_element()
        };
        // The `<button>`: a tab stop unless disabled, with `focus-visible:ring-2 focus-visible:ring-neutral-400
        // focus-visible:ring-offset-2` (the offset white, black when dark). Disabled, it keeps the focus and the ring.
        let focus = focus_handle("generate", window, cx);
        let focus_visible = is_focus_visible(&focus, window, cx);
        let offset = if dark { rgb(0x000000) } else { rgb(0xffffff) };
        div()
            .flex()
            .min_h(px(420.))
            .w_full()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_5()
            .px_4()
            .py_10()
            // `w-full min-w-[240px] max-w-[440px]`, in a block: taffy would measure the square box at the column's
            // whole width otherwise, and push the button out of the page.
            .child(
                div().w_full().child(
                    div().mx_auto().w_full().min_w(px(240.)).max_w(px(440.)).child(
                        AIImageReveal::new("ai-image-reveal")
                            .src(self.src.map(|src| ImageSource::from(SharedUri::from(src))))
                            .alt(SAMPLES[self.index].0),
                    ),
                ),
            )
            .child(
                div()
                    .id("generate")
                    .relative()
                    .flex()
                    .size_9()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(if dark {
                        rgb(0xffffff)
                    } else {
                        rgb(tailwind::NEUTRAL_900)
                    })
                    .when(busy, |button| button.opacity(0.5))
                    .when(!busy, |button| {
                        button
                            .cursor_pointer()
                            .track_focus(&focus)
                            .on_click(cx.listener(|page, _, window, cx| page.generate(window, cx)))
                    })
                    .child(icon)
                    .when(focus_visible, |button| {
                        button.child(outline(px(18.), 2., 0., offset.into())).child(outline(
                            px(18.),
                            2.,
                            2.,
                            rgb(tailwind::NEUTRAL_400).into(),
                        ))
                    }),
            )
    }
}
