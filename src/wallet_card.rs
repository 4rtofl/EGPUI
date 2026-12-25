// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Wallet Card (<https://easyui.site/components/wallet-card>): a dark wallet card over a blue gradient
//! surface, its cyan shine following the pointer.
//!
//! ## Differences from EasyUI
//!
//! - The blue surface's radial and linear gradients, its shine and its diagonal sweep are worked out on a canvas,
//!   in rows 2px tall, each row in pieces 12px wide that each blend between the colors at their ends. Its rounded
//!   corners are drawn over in the card's black.
//! - The surface's inset highlights are a 1px line along its top and bottom. The toggle's knob, a radial gradient,
//!   is a linear one from its top left; the inset shadows of the toggle and the button go.
//! - The cyan bloom under the surface is not drawn: in EasyUI it sits under the surface's opaque gradient, which
//!   hides it.
//! - The button's `brightness-110` on hover is its colors made 10% lighter. The letter-spacing of the texts is drawn
//!   by `text::TrackedText`, which paints each glyph after the spacing of the characters before it. `className` and
//!   `prefers-reduced-motion` are not taken.
//! - As in EasyUI, the shine is drawn at the pointer's place in the card, measured from the surface's corner, so it
//!   sits 84px under the pointer.

use std::rc::Rc;

use gpui::{
    App, Bounds, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, Point, RenderOnce, Rgba,
    SharedString, Styled, Window, canvas, div, linear_color_stop, linear_gradient, point, prelude::*, px, relative,
    rgb, size,
};

use crate::canvas_2d::{Mix, Stop, gradient_at, rgba_stop};
use crate::focus::{is_focus_visible, keyed_focus, outline};
use crate::motion::{self, Easing, Spring, Tween};
use crate::pointer::Pointer;
use crate::showcase::child_id;
use crate::text::TrackedText;
use crate::theme::shadow;
use {crate::layout, crate::layout::Measured};

type Stops = [Stop];

/// `radial-gradient(ellipse <rx> <ry> at <cx> <cy>, …)`, its sizes and center as shares of the box.
struct Radial {
    radii: (f32, f32),
    center: (f32, f32),
    stops: &'static Stops,
}

const RADIALS: [Radial; 3] = [
    Radial {
        radii: (0.70, 0.85),
        center: (0.25, 0.65),
        stops: &[
            rgba_stop(0., 11, 70, 225, 0.94),
            rgba_stop(0.48, 19, 43, 199, 0.78),
            rgba_stop(0.78, 0, 0, 0, 0.),
        ],
    },
    Radial {
        radii: (0.48, 0.75),
        center: (0.63, 0.72),
        stops: &[
            rgba_stop(0., 10, 48, 206, 0.95),
            rgba_stop(0.43, 18, 53, 207, 0.68),
            rgba_stop(0.72, 0, 0, 0, 0.),
        ],
    },
    Radial {
        radii: (0.34, 0.68),
        center: (0.88, 0.38),
        stops: &[
            rgba_stop(0., 8, 207, 230, 0.98),
            rgba_stop(0.20, 6, 169, 220, 0.92),
            rgba_stop(0.42, 9, 100, 211, 0.45),
            rgba_stop(0.68, 0, 0, 0, 0.),
        ],
    },
];
const BASE: [Stop; 3] = [
    rgba_stop(0., 0x21, 0x3b, 0xd6, 1.),
    rgba_stop(0.45, 0x12, 0x32, 0xd4, 1.),
    rgba_stop(1., 0x10, 0x2a, 0xc5, 1.),
];
const SWEEP: [Stop; 4] = [
    rgba_stop(0., 255, 255, 255, 0.),
    rgba_stop(0.36, 255, 255, 255, 0.025),
    rgba_stop(0.47, 255, 255, 255, 0.07),
    rgba_stop(0.59, 255, 255, 255, 0.),
];
const SHINE: [Stop; 2] = [rgba_stop(0., 56, 224, 240, 0.18), rgba_stop(0.7, 0, 0, 0, 0.)];

