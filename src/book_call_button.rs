// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Book Call Button (<https://easyui.site/components/book-call-button>).
//!
//! ## Differences from EasyUI
//!
//! - framer-motion's `scale` (1.01 on hover and 0.975 when pressed) multiplies every length in the button (the
//!   capsule's position, the font size, the icon and the focus ring), resizing it about its center.
//! - The phone icon's `scale` and `rotate` are drawn on a `canvas` with the points turned.
//! - The root's `box-shadow: inset 0 0 0 3px #111` is not drawn, since in EasyUI too it is hidden by the black layer
//!   over it.
//! - `prefers-reduced-motion` is not followed.

use gpui::{
    App, Bounds, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, KeyboardButton, ParentElement, PathBuilder,
    Pixels, Point, RenderOnce, SharedString, Styled, Window, canvas, div, fill, point, prelude::*, px, relative, rgb,
    size,
};

use crate::focus::{self, keyed_focus};
use crate::motion::{self, Spring};
use crate::pressable::{self, TAP_KEYS, child_id};
use crate::text::TrackedText;
use crate::theme::ActiveTheme;

const PILL_WIDTH: f32 = 306.;
const PILL_HEIGHT: f32 = 96.;
/// The room between the pill's edge and the capsule.
const PILL_INSET: f32 = 10.;
/// The capsule's width at rest, as a part of the pill's.
const CAPSULE_REST: f32 = 0.36;

const ACCENT: u32 = 0x82ff22;
const INK: u32 = 0x090909;
const FOREGROUND: u32 = 0xf5f5f5;

const EXPAND_SPRING: Spring = Spring::new(190., 24., 0.85);
const CONTENT_SPRING: Spring = Spring::new(280., 24., 0.7);
const TAP_SPRING: Spring = Spring::new(420., 24., 1.);

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A "Book a call" pill: a green capsule on the left with a dotted arrow, and a label. While hovered, the capsule
/// fills the pill, the label slides out and a ringing phone fades in.
///
/// ```no_run
/// use egpui::BookCallButton;
/// # fn view() -> impl gpui::IntoElement {
/// BookCallButton::new("book").on_click(|_, _, _| println!("Book a call clicked"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct BookCallButton {
    id: ElementId,
    label: SharedString,
    href: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl BookCallButton {
    /// A pill labeled "Book a call".
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Book a call".into(),
            href: None,
            on_click: None,
        }
    }

    /// The label to the right of the dotted arrow (EasyUI's `children`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Opens this URL when clicked, in place of [`BookCallButton::on_click`] (EasyUI renders an `<a>`).
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Runs `handler` when the pill is clicked. Not run when [`BookCallButton::href`] is given.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// The pointer over the pill, and EasyUI's `hovered`: what the three layers move to. `hovered` also turns on when
/// the pointer goes down and off when it goes up, as EasyUI's `onPointerDown` and `onPointerUp` do, and with the
/// focus (`onFocus`, `onBlur`). Enter held on the focused pill presses it as the pointer does: framer-motion sends
/// a `pointerdown` and a `pointerup` for it.
#[derive(Clone, Copy, Default)]
struct State {
    over: bool,
    pressed: bool,
    key_pressed: bool,
    focused: bool,
    hovered: bool,
}

