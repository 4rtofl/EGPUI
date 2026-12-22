// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The controls the effects' pages share: what the demos build with `<input type="range">`, checkboxes and round
//! color buttons, the outline `index.css` draws around the one a key moved the focus to, and the corners of a rounded
//! box that GPUI does not clip.

use std::rc::Rc;
use std::sync::Arc;

pub use egpui::focus::outline;
use egpui::focus::{focus_from_key, is_focus_visible, outline_with_border};
use egpui::theme::shadow;
use egpui::{ActiveTheme, TailwindText};
use egpui::{Icon, IconName};
use gpui::{
    App, DispatchPhase, Div, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, PathBuilder, Pixels, RenderOnce, SharedString, Stateful, Styled,
    Window, canvas, div, point, prelude::*, px, rgb,
};

/// The focus of the control `key` names: a tab stop, kept from frame to frame.
pub fn focus_handle(key: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    let key = ElementId::NamedChild(Arc::new(key.into()), "focus".into());
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

/// Makes a demo's `<button>` a tab stop, outlined as `index.css` outlines it when a key moved the focus to it
/// (`:where(a, button, input, …):focus-visible`: 2px of `--indicator-active`, 2px out) around its `radius`.
pub fn focusable(
    element: Stateful<Div>,
    key: impl Into<ElementId>,
    radius: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    focusable_with_border(element, key, radius, 0., window, cx)
}

/// [`focusable`] for a button with a border `border` wide: the outline goes around the border, as CSS draws it.
pub fn focusable_with_border(
    element: Stateful<Div>,
    key: impl Into<ElementId>,
    radius: Pixels,
    border: f32,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let focus = focus_handle(key, window, cx);
    let visible = is_focus_visible(&focus, window, cx);
    let color = cx.theme().indicator_active;
    element.relative().track_focus(&focus).when(visible, |element| {
        element.child(outline_with_border(radius, border, 2., 2., color))
    })
}

/// The ground of the gallery's page, as `main.rs` paints it: easyui.site's Preview panel, `bg-[#F1F1F2]
/// dark:bg-[#18181B]`. [`round_corners`] paints it over the corners of the demos' rounded boxes.
pub fn page_ground(cx: &App) -> Hsla {
    if cx.theme().is_dark() {
        rgb(0x18181b)
    } else {
        rgb(0xf1f1f2)
    }
    .into()
}

/// Paints the page's `ground` over the corners that a box rounded by `radius` cuts off, and the box's 1px `border`
/// along them: a browser clips the children of an `overflow-hidden` rounded box to its curve, GPUI to a rectangle.
/// Put it last in the box.
pub fn round_corners(radius: Pixels, ground: Hsla, border: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let r = f32::from(radius);
            let corners = [
                (bounds.origin, 1., 1.),
                (bounds.top_right(), -1., 1.),
                (bounds.bottom_left(), 1., -1.),
                (bounds.bottom_right(), -1., -1.),
            ];
            for (corner, sx, sy) in corners {
                let center = point(corner.x + px(r * sx), corner.y + px(r * sy));
                let arc = |radius: f32, i: usize| {
                    let angle = i as f32 / 12. * std::f32::consts::FRAC_PI_2;
                    point(
                        center.x - px(radius * angle.cos() * sx),
                        center.y - px(radius * angle.sin() * sy),
                    )
                };
                // The part of the corner outside the arc, and the line along the arc inside it.
                let mut outside = PathBuilder::fill();
                outside.move_to(corner);
                for i in 0..=12 {
                    outside.line_to(arc(r, i));
                }
                outside.close();
                let mut line = PathBuilder::fill();
                line.move_to(arc(r, 0));
                for i in 1..=12 {
                    line.line_to(arc(r, i));
                }
                for i in (0..=12).rev() {
                    line.line_to(arc(r - 1., i));
                }
                line.close();
                if let Ok(outside) = outside.build() {
                    window.paint_path(outside, ground);
                }
                if let Ok(line) = line.build() {
                    window.paint_path(line, border);
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The demos' tool bar: `rounded-xl bg-[#202020] border border-[#363636] text-xs`.
pub fn toolbar() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_3()
        .p_3()
        .rounded(px(19.6))
        .bg(rgb(0x202020))
        .border_1()
        .border_color(rgb(0x363636))
        .tw_text_xs()
}

/// A round button of `color`: `w-5 h-5 rounded-full border`, larger with a ring when `selected`.
pub fn swatch(id: impl Into<ElementId>, color: u32, selected: bool) -> Stateful<Div> {
    let white = gpui::white();
    let size = if selected { px(22.) } else { px(20.) };
    div()
        .id(id)
        .size(size)
        .when(selected, |swatch| swatch.m(px(-1.)))
        .flex_none()
        .rounded_full()
        .border_1()
        .bg(rgb(color))
        .cursor_pointer()
        .when(selected, |swatch| {
            swatch
                .border_color(white)
                .shadow(vec![shadow(0., 0., 0., 2., white.opacity(0.5))])
        })
        .when(!selected, |swatch| {
            swatch
                .border_color(white.opacity(0.2))
                .opacity(0.7)
                .hover(|swatch| swatch.opacity(1.))
        })
}

type ChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// `<input type="range">` with `accent-white`: drag along it, or click it, to pick a whole number from `min` to `max`.
/// A tab stop: the arrow keys step it by 1, Page Up and Page Down by a tenth of its range, Home and End to its ends,
/// as Chrome steps it; once a key steps it, it shows its outline, also after a click focused it.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    width: Pixels,
    on_change: ChangeHandler,
}

impl Slider {
    pub fn new(
        id: impl Into<ElementId>,
        value: f32,
        (min, max): (f32, f32),
        width: Pixels,
        on_change: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            value,
            min,
            max,
            width,
            on_change: Rc::new(on_change),
        }
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dragging = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let focus = focus_handle(self.id.clone(), window, cx);
        let focus_visible = is_focus_visible(&focus, window, cx);
        let indicator = cx.theme().indicator_active;
        let Self {
            value,
            min,
            max,
            width,
            on_change,
            ..
        } = self;
        let fraction = ((value - min) / (max - min)).clamp(0., 1.);
        let on_key_down = {
            let (on_change, focus) = (on_change.clone(), focus.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let page = ((max - min) / 10.).max(1.);
                let next = match event.keystroke.key.as_str() {
                    "right" | "up" => value + 1.,
                    "left" | "down" => value - 1.,
                    "pageup" => value + page,
                    "pagedown" => value - page,
                    "home" => min,
                    "end" => max,
                    _ => return,
                };
                cx.stop_propagation();
                // Chrome outlines a range clicked and then stepped by a key.
                focus_from_key(&focus, window, cx);
                let next = next.round().clamp(min, max);
                if next != value {
                    on_change(next, window, cx);
                }
            }
        };
        const THUMB: f32 = 14.;
        let white = gpui::white();
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .w(width)
            .h(px(THUMB))
            .cursor_pointer()
            .track_focus(&focus)
            .on_key_down(on_key_down)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(THUMB / 2. - 2.))
                    .h(px(4.))
                    .rounded_full()
                    .bg(rgb(0x5a5a5a)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(THUMB / 2. - 2.))
                    .w((width - px(THUMB)) * fraction + px(THUMB / 2.))
                    .h(px(4.))
                    .rounded_full()
                    .bg(white),
            )
            .child(
                div()
                    .absolute()
                    .left((width - px(THUMB)) * fraction)
                    .top_0()
                    .size(px(THUMB))
                    .rounded_full()
                    .bg(white),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let value_at = move |x: Pixels| {
                            let room = f32::from(bounds.size.width) - THUMB;
                            let fraction = ((f32::from(x - bounds.origin.x) - THUMB / 2.) / room).clamp(0., 1.);
                            (min + (max - min) * fraction).round()
                        };
                        window.on_mouse_event({
                            let (dragging, on_change) = (dragging.clone(), on_change.clone());
                            move |event: &MouseDownEvent, phase, window, cx| {
                                if phase == DispatchPhase::Bubble
                                    && event.button == MouseButton::Left
                                    && bounds.contains(&event.position)
                                {
                                    dragging.write(cx, true);
                                    on_change(value_at(event.position.x), window, cx);
                                }
                            }
                        });
                        window.on_mouse_event({
                            let dragging = dragging.clone();
                            move |event: &MouseMoveEvent, phase, window, cx| {
                                if phase == DispatchPhase::Bubble && *dragging.read(cx) {
                                    on_change(value_at(event.position.x), window, cx);
                                }
                            }
                        });
                        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Bubble && *dragging.read(cx) {
                                dragging.write(cx, false);
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .when(focus_visible, |slider| slider.child(outline(px(0.), 2., 2., indicator)))
    }
}

/// `<input type="checkbox">` with `accent-white`, and its `<label>`: a tab stop, outlined around the box. Toggle it
/// on the clicks of `egpui::focus::clicked_by(event, KeyboardButton::Space)`: Space and the pointer, and not Enter.
pub fn checkbox(
    id: impl Into<ElementId>,
    checked: bool,
    label: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let focus = focus_handle(id.clone(), window, cx);
    let focus_visible = is_focus_visible(&focus, window, cx);
    let indicator = cx.theme().indicator_active;
    let white = gpui::white();
    div()
        .id(id)
        .track_focus(&focus)
        .flex()
        .items_center()
        .gap_1p5()
        .cursor_pointer()
        .child(
            div()
                .relative()
                .size(px(13.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .when(checked, |box_| box_.bg(white))
                .when(!checked, |box_| box_.border_1().border_color(rgb(0x8a8a8a)))
                .when(checked, |box_| {
                    box_.child(
                        Icon::new(IconName::Check)
                            .size(px(11.))
                            .stroke_width(3.)
                            .color(rgb(0x111111)),
                    )
                })
                .when(focus_visible, |box_| box_.child(outline(px(0.), 2., 2., indicator))),
        )
        .child(label.into())
}

/// CSS `filter: drop-shadow(x y blur color)` on a line of text, which GPUI cannot blur: under the text, copies of it
/// in the shadow's color, moved by `x` and `y` and spread over the blur's Gaussian (its standard deviation is half the
/// blur), their opacities adding up to the color's.
pub fn drop_shadow_text(text: impl Fn() -> Div, x: f32, y: f32, blur: f32, color: Hsla) -> Div {
    let sigma = blur / 2.;
    let taps = [-sigma, 0., sigma];
    let weight = |d: f32| {
        if sigma > 0. {
            (-(d * d) / (2. * sigma * sigma)).exp()
        } else {
            1.
        }
    };
    let total: f32 = taps
        .iter()
        .map(|dx| taps.iter().map(|dy| weight(*dx) * weight(*dy)).sum::<f32>())
        .sum();
    let mut root = div().relative();
    for dx in taps {
        for dy in taps {
            let a = color.a * weight(dx) * weight(dy) / total;
            root = root.child(
                text()
                    .absolute()
                    .left(px(x + dx))
                    .top(px(y + dy))
                    .whitespace_nowrap()
                    .text_color(Hsla { a, ..color }),
            );
        }
    }
    root.child(text().relative())
}

/// A label in the tool bar's muted gray.
pub fn muted(text: impl Into<SharedString>) -> Div {
    div().text_color(rgb(0xa3a3a3)).child(text.into())
}
