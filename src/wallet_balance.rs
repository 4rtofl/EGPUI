// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Wallet Balance (<https://easyui.site/components/wallet-balance>).
//!
//! # Differences from EasyUI
//!
//! - EasyUI draws a 340×400 stage and scales it to the width with `transform: scale`. GPUI has no transform, so
//!   every length (positions, sizes, text, corners, shadows) is multiplied by the scale. The cards' own `scale` (0.89
//!   when hidden, around their top middle) multiplies their lengths the same way.
//! - A card's logo is a function of the scale it is drawn at ([`WalletAccount::logo`]), so that it shrinks with its
//!   card. EasyUI requires a logo; here a card without one shows the account's name (EasyUI uses the name only for
//!   `aria-label`).
//! - The pouch and the eye are drawn on GPUI's `canvas`. The pouch's `drop-shadow` is the shadow of a box with its
//!   corners under it. The stitches' round ends are 1px longer square ends.
//! - Letter spacing (`tracking-*`) is drawn by `text::TrackedText`, which paints each glyph after the spacing of the
//!   characters before it. The label, a `<p>` that wraps, is drawn by its `wrap()`.
//! - The cross-fade between a value and its mask fades the opacity only: GPUI has no `filter: blur`.
//! - A card's `inset` top highlight is a 1px top border on the card's corners.
//! - A card's `overflow-hidden` clips its content to its round corners. GPUI clips to a square, so the layer of the
//!   white gradient over the card's color is rounded to the card's corners too.
//! - The WISE and PayPal logos are upright: their text is italic, and there is no italic Geist in the assets.
//! - `role`, `aria-*`, the live region and `className`/`style` are left out: EGPUI fills no accessibility tree.
//! - The eye button shrinks (`active:scale-[0.92]`) while the mouse presses it; Space held on it does not shrink it.
//! - There is no `locale`: amounts are written as `en-US` writes them.
//! - `prefers-reduced-motion` is not read.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, Hsla, IntoElement, MouseButton, ParentElement, PathBuilder, Pixels,
    Point, RenderOnce, SharedString, Styled, Window, canvas, div, linear_color_stop, linear_gradient, point,
    prelude::*, px, relative,
};

use crate::chart::{self, EASE_OUT, P, key};
use crate::focus::{self, keyed_focus};
use crate::layout::Measured;
use crate::motion::Spring;
use crate::motion::{self, Easing, Transition, Tween};
use crate::tailwind::TailwindText;
use crate::text::tracked;
use crate::theme::{ActiveTheme, shadow};

const STAGE_W: f32 = 340.;
const STAGE_H: f32 = 400.;
const CARD_W: f32 = 266.;
const CARD_H: f32 = 130.;
const CARD_LEFT: f32 = (STAGE_W - CARD_W) / 2.;
const HIDE_SCALE: f32 = 0.89;
const MAX_CARDS: usize = 3;
const MASK: &str = "******";

/// A card's top when the balances show, fanned out.
fn visible_top(i: usize) -> f32 {
    13. + i as f32 * 49.5
}

/// A card's top when the balances are hidden, tucked into the pouch.
fn hidden_top(i: usize) -> f32 {
    75. + i as f32 * 35.
}

type Logo = Rc<dyn Fn(f32) -> AnyElement>;

/// An account of a [`WalletBalance`], drawn as a card.
#[derive(Clone)]
pub struct WalletAccount {
    id: SharedString,
    name: SharedString,
    balance: f64,
    logo: Option<Logo>,
    background: Hsla,
    amount_color: Option<Hsla>,
}

impl WalletAccount {
    /// The account `id`, named `name`, holding `balance`, on a card of `background`.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        balance: f64,
        background: impl Into<Hsla>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            balance,
            logo: None,
            background: background.into(),
            amount_color: None,
        }
    }

    /// The brand mark on the left of the card: `logo(scale)` draws it at `scale` times its size. Without one, the
    /// card shows the account's name.
    pub fn logo(mut self, logo: impl Fn(f32) -> AnyElement + 'static) -> Self {
        self.logo = Some(Rc::new(logo));
        self
    }

    /// The color of the amount on the card (black at 45% by default).
    pub fn amount_color(mut self, color: impl Into<Hsla>) -> Self {
        self.amount_color = Some(color.into());
        self
    }
}