/// Where `(x, y)` falls on CSS's `linear-gradient(<degrees>)` over a `width` × `height` box, from 0 to 1.
fn linear_share(degrees: f32, width: f32, height: f32, (x, y): (f32, f32)) -> f32 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let length = (width * sin).abs() + (height * cos).abs();
    ((x - width / 2.) * sin - (y - height / 2.) * cos) / length + 0.5
}

/// `top` laid over `bottom`, which is opaque.
fn over(bottom: [f32; 3], top: Rgba) -> [f32; 3] {
    [
        bottom[0] + (top.r - bottom[0]) * top.a,
        bottom[1] + (top.g - bottom[1]) * top.a,
        bottom[2] + (top.b - bottom[2]) * top.a,
    ]
}

/// The surface's color at `(x, y)` of its `width` × `height`, with the shine at `shine` if the pointer is over the
/// card.
fn surface_color(width: f32, height: f32, (x, y): (f32, f32), shine: Option<(f32, f32)>) -> [f32; 3] {
    let base = gradient_at(&BASE, linear_share(145., width, height, (x, y)), Mix::Premultiplied);
    let mut color = [base.r, base.g, base.b];
    for radial in &RADIALS {
        let dx = (x - radial.center.0 * width) / (radial.radii.0 * width);
        let dy = (y - radial.center.1 * height) / (radial.radii.1 * height);
        color = over(color, gradient_at(radial.stops, dx.hypot(dy), Mix::Premultiplied));
    }
    if let Some((sx, sy)) = shine {
        color = over(
            color,
            gradient_at(&SHINE, (x - sx).hypot(y - sy) / 220., Mix::Premultiplied),
        );
    }
    over(
        color,
        gradient_at(&SWEEP, linear_share(124., width, height, (x, y)), Mix::Premultiplied),
    )
}

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A dark wallet card: its title and card, a button, and a blue surface with a toggle and the balance. A cyan shine
/// follows the pointer over it.
///
/// ```no_run
/// use egpui::WalletCard;
/// # fn view() -> impl gpui::IntoElement {
/// WalletCard::new("wallet").balance("$1,024.00")
/// # }
/// ```
#[derive(IntoElement)]
pub struct WalletCard {
    id: ElementId,
    balance: SharedString,
    card_type: SharedString,
    card_last_four: SharedString,
    button_label: SharedString,
    on_use_wallet: Option<OnClick>,
    disabled: bool,
    balance_label: SharedString,
}

impl WalletCard {
    /// EasyUI's example card.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            balance: "$4,566.00".into(),
            card_type: "Mastercard".into(),
            card_last_four: "3040".into(),
            button_label: "Use Wallet".into(),
            on_use_wallet: None,
            disabled: false,
            balance_label: "Total Balance".into(),
        }
    }

    /// The balance, large on the surface.
    pub fn balance(mut self, balance: impl Into<SharedString>) -> Self {
        self.balance = balance.into();
        self
    }

    /// The card's brand, as `Visa`.
    pub fn card_type(mut self, card_type: impl Into<SharedString>) -> Self {
        self.card_type = card_type.into();
        self
    }

    /// The card number's last four digits.
    pub fn card_last_four(mut self, last_four: impl Into<SharedString>) -> Self {
        self.card_last_four = last_four.into();
        self
    }

    /// The button's text.
    pub fn button_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button_label = label.into();
        self
    }

    /// Runs `handler` when the button is clicked.
    pub fn on_use_wallet(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_use_wallet = Some(Rc::new(handler));
        self
    }

    /// Turns the button off, fading it to half.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The line under the balance.
    pub fn balance_label(mut self, label: impl Into<SharedString>) -> Self {
        self.balance_label = label.into();
        self
    }
}