impl RenderOnce for BookCallButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let state = window.use_keyed_state(child_id(&id, "state"), cx, |_, _| State::default());
        // A `<button>` or a link with an `href`: a tab stop either way.
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let focused = focus.is_focused(window);
        if focused != state.read(cx).focused {
            state.update(cx, |state, _| {
                state.focused = focused;
                state.hovered = focused;
                if !focused {
                    state.key_pressed = false;
                }
            });
        }
        let now = *state.read(cx);
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let outline_color = cx.theme().indicator_active;

        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if now.pressed || now.key_pressed {
                0.975
            } else if now.over {
                1.01
            } else {
                1.
            },
            TAP_SPRING,
        );
        let target = if now.hovered { 1. } else { 0. };
        let expand = motion::animate(window, cx, child_id(&id, "expand"), target, EXPAND_SPRING);
        let content = motion::animate(window, cx, child_id(&id, "content"), target, CONTENT_SPRING);

        let k = scale;
        let capsule_width = motion::lerp(PILL_WIDTH * CAPSULE_REST, PILL_WIDTH - PILL_INSET * 2., expand);
        let update = |change: fn(&mut State)| {
            let state = state.clone();
            move |cx: &mut App| {
                state.update(cx, |state, cx| {
                    change(state);
                    cx.notify();
                })
            }
        };
        let (enter, leave) = (
            update(|s| (s.over, s.hovered) = (true, true)),
            update(|s| (s.over, s.hovered) = (false, false)),
        );
        let down = update(|s| (s.pressed, s.hovered) = (true, true));
        let up = update(|s| (s.pressed, s.hovered) = (false, false));
        let up_out = update(|s| s.pressed = false);
        let key_down = update(|s| (s.key_pressed, s.hovered) = (true, true));
        let key_up = update(|s| {
            if s.key_pressed {
                (s.key_pressed, s.hovered) = (false, false);
            }
        });
        let (href, on_click) = (self.href, self.on_click);

        let rest = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(18. * content * k))
            .right(px(-18. * content * k))
            .flex()
            .items_center()
            .opacity(1. - content)
            .child(
                div()
                    .h_full()
                    .w(relative(CAPSULE_REST))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(dotted_arrow(k)),
            )
            .child(
                div()
                    .pl(px(8. * k))
                    .whitespace_nowrap()
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(31. * k))
                    .line_height(relative(1.))
                    .text_color(hsla(FOREGROUND))
                    .child(TrackedText::new(self.label, -0.045)),
            );

        let phone = div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .opacity(content)
            .child(phone_icon(
                k,
                motion::lerp(0.5, 1., content),
                motion::lerp(-8., 0., content),
            ));

        div()
            .id(id)
            .relative()
            .flex_none()
            .w(px(PILL_WIDTH))
            .h(px(PILL_HEIGHT))
            .cursor_pointer()
            .on_hover(move |hovered, _, cx| if *hovered { enter(cx) } else { leave(cx) })
            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| down(cx))
            .on_mouse_up(gpui::MouseButton::Left, move |_, _, cx| up(cx))
            .on_mouse_up_out(gpui::MouseButton::Left, move |_, _, cx| up_out(cx))
            .track_focus(&focus)
            .on_key_down(move |event, _, cx| {
                if TAP_KEYS.contains(&event.keystroke.key.as_str())
                    && !event.keystroke.modifiers.modified()
                    && !event.is_held
                {
                    key_down(cx);
                }
            })
            .on_key_up(move |event, _, cx| {
                if TAP_KEYS.contains(&event.keystroke.key.as_str()) {
                    key_up(cx);
                }
            })
            .on_click(move |event, window, cx| match &href {
                // A link follows Enter; Space only scrolls the page.
                Some(href) => {
                    if crate::focus::clicked_by(event, KeyboardButton::Enter) {
                        cx.open_url(href);
                    }
                }
                None => {
                    if let Some(on_click) = &on_click {
                        on_click(event, window, cx);
                    }
                }
            })
            .child(
                crate::pressable::scaled(scale)
                    .overflow_hidden()
                    .rounded_full()
                    .bg(hsla(INK))
                    .child(
                        div()
                            .absolute()
                            .top(px(PILL_INSET * k))
                            .bottom(px(PILL_INSET * k))
                            .left(px(PILL_INSET * k))
                            .w(px(capsule_width * k))
                            .rounded_full()
                            .bg(hsla(ACCENT)),
                    )
                    .child(rest)
                    .child(phone),
            )
            // The page's `:focus-visible` outline: the pill's `outline-none` comes before it, and its
            // `focus-visible:ring-*` is a `box-shadow`, which the inline `box-shadow` replaces.
            .when(focus_visible, |pill| {
                pill.child(
                    pressable::scaled(scale).child(focus::focus_visible(px(PILL_HEIGHT / 2. * scale), outline_color)),
                )
            })
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The dots of the arrow at rest, in its 48 × 48 box.
const DOTS: [(f32, f32); 10] = [
    (17., 13.),
    (28., 13.),
    (28., 22.),
    (38., 29.),
    (28., 30.),
    (38., 37.),
    (28., 44.),
    (17., 47.),
    (17., 25.),
    (17., 36.),
];