fn stripe_mark(scale: f32) -> AnyElement {
    tracked("stripe", 22. * scale, -0.045)
        .font_weight(FontWeight::BOLD)
        .line_height(relative(1.))
        .text_color(chart::hex(0xffffff))
        .into_any_element()
}

fn wise_mark(scale: f32) -> AnyElement {
    let color = chart::hex(0x163300);
    div()
        .flex()
        .items_center()
        .gap(px(3. * scale))
        .text_color(color)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    // `M12.2 0 5 8.4h4.6L6.7 15.6 17 4.2h-5.1L14.4 0z` of a 17×16 box fitted into 15×14.
                    let k = 0.875 * scale;
                    let dx = (15. - 17. * 0.875) / 2. * scale;
                    let points: Vec<P> = [
                        (12.2, 0.),
                        (5., 8.4),
                        (9.6, 8.4),
                        (6.7, 15.6),
                        (17., 4.2),
                        (11.9, 4.2),
                        (14.4, 0.),
                    ]
                    .iter()
                    .map(|(x, y)| (dx + x * k, y * k))
                    .collect();
                    chart::fill_polygon(window, bounds.origin, &points, color);
                },
            )
            .w(px(15. * scale))
            .h(px(14. * scale)),
        )
        .child(
            tracked("WISE", 21. * scale, -0.04)
                .font_weight(FontWeight::EXTRA_BOLD)
                .italic()
                .line_height(relative(1.)),
        )
        .into_any_element()
}

fn paypal_mark(scale: f32) -> AnyElement {
    div()
        .flex()
        .font_weight(FontWeight::EXTRA_BOLD)
        .italic()
        .line_height(relative(1.))
        .child(tracked("Pay", 21. * scale, -0.04).text_color(chart::hex(0x253b80)))
        .child(tracked("Pal", 21. * scale, -0.04).text_color(chart::hex(0x179bd7)))
        .into_any_element()
}

/// `DEFAULT_ACCOUNTS`: Stripe, Wise and PayPal, with typographic stand-ins for their marks.
pub fn default_accounts() -> Vec<WalletAccount> {
    vec![
        WalletAccount::new("stripe", "Stripe", 32495., chart::hex(0xa9a6f0))
            .logo(stripe_mark)
            .amount_color(chart::hex(0x5f5c98)),
        WalletAccount::new("wise", "Wise", 45654., chart::hex(0xa0d67b))
            .logo(wise_mark)
            .amount_color(chart::hex(0x4f7a3b)),
        WalletAccount::new("paypal", "PayPal", 345865., chart::hex(0xdedede))
            .logo(paypal_mark)
            .amount_color(chart::hex(0x6d6d6d)),
    ]
}

type VisibleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Cards tucked in a pouch: the eye shows or hides the balances, and the cards fan out of the pouch or sink into it.
///
/// ```no_run
/// use egpui::WalletBalance;
/// # fn view() -> impl gpui::IntoElement {
/// WalletBalance::new("wallet").on_visible_change(|visible, _, _| println!("{visible}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct WalletBalance {
    id: ElementId,
    accounts: Vec<WalletAccount>,
    visible: Option<bool>,
    default_visible: bool,
    on_visible_change: Option<VisibleHandler>,
    currency: SharedString,
    total_label: SharedString,
}