#[derive(Default)]
struct WalletState {
    bounds: Bounds<Pixels>,
    pointer: Option<Point<Pixels>>,
}

/// Paints the surface in `bounds`, its corners of `radius` drawn over in `corner`.
fn paint_surface(window: &mut Window, bounds: Bounds<Pixels>, shine: Option<(f32, f32)>, radius: Pixels, corner: Hsla) {
    const ROW: f32 = 2.;
    const PIECE: f32 = 12.;
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let (left, top) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let color = |x: f32, y: f32| {
        let [r, g, b] = surface_color(width, height, (x, y), shine);
        Hsla::from(Rgba { r, g, b, a: 1. })
    };
    let snap = |value: f32| value.round();
    let mut y = 0.;
    while y < height {
        let next_y = (y + ROW).min(height);
        let (row_top, row_bottom) = (snap(top + y), snap(top + next_y));
        let middle = (y + next_y) / 2.;
        let mut x = 0.;
        while x < width {
            let next_x = (x + PIECE).min(width);
            let (piece_left, piece_right) = (snap(left + x), snap(left + next_x));
            if piece_right > piece_left && row_bottom > row_top {
                window.paint_quad(gpui::fill(
                    Bounds::new(
                        point(px(piece_left), px(row_top)),
                        size(px(piece_right - piece_left), px(row_bottom - row_top)),
                    ),
                    linear_gradient(
                        90.,
                        linear_color_stop(color(x, middle), 0.),
                        linear_color_stop(color(next_x, middle), 1.),
                    ),
                ));
            }
            x = next_x;
        }
        y = next_y;
    }
    // `inset 0 1px 0 rgba(255,255,255,0.12), inset 0 -1px 1px rgba(0,0,0,0.14)`
    let edge = |y: Pixels, color: Hsla| {
        gpui::fill(
            Bounds::new(
                point(bounds.origin.x + radius, y),
                size(bounds.size.width - radius * 2., px(1.)),
            ),
            color,
        )
    };
    window.paint_quad(edge(bounds.origin.y, Hsla::from(rgb(0xffffff)).opacity(0.12)));
    window.paint_quad(edge(bounds.bottom() - px(1.), Hsla::from(rgb(0x000000)).opacity(0.14)));
    // The rounded corners: each square corner less its quarter circle, in the card's color.
    let corners = [
        (bounds.origin, point(radius, radius), 180.),
        (point(bounds.right(), bounds.origin.y), point(-radius, radius), 270.),
        (point(bounds.right(), bounds.bottom()), point(-radius, -radius), 0.),
        (point(bounds.origin.x, bounds.bottom()), point(radius, -radius), 90.),
    ];
    for (tip, toward, start) in corners {
        let center = tip + toward;
        let mut path = gpui::PathBuilder::fill();
        path.move_to(tip);
        for step in 0..=12 {
            let angle = (start + step as f32 * 7.5_f32).to_radians();
            path.line_to(point(center.x + radius * angle.cos(), center.y + radius * angle.sin()));
        }
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, corner);
        }
    }
}

/// Tailwind's `ease-out`.
const EASE_OUT: Easing = Easing::CubicBezier(0., 0., 0.2, 1.);

fn brighten(color: u32) -> Hsla {
    let color = rgb(color);
    Hsla::from(Rgba {
        r: (color.r * 1.1).min(1.),
        g: (color.g * 1.1).min(1.),
        b: (color.b * 1.1).min(1.),
        a: color.a,
    })
}

