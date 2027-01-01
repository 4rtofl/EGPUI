// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use std::rc::Rc;
use std::sync::Arc;

use egpui::TailwindShadow;
use egpui::TailwindText;
pub(super) use egpui::focus::outline;
use egpui::{
    ActiveTheme, Meteors, TrackedText, focus,
    motion::{self, Easing, Tween},
};
use gpui::{
    Animation, AnimationExt, AnyView, App, Bounds, Context, Div, ElementId, FontWeight, Hsla, MouseButton,
    MouseMoveEvent, MouseUpEvent, Pixels, SharedString, Stateful, Window, canvas, div, prelude::*, px, rgb,
};

struct Preset {
    label: &'static str,
    head: u32,
    trail: u32,
}

const PRESETS: [Preset; 4] = [
    Preset {
        label: "Monochrome Light",
        head: 0xe5e5e5,
        trail: 0x525252,
    },
    Preset {
        label: "Slate Blue",
        head: 0x94a3b8,
        trail: 0x475569,
    },
    Preset {
        label: "Sky Tint",
        head: 0x38bdf8,
        trail: 0x0284c7,
    },
    Preset {
        label: "Amber Tint",
        head: 0xfbbf24,
        trail: 0xd97706,
    },
];

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MeteorsPage { count: 25, preset: 0 }).into()
}

struct MeteorsPage {
    count: usize,
    preset: usize,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn key(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(id.clone()), name.into())
}

/// A demo `<button>` named `id` with corners of `radius`: a tab stop that Enter and Space click (GPUI clicks the
/// focused element), with `index.css`'s `:focus-visible` outline (2px of `indicator_active`, 2px out) after a key
/// moved the focus to it. The demos' buttons are `transition-colors` or `transition-all`, which move the outline's
/// color from `outline-ring/50` over 150ms. `border` is the button's own border, inside which GPUI places the outline.
pub(super) fn demo_button(
    id: impl Into<ElementId>,
    radius: Pixels,
    border: f32,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let handle = window
        .use_keyed_state(key(&id, "focus"), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let visible = focus::is_focus_visible(&handle, window, cx);
    let shown = motion::animate(window, cx, key(&id, "outline"), visible as u8 as f32, Tween::TAILWIND);
    let theme = cx.theme();
    let color = motion::mix_css(theme.accent_ring.opacity(0.5), theme.indicator_active, shown);
    div().id(id).relative().track_focus(&handle).when(visible, |button| {
        button.child(focus::outline_with_border(radius, border, 2., 2., color))
    })
}

#[derive(Default)]
struct Drag {
    bounds: Bounds<Pixels>,
    dragging: bool,
}

/// Chrome's `<input type="range" class="accent-white">` in the dark, as easyui.site shows it: a 16px high box with a
/// track 8px high in its middle (1px of #858585 around it, white up to the thumb's center and #3b3b3b after it) and a
/// white thumb 16px across. A tab stop with `index.css`'s outline (2px of `indicator_active`, 2px out, square): ← and
/// ↓ move it a step down, → and ↑ a step up, Page Down and Page Up a tenth of the range, Home and End to its ends; a
/// press or a drag moves it to the pointer. Meteors' and Scroll Velocity Text's demos have one each.
#[allow(clippy::too_many_arguments)]
pub(super) fn range(
    id: &'static str,
    value: f32,
    (min, max, step): (f32, f32, f32),
    width: Pixels,
    on_change: impl Fn(&f32, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = ElementId::from(id);
    let handle = window
        .use_keyed_state(key(&id, "focus"), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let drag = window.use_keyed_state(key(&id, "drag"), cx, |_, _| Drag::default());
    let theme = cx.theme().clone();
    let on_change = Rc::new(on_change);
    let snap = move |v: f32| (min + ((v - min) / step).round() * step).clamp(min, max);
    let at = move |x: Pixels, bounds: Bounds<Pixels>| {
        let travel = (f32::from(bounds.size.width) - 16.).max(1.);
        let t = ((f32::from(x - bounds.origin.x) - 8.) / travel).clamp(0., 1.);
        snap(min + t * (max - min))
    };
    let change = {
        let on_change = on_change.clone();
        move |next: f32, window: &mut Window, cx: &mut App| {
            if next != value {
                on_change(&next, window, cx);
            }
        }
    };
    let change = Rc::new(change);
    let center = 8. + (f32::from(width) - 16.) * ((value - min) / (max - min)).clamp(0., 1.);
    let grey = hex(0x858585);

    let follow = {
        let (drag, change) = (drag.clone(), change.clone());
        canvas(
            {
                let drag = drag.clone();
                move |bounds, _, cx| drag.update(cx, |drag, _| drag.bounds = bounds)
            },
            move |_, _, window, cx| {
                if !drag.read(cx).dragging {
                    return;
                }
                let (moving, change) = (drag.clone(), change.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase.bubble() {
                        let bounds = moving.read(cx).bounds;
                        change(at(event.position.x, bounds), window, cx);
                    }
                });
                let up = drag.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase.bubble() && event.button == MouseButton::Left {
                        up.update(cx, |drag, cx| {
                            drag.dragging = false;
                            cx.notify();
                        });
                    }
                });
            },
        )
        .absolute()
        .size_full()
    };

    div()
        .id(id)
        .relative()
        .flex_none()
        .w(width)
        .h(px(16.))
        .cursor_pointer()
        .track_focus(&handle)
        .on_key_down({
            let change = change.clone();
            move |event, window, cx| {
                let keystroke = &event.keystroke;
                if keystroke.modifiers.modified() {
                    return;
                }
                let page = ((max - min) / 10.).max(step);
                let next = match keystroke.key.as_str() {
                    "right" | "up" => value + step,
                    "left" | "down" => value - step,
                    "pageup" => value + page,
                    "pagedown" => value - page,
                    "home" => min,
                    "end" => max,
                    _ => return,
                };
                cx.stop_propagation();
                change(snap(next), window, cx);
            }
        })
        .on_mouse_down(MouseButton::Left, {
            let drag = drag.clone();
            move |event, window, cx| {
                let bounds = drag.read(cx).bounds;
                drag.update(cx, |drag, cx| {
                    drag.dragging = true;
                    cx.notify();
                });
                change(at(event.position.x, bounds), window, cx);
            }
        })
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(4.))
                .h(px(8.))
                .rounded(px(4.))
                .border_1()
                .border_color(grey)
                .bg(hex(0x3b3b3b))
                .overflow_hidden()
                .child(div().h_full().w(px(center - 1.)).bg(hex(0xffffff))),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(center - 8.))
                .size_4()
                .rounded_full()
                .bg(hex(0xffffff)),
        )
        .child(follow)
        .when(focus::is_focus_visible(&handle, window, cx), |range| {
            range.child(outline(px(0.), 2., 2., theme.indicator_active))
        })
}