impl WalletBalance {
    /// A wallet of [`default_accounts`], showing its balances, in US dollars.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            accounts: default_accounts(),
            visible: None,
            default_visible: true,
            on_visible_change: None,
            currency: "USD".into(),
            total_label: "Total Balance".into(),
        }
    }

    /// The accounts: the first three are shown.
    pub fn accounts(mut self, accounts: Vec<WalletAccount>) -> Self {
        self.accounts = accounts;
        self
    }

    /// Whether the balances show, when the parent holds it.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    /// Whether the balances show first, when the wallet holds it (`true` by default).
    pub fn default_visible(mut self, visible: bool) -> Self {
        self.default_visible = visible;
        self
    }

    /// Runs `handler` with whether the balances should show, when the eye is pressed.
    pub fn on_visible_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_visible_change = Some(Rc::new(handler));
        self
    }

    /// The ISO code of the currency on the cards (`USD` by default).
    pub fn currency(mut self, currency: impl Into<SharedString>) -> Self {
        self.currency = currency.into();
        self
    }

    /// The words under the total (`Total Balance` by default).
    pub fn total_label(mut self, label: impl Into<SharedString>) -> Self {
        self.total_label = label.into();
        self
    }
}

struct WalletState {
    visible: bool,
    pressed: bool,
}

/// A piece of an outline in stage units: `Arc` is a quarter circle turning clockwise.
enum Seg {
    Move(P),
    Line(P),
    Curve(P, P, P),
    Arc(f32, P),
}

const BACK: [Seg; 8] = [
    Seg::Move((20., 112.)),
    Seg::Curve((20., 102.), (28., 96.), (38., 96.)),
    Seg::Line((302., 96.)),
    Seg::Curve((312., 96.), (320., 102.), (320., 112.)),
    Seg::Line((320., 316.)),
    Seg::Arc(66., (254., 382.)),
    Seg::Line((86., 382.)),
    Seg::Arc(66., (20., 316.)),
];

const FRONT: [Seg; 8] = [
    Seg::Move((30., 198.)),
    Seg::Curve((30., 188.), (41., 179.), (54., 179.)),
    Seg::Line((286., 179.)),
    Seg::Curve((299., 180.), (310., 188.), (310., 198.)),
    Seg::Line((310., 322.)),
    Seg::Arc(56., (254., 378.)),
    Seg::Line((86., 378.)),
    Seg::Arc(56., (30., 322.)),
];

const STITCH: [Seg; 8] = [
    Seg::Move((38., 199.)),
    Seg::Curve((38., 192.), (46., 187.), (56., 187.)),
    Seg::Line((284., 187.)),
    Seg::Curve((294., 187.), (302., 192.), (302., 199.)),
    Seg::Line((302., 322.)),
    Seg::Arc(48., (254., 370.)),
    Seg::Line((86., 370.)),
    Seg::Arc(48., (38., 322.)),
];

/// Builds `segs` (in stage units) into `builder`, `scale` times their size from `origin`, and closes them.
fn outline(mut builder: PathBuilder, origin: Point<Pixels>, scale: f32, segs: &[Seg]) -> Option<gpui::Path> {
    let at = |p: P| point(origin.x + px(p.0 * scale), origin.y + px(p.1 * scale));
    for seg in segs {
        match *seg {
            Seg::Move(p) => builder.move_to(at(p)),
            Seg::Line(p) => builder.line_to(at(p)),
            Seg::Curve(a, b, to) => builder.cubic_bezier_to(at(to), at(a), at(b)),
            Seg::Arc(r, to) => builder.arc_to(point(px(r * scale), px(r * scale)), px(0.), false, true, at(to)),
        }
    }
    builder.close();
    builder.build().ok()
}