impl RenderOnce for WalletCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let state = window.use_keyed_state(id.clone(), cx, |_, _| WalletState::default());
        let (bounds, pointer_at) = {
            let state = state.read(cx);
            (state.bounds, state.pointer)
        };
        let width = bounds.size.width;
        let shine = pointer_at.map(|at| (f32::from(at.x), f32::from(at.y)));
        let white = |alpha: f32| Hsla::from(rgb(0xffffff)).opacity(alpha);
        let card_black: Hsla = rgb(0x020202).into();

        let button = Pointer::new(window, cx, child_id(&id, "button"));
        let ground = Measured::new(window, cx, child_id(&id, "button-size"));
        let active = !self.disabled;
        // A `<button>`, out of the tab order while `disabled`.
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let focus_shown = active && is_focus_visible(&focus, window, cx);
        let hovered = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if button.hovered && active { 1. } else { 0. },
            Tween::new(0.15, EASE_OUT),
        );
        let pressed = button.pressed && active;
        // framer-motion's `whileTap` scale and Tailwind's `active:scale-[0.98]` both apply while pressed.
        let tap = motion::animate(
            window,
            cx,
            child_id(&id, "tap"),
            if pressed { 0.97 } else { 1. },
            Spring::FRAMER_SCALE,
        );
        // Tailwind's `scale-*` and `translate-*` set CSS's own `scale` and `translate`, which the button's
        // `transition-[transform,filter,box-shadow]` leaves out: they change at once.
        let press = if pressed { 0.98 } else { 1. };
        let lift = if pressed || !(button.hovered && active) {
            0.
        } else {
            -1.
        };
        let scale = tap * press;
        let size = ground.bounds_or_default(cx).size;
        let (from, to) = (
            motion::mix_css(rgb(0x1675e8), brighten(0x1675e8), hovered),
            motion::mix_css(rgb(0x4698ed), brighten(0x4698ed), hovered),
        );
        let on_use_wallet = self.on_use_wallet.clone();
        let grow_x = size.width * (scale - 1.) / 2.;
        let grow_y = size.height * (scale - 1.) / 2.;
        let use_wallet = div()
            .id(child_id(&id, "use-wallet"))
            .relative()
            .flex_none()
            .top(px(lift))
            .min_h(px(35.) * scale)
            .px(px(16.) + grow_x)
            .mx(-grow_x)
            .my(-grow_y)
            .flex()
            .items_center()
            .rounded_full()
            .bg(linear_gradient(
                135.,
                linear_color_stop(from, 0.),
                linear_color_stop(to, 1.),
            ))
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(white(0.95))
            .shadow(vec![shadow(
                0.,
                motion::lerp(3., 5., hovered),
                motion::lerp(9., 13., hovered),
                0.,
                Hsla::from(rgb(0x0047b4)).opacity(motion::lerp(0.24, 0.32, hovered)),
            )])
            .when(!active, |button| button.opacity(0.5))
            .when(active, |button| {
                button
                    .cursor_pointer()
                    .track_focus(&focus)
                    .on_click(move |event, window, cx| {
                        if let Some(on_use_wallet) = &on_use_wallet {
                            on_use_wallet(event, window, cx);
                        }
                    })
            })
            .child(TrackedText::new(self.button_label.clone(), -0.01))
            // `focus-visible:outline-2 outline-white outline-offset-3`, in place of the page's outline.
            .when(focus_shown, |button| {
                button.child(outline(size.height.max(px(35.)) / 2., 2., 3., white(1.)))
            });
        let use_wallet = button.track(use_wallet).child(ground.probe());

        let surface_inset = (px(84.), px(4.));
        let painted = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| paint_surface(window, bounds, shine, px(22.), card_black),
        )
        .absolute()
        .inset_0();
        let toggle = div()
            .absolute()
            .left(px(21.))
            .top(px(25.))
            .h(px(27.))
            .w(px(47.))
            .rounded_full()
            .shadow(vec![shadow(0., 2., 6., 0., Hsla::from(rgb(0x000000)).opacity(0.16))])
            .flex()
            .child(div().flex_1().rounded_l_full().bg(white(0.92)))
            .child(div().flex_1().rounded_r_full().bg(white(0.13)))
            .child(
                div()
                    .absolute()
                    .left(px(2.))
                    .top(px(2.))
                    .size(px(23.))
                    .rounded_full()
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(rgb(0xffffff), 0.),
                        linear_color_stop(gpui::rgba(0xbfc9e0e6), 1.),
                    ))
                    .shadow(vec![shadow(0., 2., 5., 0., Hsla::from(rgb(0x000000)).opacity(0.22))]),
            );
        let balance_size = f32::from(window.viewport_size().width * 0.041).clamp(29., 38.);
        let balance = div()
            .absolute()
            .bottom(px(23.))
            .left(px(22.))
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .whitespace_nowrap()
                    .text_size(px(balance_size))
                    .font_weight(FontWeight::LIGHT)
                    .line_height(relative(0.95))
                    .text_color(white(0.85))
                    .child(TrackedText::new(self.balance.clone(), -0.045)),
            )
            .child(
                div()
                    .mt(px(8.))
                    .text_size(px(12.))
                    .line_height(relative(1.))
                    .text_color(white(0.4))
                    .child(TrackedText::new(self.balance_label.clone(), -0.01)),
            );
        let surface = div()
            .absolute()
            .top(surface_inset.0)
            .left(surface_inset.1)
            .right(surface_inset.1)
            .bottom(surface_inset.1)
            .child(painted)
            .child(toggle)
            .child(balance);

        let header = div()
            .relative()
            .flex()
            .min_h(px(84.))
            .items_start()
            .justify_between()
            .px(px(22.))
            .pt(px(23.))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(22.))
                            .line_height(relative(1.05))
                            .text_color(white(0.9))
                            .child(TrackedText::new("Wallet", -0.025)),
                    )
                    .child(
                        div()
                            .mt(px(7.))
                            .text_size(px(12.))
                            .line_height(relative(1.2))
                            .text_color(white(0.4))
                            .child(TrackedText::new(
                                format!("{} Ending with {}", self.card_type, self.card_last_four),
                                -0.01,
                            )),
                    ),
            )
            .child(use_wallet);

        let measure = state.clone();
        let moved = state.clone();
        let left = state.clone();
        div()
            .id(id.clone())
            .relative()
            .w_full()
            .max_w(px(458.))
            .h(width * (285. / 458.))
            .overflow_hidden()
            .rounded(px(26.))
            .bg(card_black)
            .text_color(rgb(0xffffff))
            .shadow(vec![
                shadow(0., 24., 42., 0., Hsla::from(rgb(0x000000)).opacity(0.48)),
                shadow(0., 8., 20., 0., Hsla::from(rgb(0x000000)).opacity(0.28)),
            ])
            .on_mouse_move(move |event, _, cx| {
                moved.update(cx, |state, cx| {
                    state.pointer = Some(event.position - state.bounds.origin);
                    cx.notify();
                })
            })
            .on_hover(move |hovered, _, cx| {
                if !*hovered {
                    left.update(cx, |state, cx| {
                        state.pointer = None;
                        cx.notify();
                    })
                }
            })
            .child(surface)
            .child(header)
            .child(layout::write_bounds(&measure, |state, bounds| {
                layout::set(&mut state.bounds, bounds)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{linear_share, surface_color};

    #[test]
    fn spans_a_css_linear_gradient_corner_to_corner() {
        // CSS sizes the gradient line so that the corners its angle points from and to land on 0 and 1.
        let (w, h) = (300., 200.);
        assert!(linear_share(145., w, h, (0., 0.)).abs() < 1e-5);
        assert!((linear_share(145., w, h, (w, h)) - 1.).abs() < 1e-5);
        assert!((linear_share(145., w, h, (w / 2., h / 2.)) - 0.5).abs() < 1e-5);
        assert!((linear_share(90., w, h, (w, 0.)) - 1.).abs() < 1e-5);
    }

    #[test]
    fn the_hotspot_is_cyan() {
        let [r, g, b] = surface_color(450., 190., (0.88 * 450., 0.38 * 190.), None);
        assert!(g > r && b > r && g > 0.7);
    }
}