impl Render for MeteorsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let preset = &PRESETS[self.preset];
        let (head, trail) = (hex(preset.head), hex(preset.trail));

        let palette = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hex(0xa3a3a3))
                    .child("Palette:"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .children(PRESETS.iter().enumerate().map(|(index, item)| {
                        let selected = index == self.preset;
                        demo_button(SharedString::from(item.label), theme.rounded_md(), 1., window, cx)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .px_2p5()
                            .py_1()
                            .rounded(theme.rounded_md())
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .border_1()
                            .cursor_pointer()
                            .map(|button| {
                                if selected {
                                    button
                                        .border_color(hex(0xffffff))
                                        .bg(hex(0x242424))
                                        .text_color(theme.text_primary)
                                        .tw_shadow_sm()
                                } else {
                                    button
                                        .border_color(hex(0x363636))
                                        .text_color(hex(0xa3a3a3))
                                        .hover(|button| button.text_color(hex(0xffffff)))
                                }
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.preset = index;
                                cx.notify();
                            }))
                            .child(div().size_2p5().rounded_full().bg(hex(item.head)))
                            .child(item.label)
                    })),
            );

        let count = div()
            .flex()
            .items_center()
            .gap_1p5()
            .tw_text_xs()
            .text_color(hex(0xa3a3a3))
            .child("Count:")
            .child(range(
                "count",
                self.count as f32,
                (10., 40., 1.),
                px(80.),
                cx.listener(|this, value: &f32, _, cx| {
                    this.count = value.round() as usize;
                    cx.notify();
                }),
                window,
                cx,
            ))
            .child(
                div()
                    .w_5()
                    .font_family(theme.font_mono.clone())
                    .text_size(px(11.))
                    .text_color(theme.text_primary)
                    .child(self.count.to_string()),
            );

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .p_3()
            .rounded(theme.rounded_xl())
            .bg(hex(0x202020))
            .border_1()
            .border_color(hex(0x363636))
            .tw_text_xs()
            .child(palette)
            .child(count);

        let card = |bg: u32| {
            div()
                .relative()
                .flex_1()
                .min_h(px(260.))
                .flex()
                .flex_col()
                .justify_between()
                .p_8()
                .rounded(theme.rounded_2xl())
                .overflow_hidden()
                .bg(hex(bg))
                .border_1()
                .border_color(hex(0x363636))
                .tw_shadow_2xl()
        };

        let ping = div().relative().size_2().child(
            div()
                .absolute()
                .size_2()
                .rounded_full()
                .bg(hex(0xe5e5e5))
                .with_animation(
                    "ping",
                    Animation::new(std::time::Duration::from_secs(1)).repeat(),
                    |dot, delta| {
                        // `animate-ping`: scale 2 and opacity 0 at 75%, held to 100%. The curve runs over each step
                        // between keyframes, so over 0% to 75% here.
                        let progress = Easing::CubicBezier(0., 0., 0.2, 1.).apply((delta / 0.75).min(1.));
                        let size = 8. * (1. + progress);
                        dot.size(px(size))
                            .left(px(4. - size / 2.))
                            .top(px(4. - size / 2.))
                            .opacity(1. - progress)
                    },
                ),
        );

        let stream = card(0x202020)
            .child(
                Meteors::new("stream")
                    .number(self.count)
                    .color(head)
                    .trail_color(trail)
                    .angle(215.)
                    .tail_length(65.),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .px_2p5()
                            .py_1()
                            .rounded(theme.rounded_md())
                            .border_1()
                            .border_color(hex(0x363636))
                            .bg(hex(0x242424).opacity(0.9))
                            .font_family(theme.font_mono.clone())
                            .tw_text_xs()
                            .text_color(hex(0xa3a3a3))
                            // `uppercase tracking-wider`.
                            .child(TrackedText::new("METEORS STREAM", 0.05)),
                    )
                    .child(ping),
            )
            .child(
                div()
                    .relative()
                    .mt_6()
                    .child(
                        div()
                            .tw_text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            // `tracking-tight`.
                            .child(TrackedText::new("Meteor Stream Engine", -0.025)),
                    )
                    .child(div().mt_2().tw_text_sm().text_color(hex(0xa3a3a3)).child(
                        "Hardware-accelerated CSS keyframe streaks streaming seamlessly across cards and hero containers.",
                    )),
            );

        let micro = card(0x242424)
            .child(
                Meteors::new("micro")
                    .number((self.count as f32 * 0.7).round() as usize)
                    .color(head)
                    .trail_color(trail)
                    .angle(215.)
                    .tail_length(45.),
            )
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .font_family(theme.font_mono.clone())
                            .tw_text_xs()
                            .text_color(hex(0x737373))
                            // `uppercase tracking-wider`.
                            .child(TrackedText::new("CARD MICRO-MOTION", 0.05)),
                    )
                    .child(
                        div()
                            .mt_1()
                            .tw_text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Zero JavaScript Runtime"),
                    )
                    .child(div().mt_2().tw_text_xs().text_color(hex(0xa3a3a3)).child(
                        "Pure CSS keyframe transforms with randomized distribution and automatic prefers-reduced-motion support.",
                    )),
            )
            .child(
                div().relative().flex().items_center().gap_2().pt_4().child(
                    demo_button("explore", theme.rounded_xl(), 0., window, cx)
                        .px_4()
                        .py_2()
                        .rounded(theme.rounded_xl())
                        .tw_text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(hex(0xffffff))
                        .text_color(hex(0x000000))
                        .tw_shadow_md()
                        .cursor_pointer()
                        .hover(|button| button.bg(hex(0xe5e5e5)))
                        .child("Explore Component"),
                ),
            );

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(toolbar)
            .child(div().flex().gap_4().child(stream).child(micro))
    }
}