/// Draws the eye of viewBox `0 0 34 24` fitted into `bounds` and scaled by `scale` around its middle.
fn paint_eye(window: &mut Window, bounds: gpui::Bounds<Pixels>, scale: f32, color: Hsla, slash: f32) {
    let k = (31. / 34.) * scale;
    let center = bounds.center();
    let at = |x: f32, y: f32| point(center.x + px((x - 17.) * k), center.y + px((y - 12.) * k));
    let local = |x: f32, y: f32| {
        (
            f32::from(center.x - bounds.origin.x) + (x - 17.) * k,
            f32::from(center.y - bounds.origin.y) + (y - 12.) * k,
        )
    };
    // `M1.5 12C5.5 5 10.5 1.5 17 1.5S28.5 5 32.5 12c-4 7-9 10.5-15.5 10.5S5.5 19 1.5 12Z`, its `S` and `c` written out.
    let mut builder = PathBuilder::fill();
    builder.move_to(at(1.5, 12.));
    builder.cubic_bezier_to(at(17., 1.5), at(5.5, 5.), at(10.5, 1.5));
    builder.cubic_bezier_to(at(32.5, 12.), at(23.5, 1.5), at(28.5, 5.));
    builder.cubic_bezier_to(at(17., 22.5), at(28.5, 19.), at(23.5, 22.5));
    builder.cubic_bezier_to(at(1.5, 12.), at(10.5, 22.5), at(5.5, 19.));
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
    chart::circle(
        window,
        bounds.origin,
        local(17., 12.),
        6.6 * k,
        chart::hex(0x243420),
        None,
    );
    chart::circle(window, bounds.origin, local(17., 12.), 3.6 * k, color, None);
    if slash > 0. {
        let start = local(5., 22.5);
        let end = local(motion::lerp(5., 29., slash), motion::lerp(22.5, 1.5, slash));
        chart::stroke_line(
            window,
            bounds.origin,
            &[start, end],
            5. * k,
            chart::hex(0x243420).opacity(slash),
        );
        chart::stroke_line(
            window,
            bounds.origin,
            &[start, end],
            2. * k,
            chart::hex(0x9aa890).opacity(slash),
        );
    }
}

/// `Swap`: a value and its mask, cross-faded; the one going away leaves the layout and fades on top.
fn swap(window: &mut Window, cx: &mut App, id: &ElementId, name: &str, show: bool, value: Div, mask: Div) -> Div {
    let fade = Tween::new(0.18, EASE_OUT);
    let value_o = motion::animate(
        window,
        cx,
        key(id, format!("{name}-value")),
        if show { 1. } else { 0. },
        fade,
    );
    let mask_o = motion::animate(
        window,
        cx,
        key(id, format!("{name}-mask")),
        if show { 0. } else { 1. },
        fade,
    );
    let (front, front_o, back, back_o) = if show {
        (value, value_o, mask, mask_o)
    } else {
        (mask, mask_o, value, value_o)
    };
    div()
        .relative()
        .flex()
        .child(front.opacity(front_o))
        .children((back_o > 0.).then(|| back.absolute().left_0().top_0().opacity(back_o)))
}