/// The dotted arrow, 48px at `scale` 1.
fn dotted_arrow(scale: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let unit = f32::from(bounds.size.width) / 48.;
            for (x, y) in DOTS {
                let origin = bounds.origin + point(px((x - 3.) * unit), px((y - 3.) * unit));
                window.paint_quad(
                    fill(Bounds::new(origin, size(px(6. * unit), px(6. * unit))), hsla(INK))
                        .corner_radii(px(3. * unit)),
                );
            }
        },
    )
    .size(px(48. * scale))
}

/// A piece of the phone's outline, in its 52 × 52 box.
enum Segment {
    Move(f32, f32),
    Line(f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
}

use Segment::{Cubic, Line, Move};

/// The handset (closed) and the two ringing arcs, from EasyUI's SVG paths.
const HANDSET: &[Segment] = &[
    Move(17.5, 11.7),
    Cubic(15.4, 10.2, 12.8, 10.8, 11.5, 13.),
    Line(9.4, 16.7),
    Cubic(8.3, 18.6, 8.4, 20.9, 9.7, 22.6),
    Cubic(14.4, 29.1, 20.2, 34.9, 26.7, 39.6),
    Cubic(28.4, 40.9, 30.7, 41., 32.6, 39.9),
    Line(36.3, 37.8),
    Cubic(38.5, 36.5, 39.1, 33.9, 37.6, 31.8),
    Line(34.2, 27.),
    Cubic(32.9, 25.2, 30.4, 24.7, 28.6, 26.),
    Line(26.5, 27.5),
    Cubic(23.8, 25.5, 21.5, 23.2, 19.5, 20.5),
    Line(21., 18.4),
    Cubic(22.3, 16.6, 21.8, 14.1, 20., 12.8),
    Line(17.5, 11.7),
];
const NEAR_ARC: &[Segment] = &[Move(32.7, 11.4), Cubic(36.5, 12.5, 39.5, 15.5, 40.6, 19.3)];
const FAR_ARC: &[Segment] = &[Move(36.4, 7.2), Cubic(42., 8.8, 46.4, 13.2, 48., 18.8)];

/// The phone, 52px at `scale` 1, shrunk by `zoom` and turned `degrees` about its center.
fn phone_icon(scale: f32, zoom: f32, degrees: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let unit = f32::from(bounds.size.width) / 52. * zoom;
            let center = bounds.center();
            let (sin, cos) = degrees.to_radians().sin_cos();
            let at = |x: f32, y: f32| -> Point<Pixels> {
                let (dx, dy) = ((x - 26.) * unit, (y - 26.) * unit);
                center + point(px(dx * cos - dy * sin), px(dx * sin + dy * cos))
            };
            let stroke = px(3. * unit);
            for (segments, closed) in [(HANDSET, true), (NEAR_ARC, false), (FAR_ARC, false)] {
                let mut path = PathBuilder::stroke(stroke);
                let mut ends = Vec::new();
                for segment in segments {
                    match *segment {
                        Move(x, y) => {
                            path.move_to(at(x, y));
                            ends.push(at(x, y));
                        }
                        Line(x, y) => path.line_to(at(x, y)),
                        Cubic(x1, y1, x2, y2, x, y) => {
                            path.cubic_bezier_to(at(x, y), at(x1, y1), at(x2, y2));
                            ends.push(at(x, y));
                        }
                    }
                }
                if closed {
                    path.close();
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, hsla(INK));
                }
                // The path ends a stroke flat; the SVG's `stroke-linecap="round"` ends it with half a dot.
                if !closed && let (Some(first), Some(last)) = (ends.first(), ends.last()) {
                    for end in [*first, *last] {
                        let half = stroke / 2.;
                        window.paint_quad(
                            fill(Bounds::new(end - point(half, half), size(stroke, stroke)), hsla(INK))
                                .corner_radii(half),
                        );
                    }
                }
            }
        },
    )
    .size(px(52. * scale))
}