impl RenderOnce for WalletBalance {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page_outline = focus::chart_outline(cx);
        let id = self.id.clone();
        let default_visible = self.default_visible;
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| WalletState {
            visible: default_visible,
            pressed: false,
        });
        let size_state = Measured::new(window, cx, key(&id, "size"));
        let measured = size_state.is_measured(cx);
        let s = size_state.width(cx, STAGE_W) / STAGE_W;
        let visible = self.visible.unwrap_or(state.read(cx).visible);
        let pressed = state.read(cx).pressed;

        let list: Vec<WalletAccount> = self.accounts.into_iter().take(MAX_CARDS).collect();
        let total: f64 = list.iter().map(|a| a.balance).sum();
        let n = list.len();

        let stage = measured.then(|| {
            let cards: Vec<Div> = list
                .iter()
                .enumerate()
                .map(|(i, account)| {
                    let delay = if visible { i } else { n - 1 - i } as f32 * 0.03;
                    let transition = Transition::from(Spring::from_duration(0.5, 0.16)).delay(delay);
                    let y = motion::animate(
                        window,
                        cx,
                        key(&id, format!("card-y-{}", account.id)),
                        if visible { visible_top(i) } else { hidden_top(i) },
                        transition,
                    );
                    let k = motion::animate(
                        window,
                        cx,
                        key(&id, format!("card-k-{}", account.id)),
                        if visible { 1. } else { HIDE_SCALE },
                        transition,
                    );
                    let f = s * k;
                    let amount_style = |text: &str| {
                        tracked(text, 15. * f, 0.05)
                            .tw_tabular_nums()
                            .font_family(theme.font_mono.clone())
                            .font_weight(FontWeight::MEDIUM)
                    };
                    let amount = swap(
                        window,
                        cx,
                        &id,
                        &format!("card-{}", account.id),
                        visible,
                        amount_style(&chart::currency(account.balance, &self.currency, 0, 0)),
                        amount_style(MASK),
                    );
                    div()
                        .absolute()
                        .left(px((CARD_LEFT + CARD_W * (1. - k) / 2.) * s))
                        .top(px(y * s))
                        .w(px(CARD_W * f))
                        .h(px(CARD_H * f))
                        .overflow_hidden()
                        .rounded(px(18. * f))
                        .bg(account.background)
                        .shadow(vec![
                            shadow(0., -f, 0., 0., chart::black(0.04)),
                            shadow(0., 6. * f, 14. * f, 0., chart::black(0.1)),
                        ])
                        // Rounded too: GPUI's overflow_hidden clips to the square box, so the corners would show.
                        .child(div().absolute().inset_0().rounded(px(18. * f)).bg(linear_gradient(
                            180.,
                            linear_color_stop(chart::white(0.28), 0.),
                            linear_color_stop(chart::white(0.), 0.45),
                        )))
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(px(18. * f))
                                .border_t(px(f))
                                .border_color(chart::white(0.65)),
                        )
                        .child(
                            div()
                                .relative()
                                .flex()
                                .h(px(40. * f))
                                .items_center()
                                .justify_between()
                                .px(px(16. * f))
                                .child(
                                    div().flex().items_center().child(match &account.logo {
                                        Some(logo) => logo(f),
                                        None => div()
                                            .text_size(px(15. * f))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(chart::black(0.7))
                                            .child(account.name.clone())
                                            .into_any_element(),
                                    }),
                                )
                                .child(
                                    div()
                                        .text_color(account.amount_color.unwrap_or(chart::black(0.45)))
                                        .line_height(relative(1.5))
                                        .child(amount),
                                ),
                        )
                })
                .collect();

            let total_swap = swap(
                window,
                cx,
                &id,
                "total",
                visible,
                tracked(&chart::format_number(total, 0, 0), 28. * s, 0.1)
                    .tw_tabular_nums()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(chart::hex(0xe0e6d8)),
                tracked(MASK, 26. * s, 0.34)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(chart::hex(0xa2aa98)),
            );

            let eye_t = motion::animate(
                window,
                cx,
                key(&id, "eye"),
                if visible { 1. } else { 0. },
                Tween::new(0.28, EASE_OUT),
            );
            let eye_color = motion::mix(chart::hex(0x44593a), chart::hex(0xa4d37e), eye_t);
            let slash = 1. - eye_t;
            let press = motion::animate(
                window,
                cx,
                key(&id, "press"),
                if pressed { 0.92 } else { 1. },
                Tween::new(0.15, Easing::CubicBezier(0., 0., 0.2, 1.)),
            );

            let (down_state, up_state, out_state, click_state) =
                (state.clone(), state.clone(), state.clone(), state.clone());
            let controlled = self.visible.is_some();
            let on_change = self.on_visible_change.clone();
            let set_pressed = |state: &gpui::Entity<WalletState>, pressed: bool, cx: &mut App| {
                state.update(cx, |s, cx| {
                    if s.pressed != pressed {
                        s.pressed = pressed;
                        cx.notify();
                    }
                })
            };
            // A `<button>` with `focus-visible:ring-2 focus-visible:ring-[#a4d37e]/70`, scaled with the stage.
            let eye_focus = keyed_focus(window, cx, key(&id, "eye-focus"), true);
            let eye_visible = focus::is_focus_visible(&eye_focus, window, cx);
            let eye_ring = chart::Ring::Outside(2., chart::hex(0xa4d37e).opacity(0.7));
            let button = div()
                .id(key(&id, "eye-button"))
                .track_focus(&eye_focus)
                .absolute()
                .left(px((STAGE_W / 2. - 28.) * s))
                .top(px(306. * s))
                .size(px(56. * s))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| paint_eye(window, bounds, s * press, eye_color, slash),
                    )
                    .w(px(31. * s))
                    .h(px(22. * s)),
                )
                .children(chart::focus_outlines(
                    eye_visible,
                    px(9999.),
                    Some(eye_ring),
                    s,
                    page_outline,
                ))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| set_pressed(&down_state, true, cx))
                .on_mouse_up(MouseButton::Left, move |_, _, cx| set_pressed(&up_state, false, cx))
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| set_pressed(&out_state, false, cx))
                .on_click(move |_, window, cx| {
                    let next = !visible;
                    if !controlled {
                        click_state.update(cx, |s, cx| {
                            s.visible = next;
                            cx.notify();
                        });
                    }
                    if let Some(handler) = &on_change {
                        handler(&next, window, cx);
                    }
                });

            div()
                .absolute()
                .left_0()
                .top_0()
                .w(px(STAGE_W * s))
                .h(px(STAGE_H * s))
                .child(
                    // The pouch's drop shadow, cast by a box with its corners.
                    div()
                        .absolute()
                        .left(px(20. * s))
                        .top(px(96. * s))
                        .w(px(300. * s))
                        .h(px(286. * s))
                        .rounded_tl(px(17. * s))
                        .rounded_tr(px(17. * s))
                        .rounded_bl(px(66. * s))
                        .rounded_br(px(66. * s))
                        .shadow(vec![shadow(
                            0.,
                            22. * s,
                            26. * s,
                            0.,
                            chart::hex(0x1f3016).opacity(0.26),
                        )]),
                )
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            if let Some(path) = outline(PathBuilder::fill(), bounds.origin, s, &BACK) {
                                window.paint_path(
                                    path,
                                    linear_gradient(
                                        180.,
                                        linear_color_stop(chart::hex(0x35472b), 0.),
                                        linear_color_stop(chart::hex(0x2b3a22), 1.),
                                    ),
                                );
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
                .children(cards)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let origin = bounds.origin;
                            if let Some(path) = outline(PathBuilder::fill(), origin, s, &FRONT) {
                                window.paint_path(
                                    path,
                                    linear_gradient(
                                        180.,
                                        linear_color_stop(chart::hex(0x273921), 0.),
                                        linear_color_stop(chart::hex(0x202e1a), 1.),
                                    ),
                                );
                            }
                            if let Some(path) = outline(PathBuilder::stroke(px(s)), origin, s, &FRONT) {
                                window.paint_path(path, chart::white(0.05));
                            }
                            // `strokeDasharray="4 3.2"` with round ends half a pixel long on each side.
                            let dashes = PathBuilder::stroke(px(s)).dash_array(&[px(5. * s), px(2.2 * s)]);
                            if let Some(path) = outline(dashes, origin, s, &STITCH) {
                                window.paint_path(path, chart::hex(0xaac492).opacity(0.55));
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(191. * s))
                        .flex()
                        .flex_col()
                        .items_center()
                        .line_height(relative(1.5))
                        .child(
                            div()
                                .flex()
                                .h(px(36. * s))
                                .items_center()
                                .justify_center()
                                .child(total_swap),
                        )
                        .child(
                            div()
                                .mt(px(2. * s))
                                .text_size(px(15. * s))
                                .text_color(chart::hex(0x8c9b83))
                                // `tracking-[0.01em]`
                                .child(crate::text::TrackedText::new(self.total_label.clone(), 0.01).wrap()),
                        ),
                )
                .child(button)
        });

        let mut wallet = div()
            .relative()
            .mx_auto()
            .w_full()
            .max_w(px(400.))
            .font_family(theme.font_sans.clone())
            .child(size_state.probe())
            .children(stage);
        wallet.style().aspect_ratio = Some(STAGE_W / STAGE_H);
        wallet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_fan_out_and_tuck_in() {
        assert_eq!(visible_top(2), 112.);
        assert_eq!(hidden_top(2), 145.);
        // Hidden cards keep their top middle where it was.
        let k = HIDE_SCALE;
        let left = CARD_LEFT + CARD_W * (1. - k) / 2.;
        assert!((left + CARD_W * k / 2. - STAGE_W / 2.).abs() < 1e-4);
    }
}
