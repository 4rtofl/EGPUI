// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Ticket Booking (<https://easyui.site/components/ticket-booking>): a card to choose seats of a cinema or
//! a show on, which takes as many seats next to each other as there are tickets, and books them.
//!
//! ```no_run
//! use std::time::Duration;
//!
//! use egpui::TicketBooking;
//! use gpui::AppContext;
//!
//! # fn card() -> impl gpui::IntoElement {
//! TicketBooking::new("booking")
//!     .title("Doomsday")
//!     .subtitle("Sat 22 Nov · 20:30 · Hall 3")
//!     .on_selected_seats_change(|seats, _, _| println!("{} seats", seats.len()))
//!     // The card shows that it is booking until the task ends, and then the confirmation or an error.
//!     .on_book(|booking, _, cx| {
//!         println!("{} for {}", booking.formatted_seats, booking.formatted_total);
//!         let wait = cx.background_executor().timer(Duration::from_secs(1));
//!         cx.background_spawn(async move {
//!             wait.await;
//!             Ok(())
//!         })
//!     })
//! # }
//! ```
//!
//! # Differences from EasyUI
//!
//! - `onBook` returns a [`Task`] of a [`gpui::Result`], where EasyUI takes nothing or a `Promise`; an error is a
//!   rejected `Promise`.
//! - Pressed buttons are drawn smaller (`whileTap`), but the numbers and icons in them keep their size, except the
//!   seats' numbers. EasyUI's seats also have a CSS `transition` on `transform`, which slows framer-motion's spring;
//!   only the spring is drawn.
//! - The text of the pill over the seats is set in its size of the moment while it comes and goes, as GPUI cannot
//!   scale an element.
//! - The heading takes [`Theme::text_primary`](crate::Theme::text_primary)'s color of the card's own appearance. On
//!   easyui.site a card with `theme="light"` on a dark page has a heading as light as the card, as the page's `h3` rule
//!   colors it.
//! - [`TicketSeat::tier`] is drawn nowhere: EasyUI reads it to screen readers only.
//! - `prefers-reduced-motion` is not read. `className`, `style` and the other attributes of the `<div>` are left out.

mod seats;

use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, Div, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    IntoElement, LineCap, ParentElement, PathBuilder, PathStyle, RenderOnce, SharedString, Stateful, StrokeOptions,
    Styled, Task, Window, canvas, div, percentage, prelude::*, px, relative,
};

use crate::canvas_2d::{hex, to_point};
use crate::data::{ButtonFocus, ButtonLook, EASE_OUT, Ground, focus_ring_color};
use crate::focus::keyed_focus;
use crate::icon::{Icon, IconName};
use crate::layout::Measured;
use crate::motion::{self, Easing, Spring, Tween};
use crate::nav_layout::{key, key_n};
use crate::pointer::Pointer;
use crate::svg_path::quadratic;
use crate::tailwind::{BREAKPOINT_SM, ROSE_500, ShadowSize, TailwindText};
use crate::text::TrackedText;
use crate::theme::{ActiveTheme, Theme, shadow};
use crate::vector::{self, Affine, Linear};
use seats::{Hall, Summary};

/// Whether a [`TicketSeat`] can be chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TicketSeatStatus {
    /// It can be chosen.
    #[default]
    Available,
    /// Someone has it.
    Taken,
}

/// Whether a [`TicketBooking`] is light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TicketBookingTheme {
    /// As the app's [`Theme`].
    #[default]
    Auto,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// What a click on a seat of a [`TicketBooking`] does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TicketSelectionMode {
    /// It chooses as many seats next to each other as there are tickets.
    #[default]
    Contiguous,
    /// It chooses that seat, or lets it go.
    Individual,
}

/// A seat of a [`TicketBooking`].
#[derive(Clone, Debug, PartialEq)]
pub struct TicketSeat {
    /// Its name among the seats: "D4".
    pub id: SharedString,
    /// The label of its row: "D".
    pub row: SharedString,
    /// Its number in the row, which is also the column it is drawn in: 4.
    pub number: usize,
    /// Whether it can be chosen.
    pub status: TicketSeatStatus,
    /// What it costs, when not [`TicketBooking::price_per_seat`].
    pub price: Option<f64>,
    /// The name of its tier: "VIP".
    pub tier: Option<SharedString>,
}

impl TicketSeat {
    /// The free seat `number` of `row`, named after both.
    pub fn new(row: impl Into<SharedString>, number: usize) -> Self {
        let row = row.into();
        Self {
            id: format!("{row}{number}").into(),
            row,
            number,
            status: TicketSeatStatus::Available,
            price: None,
            tier: None,
        }
    }

    /// Its name among the seats.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Marks it as taken.
    pub fn taken(mut self) -> Self {
        self.status = TicketSeatStatus::Taken;
        self
    }

    /// What it costs.
    pub fn price(mut self, price: f64) -> Self {
        self.price = Some(price);
        self
    }

    /// The name of its tier.
    pub fn tier(mut self, tier: impl Into<SharedString>) -> Self {
        self.tier = Some(tier.into());
        self
    }
}

/// What [`TicketBooking::on_book`] gets.
#[derive(Clone, Debug, PartialEq)]
pub struct TicketBookingSummary {
    /// The seats chosen.
    pub seats: Vec<TicketSeat>,
    /// How many they are.
    pub ticket_count: usize,
    /// What they cost together.
    pub total_price: f64,
    /// The currency's symbol.
    pub currency: SharedString,
    /// The total as the card writes it: "$36.00".
    pub formatted_total: SharedString,
    /// The seats as the card writes them: "Row D · Seats 4–6".
    pub formatted_seats: SharedString,
}

/// The words of the legend under the seats of a [`TicketBooking`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicketLegendLabels {
    /// "Free".
    pub free: SharedString,
    /// "Taken".
    pub taken: SharedString,
    /// "Yours".
    pub yours: SharedString,
}

impl Default for TicketLegendLabels {
    fn default() -> Self {
        Self {
            free: "Free".into(),
            taken: "Taken".into(),
            yours: "Yours".into(),
        }
    }
}

const DEFAULT_ROWS: [&str; 8] = ["A", "B", "C", "D", "E", "F", "G", "H"];
const DEFAULT_TAKEN: [&str; 27] = [
    "A1", "A2", "A11", "B1", "B5", "B6", "C2", "C5", "D1", "D7", "D8", "D9", "E1", "E2", "E7", "E11", "E12", "F1",
    "F2", "F3", "G4", "G5", "G8", "H2", "H3", "H11", "H12",
];

type SeatsHandler = Rc<dyn Fn(&[TicketSeat], &mut Window, &mut App) + 'static>;
type CountHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;
type BookHandler = Rc<dyn Fn(&TicketBookingSummary, &mut Window, &mut App) -> Task<gpui::Result<()>> + 'static>;
type PriceFormat = Rc<dyn Fn(f64) -> String + 'static>;

/// A card to choose seats on and to book them. See the [module](self).
#[derive(IntoElement)]
pub struct TicketBooking {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    show_screen: bool,
    screen_label: SharedString,
    rows: Vec<SharedString>,
    columns: usize,
    aisle_after: Vec<usize>,
    taken_seats: Vec<SharedString>,
    seats: Vec<TicketSeat>,
    selected_seats: Option<Vec<SharedString>>,
    default_selected_seats: Vec<SharedString>,
    on_selected_seats_change: Option<SeatsHandler>,
    ticket_count: Option<usize>,
    default_ticket_count: usize,
    on_ticket_count_change: Option<CountHandler>,
    min_tickets: usize,
    max_tickets: usize,
    show_ticket_stepper: bool,
    selection_mode: TicketSelectionMode,
    price_per_seat: f64,
    currency: SharedString,
    format_price: Option<PriceFormat>,
    cta_label: SharedString,
    on_book: Option<BookHandler>,
    show_confirmation: bool,
    accent_color: Hsla,
    show_legend: bool,
    legend_labels: TicketLegendLabels,
    theme: TicketBookingTheme,
    disabled: bool,
}

impl TicketBooking {
    /// A card of eight rows of twelve seats, with three chosen.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: "Doomsday".into(),
            subtitle: "Sat 22 Nov · 20:30 · Hall 3".into(),
            show_screen: true,
            screen_label: "SCREEN".into(),
            rows: DEFAULT_ROWS.map(SharedString::from).to_vec(),
            columns: 12,
            aisle_after: vec![6],
            taken_seats: DEFAULT_TAKEN.map(SharedString::from).to_vec(),
            seats: Vec::new(),
            selected_seats: None,
            default_selected_seats: ["D4", "D5", "D6"].map(SharedString::from).to_vec(),
            on_selected_seats_change: None,
            ticket_count: None,
            default_ticket_count: 3,
            on_ticket_count_change: None,
            min_tickets: 1,
            max_tickets: 8,
            show_ticket_stepper: true,
            selection_mode: TicketSelectionMode::default(),
            price_per_seat: 12.,
            currency: "$".into(),
            format_price: None,
            cta_label: "Book seats".into(),
            on_book: None,
            show_confirmation: true,
            accent_color: hex(0x3b82f6),
            show_legend: true,
            legend_labels: TicketLegendLabels::default(),
            theme: TicketBookingTheme::default(),
            disabled: false,
        }
    }

    /// The name of the event ("Doomsday").
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The date, the time and the place under the title. Empty, the line is left out.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// Shows the curved screen in front of the seats (on by default).
    pub fn show_screen(mut self, show: bool) -> Self {
        self.show_screen = show;
        self
    }

    /// The label under the screen ("SCREEN"). Empty, it is left out.
    pub fn screen_label(mut self, label: impl Into<SharedString>) -> Self {
        self.screen_label = label.into();
        self
    }

    /// The labels of the rows, from the front to the back ("A" to "H").
    pub fn rows<L: Into<SharedString>>(mut self, rows: impl IntoIterator<Item = L>) -> Self {
        self.rows = rows.into_iter().map(Into::into).collect();
        self
    }

    /// How many seats each row has (12).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns;
        self
    }

    /// The columns an aisle comes after (6).
    pub fn aisle_after(mut self, columns: impl IntoIterator<Item = usize>) -> Self {
        self.aisle_after = columns.into_iter().collect();
        self
    }

    /// The names of the seats that are taken ("A1").
    pub fn taken_seats<L: Into<SharedString>>(mut self, seats: impl IntoIterator<Item = L>) -> Self {
        self.taken_seats = seats.into_iter().map(Into::into).collect();
        self
    }

    /// The seats themselves, in place of those [`TicketBooking::rows`], [`TicketBooking::columns`] and
    /// [`TicketBooking::taken_seats`] make.
    pub fn seats(mut self, seats: impl IntoIterator<Item = TicketSeat>) -> Self {
        self.seats = seats.into_iter().collect();
        self
    }

    /// The names of the seats chosen, kept by the parent: change them in [`TicketBooking::on_selected_seats_change`].
    pub fn selected_seats<L: Into<SharedString>>(mut self, seats: impl IntoIterator<Item = L>) -> Self {
        self.selected_seats = Some(seats.into_iter().map(Into::into).collect());
        self
    }

    /// The names of the seats chosen at first ("D4", "D5" and "D6").
    pub fn default_selected_seats<L: Into<SharedString>>(mut self, seats: impl IntoIterator<Item = L>) -> Self {
        self.default_selected_seats = seats.into_iter().map(Into::into).collect();
        self
    }

    /// Runs `handler` with the seats chosen whenever they change.
    pub fn on_selected_seats_change(
        mut self,
        handler: impl Fn(&[TicketSeat], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_seats_change = Some(Rc::new(handler));
        self
    }

    /// How many tickets there are, kept by the parent: change it in [`TicketBooking::on_ticket_count_change`].
    pub fn ticket_count(mut self, count: usize) -> Self {
        self.ticket_count = Some(count);
        self
    }

    /// How many tickets there are at first (3).
    pub fn default_ticket_count(mut self, count: usize) -> Self {
        self.default_ticket_count = count;
        self
    }

    /// Runs `handler` with the number of tickets whenever it changes.
    pub fn on_ticket_count_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_ticket_count_change = Some(Rc::new(handler));
        self
    }

    /// The fewest tickets (1).
    pub fn min_tickets(mut self, count: usize) -> Self {
        self.min_tickets = count;
        self
    }

    /// The most tickets (8).
    pub fn max_tickets(mut self, count: usize) -> Self {
        self.max_tickets = count;
        self
    }

    /// Shows the buttons that change the number of tickets (on by default).
    pub fn show_ticket_stepper(mut self, show: bool) -> Self {
        self.show_ticket_stepper = show;
        self
    }

    /// What a click on a seat does.
    pub fn selection_mode(mut self, mode: TicketSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// What a seat without a price of its own costs (12).
    pub fn price_per_seat(mut self, price: f64) -> Self {
        self.price_per_seat = price;
        self
    }

    /// The currency's symbol, put before each price ("$").
    pub fn currency(mut self, currency: impl Into<SharedString>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Writes a price, in place of the currency's symbol and two decimals.
    pub fn format_price(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_price = Some(Rc::new(format));
        self
    }

    /// The label of the button that books, before the total ("Book seats").
    pub fn cta_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cta_label = label.into();
        self
    }

    /// Runs `handler` when the button at the bottom is clicked. The card shows that it is booking until the task it
    /// returns ends, and then the confirmation, or an error to try again after.
    pub fn on_book(
        mut self,
        handler: impl Fn(&TicketBookingSummary, &mut Window, &mut App) -> Task<gpui::Result<()>> + 'static,
    ) -> Self {
        self.on_book = Some(Rc::new(handler));
        self
    }

    /// Shows the confirmation in place of the seats once they are booked (on by default).
    pub fn show_confirmation(mut self, show: bool) -> Self {
        self.show_confirmation = show;
        self
    }

    /// The color of the seats chosen, and of those under the pointer (`#3B82F6`).
    pub fn accent_color(mut self, color: impl Into<Hsla>) -> Self {
        self.accent_color = color.into();
        self
    }

    /// Shows the legend under the seats (on by default).
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// The words of the legend.
    pub fn legend_labels(mut self, labels: TicketLegendLabels) -> Self {
        self.legend_labels = labels;
        self
    }

    /// Whether the card is light or dark: as the app's [`Theme`] by default.
    pub fn theme(mut self, theme: TicketBookingTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Dims the card and disables all of it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn hall(&self) -> Hall {
        if self.seats.is_empty() {
            Hall::generate(
                &self.rows,
                self.columns,
                &self.taken_seats,
                self.price_per_seat,
                &self.aisle_after,
            )
        } else {
            Hall::of(self.seats.clone(), &self.rows, &self.aisle_after)
        }
    }

    fn money(&self, amount: f64) -> String {
        match &self.format_price {
            Some(format) => format(amount),
            None => format!("{}{amount:.2}", self.currency),
        }
    }
}

/// Which of the two things under the title is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Seats,
    Pass,
}

/// What the confirmation says.
#[derive(Clone)]
struct Pass {
    booking: TicketBookingSummary,
    reference: u32,
}

/// The pill over the seats a click would take.
#[derive(Clone, PartialEq)]
struct Tip {
    row: SharedString,
    label: SharedString,
    /// Where its middle is, from the row's left (0) to its right (1).
    at: f32,
}

/// What the card keeps between frames.
struct State {
    tickets: usize,
    selected: Vec<SharedString>,
    /// The seat the preview starts from: the last one the pointer entered, or the focused one.
    hovered: Option<SharedString>,
    focused: Option<usize>,
    booking: Option<Task<()>>,
    failed: bool,
    pass: Option<Pass>,
    /// The confirmation last shown, drawn while it leaves.
    last_pass: Option<Pass>,
    view: View,
    /// When what is drawn started to leave, or to come.
    turned: Option<Instant>,
    leaving: bool,
    /// The pills drawn: the one shown last, and those leaving.
    tips: Vec<Tip>,
}

/// `AnimatePresence mode="wait"` around the seats and the confirmation: which one to draw, how far it is shown (0 to
/// 1), and whether it is leaving. The seats leave over 0.12s and come at once (`initial={false}`); the confirmation
/// comes and leaves over 0.22s.
fn turn(state: &mut State, now: Instant) -> (View, f32, bool) {
    let target = if state.pass.is_some() { View::Pass } else { View::Seats };
    if state.view != target && !state.leaving {
        (state.leaving, state.turned) = (true, Some(now));
    } else if state.view == target && state.leaving {
        (state.leaving, state.turned) = (false, None);
    }
    let along = |view: View, since: Instant| {
        let (duration, easing) = match view {
            // framer-motion's easing for a transition with only a `duration` (measured on easyui.site).
            View::Seats => (0.12, Easing::EASE_OUT),
            View::Pass => (0.22, EASE_OUT),
        };
        let t = now.saturating_duration_since(since).as_secs_f32() / duration;
        (t < 1.).then(|| easing.apply(t))
    };
    if let (true, Some(since)) = (state.leaving, state.turned) {
        if let Some(gone) = along(state.view, since) {
            return (state.view, 1. - gone, true);
        }
        (state.view, state.leaving) = (target, false);
        state.turned = (target == View::Pass).then_some(now);
    }
    let shown = state.turned.and_then(|since| along(state.view, since));
    if shown.is_none() {
        state.turned = None;
    }
    (state.view, shown.unwrap_or(1.), false)
}

/// The colors of the card, light or dark.
#[derive(Clone, Copy)]
struct Colors {
    dark: bool,
    bg: Hsla,
    border: Hsla,
    text: Hsla,
    heading: Hsla,
    muted: Hsla,
    /// The ground of the stepper and of "Modify seats".
    shell: (Hsla, Hsla),
    /// The stepper's buttons: the ground, under the pointer, the border and the icon.
    step: (Hsla, Hsla, Hsla, Hsla),
    tip: (Hsla, Hsla),
    /// The button that books: the ground, under the pointer, and the text; and disabled.
    cta: (Hsla, Hsla, Hsla),
    cta_disabled: (Hsla, Hsla),
    pass: (Hsla, Hsla),
}

impl Colors {
    /// `forced`: the card has a theme of its own, whose muted text is a little darker.
    fn of(dark: bool, forced: bool) -> Self {
        let (black, white) = (gpui::black(), gpui::white());
        if dark {
            Self {
                dark,
                bg: hex(0x111113),
                border: white.opacity(0.08),
                text: hex(0xf4f4f5),
                heading: Theme::dark().text_primary,
                muted: hex(if forced { 0x71717a } else { 0x7a7a85 }),
                shell: (hex(0x1a1a1e), white.opacity(0.08)),
                step: (hex(0x25252a), hex(0x323238), white.opacity(0.07), hex(0xe4e4e7)),
                tip: (white, hex(0x111113)),
                cta: (hex(0xd4d4d8), hex(0xe4e4e7), hex(0x09090b)),
                cta_disabled: (hex(0x27272a), hex(0x52525b)),
                pass: (hex(0x18181c), white.opacity(0.08)),
            }
        } else {
            Self {
                dark,
                bg: white,
                border: black.opacity(0.08),
                text: hex(0x111113),
                heading: Theme::light().text_primary,
                muted: hex(0x71717a),
                shell: (hex(0xf4f4f5), black.opacity(0.07)),
                step: (white, hex(0xe4e4e7), black.opacity(0.07), hex(0x27272a)),
                tip: (hex(0x111113), white),
                cta: (hex(0x111113), hex(0x27272a), white),
                cta_disabled: (hex(0xe4e4e7), hex(0xa1a1aa)),
                pass: (hex(0xf8f8fa), black.opacity(0.07)),
            }
        }
    }
}

/// The card of one frame: its props with what they and its state come to.
struct Booking {
    props: TicketBooking,
    hall: Hall,
    state: Entity<State>,
    /// The seats chosen.
    selected: Vec<usize>,
    tickets: usize,
    min: usize,
    max: usize,
}

impl Booking {
    fn seats(&self, seats: &[usize]) -> Vec<TicketSeat> {
        seats.iter().map(|&seat| self.hall.seats[seat].clone()).collect()
    }

    /// EasyUI's `commitSeats`.
    fn select(&self, seats: &[usize], window: &mut Window, cx: &mut App) {
        let seats = self.seats(seats);
        if self.props.selected_seats.is_none() {
            let ids = seats.iter().map(|seat| seat.id.clone()).collect();
            self.state.update(cx, |state, cx| {
                state.selected = ids;
                cx.notify();
            });
        }
        if let Some(on_change) = &self.props.on_selected_seats_change {
            on_change(&seats, window, cx);
        }
    }

    fn set_tickets(&self, count: usize, window: &mut Window, cx: &mut App) {
        if self.props.ticket_count.is_none() {
            self.state.update(cx, |state, cx| {
                state.tickets = count;
                cx.notify();
            });
        }
        if let Some(on_change) = &self.props.on_ticket_count_change {
            on_change(&count, window, cx);
        }
    }

    /// EasyUI's `commitTicketCount`: the seats chosen follow the number of tickets.
    fn step_tickets(&self, count: usize, window: &mut Window, cx: &mut App) {
        let count = count.clamp(self.min, self.max);
        self.set_tickets(count, window, cx);
        let chosen = self.selected.len();
        if self.props.selection_mode != TicketSelectionMode::Contiguous || chosen == 0 {
            return;
        }
        if count < chosen {
            self.select(&self.selected[..count], window, cx);
        } else if count > chosen {
            let group = self.hall.group(self.selected[0], count);
            if !group.is_empty() {
                self.select(&group, window, cx);
            }
        }
    }

    /// EasyUI's `handleSeatClick`.
    fn click(&self, seat: usize, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, _| state.failed = false);
        if self.props.selection_mode == TicketSelectionMode::Individual {
            let mut next = self.selected.clone();
            if let Some(at) = next.iter().position(|&chosen| chosen == seat) {
                next.remove(at);
            } else {
                if next.len() >= self.max {
                    next.remove(0);
                }
                next.push(seat);
            }
            self.select(&next, window, cx);
            if next.len() >= self.min && self.props.ticket_count.is_none() {
                self.set_tickets(next.len().clamp(self.min, self.max), window, cx);
            }
            return;
        }
        let group = self.hall.group(seat, self.tickets);
        if group.is_empty() {
            return;
        }
        let same = group.len() == self.selected.len() && group.iter().all(|seat| self.selected.contains(seat));
        if same && self.tickets == 1 {
            self.select(&[], window, cx);
        } else {
            self.select(&group, window, cx);
        }
    }

    fn price(&self, seat: usize) -> f64 {
        self.hall.seats[seat].price.unwrap_or(self.props.price_per_seat)
    }

    fn total(&self) -> f64 {
        self.selected.iter().map(|&seat| self.price(seat)).sum()
    }

    /// "3 × $12.00", or "3 seats" when they do not all cost the same.
    fn breakdown(&self) -> String {
        let count = self.selected.len();
        match self.selected.first() {
            None => format!("{} × {}", self.tickets, self.props.money(self.props.price_per_seat)),
            Some(&first) => {
                let price = self.price(first);
                if self.selected.iter().all(|&seat| self.price(seat) == price) {
                    format!("{count} × {}", self.props.money(price))
                } else {
                    format!("{count} seats")
                }
            }
        }
    }

    /// EasyUI's `handleBook`.
    fn book(&self, window: &mut Window, cx: &mut App) {
        let total = self.total();
        let booking = TicketBookingSummary {
            seats: self.seats(&self.selected),
            ticket_count: self.selected.len(),
            total_price: total,
            currency: self.props.currency.clone(),
            formatted_total: self.props.money(total).into(),
            formatted_seats: self.hall.summary(&self.selected).flat.into(),
        };
        let booked = match &self.props.on_book {
            Some(on_book) => on_book(&booking, window, cx),
            None => Task::ready(Ok(())),
        };
        let pass = self.props.show_confirmation.then(|| Pass {
            reference: seats::reference(&booking.seats),
            booking,
        });
        let state = self.state.downgrade();
        let task = cx.spawn(async move |cx| {
            let booked = booked.await;
            state
                .update(cx, |state, cx| {
                    state.booking = None;
                    match booked {
                        Ok(()) => {
                            if pass.is_some() {
                                state.last_pass.clone_from(&pass);
                                state.pass = pass;
                            }
                        }
                        Err(_) => state.failed = true,
                    }
                    cx.notify();
                })
                .ok();
        });
        self.state.update(cx, |state, cx| {
            state.failed = false;
            state.booking = Some(task);
            cx.notify();
        });
    }

    /// The seats a click would take, from the seat under the pointer or the focused one.
    fn preview(&self, hovered: Option<&SharedString>) -> Vec<usize> {
        let anchor = hovered.and_then(|id| self.hall.position(id));
        match anchor.filter(|&seat| !self.props.disabled && self.hall.is_free(seat)) {
            None => Vec::new(),
            Some(seat) if self.props.selection_mode == TicketSelectionMode::Individual => vec![seat],
            Some(seat) => self.hall.group(seat, self.tickets),
        }
    }

    /// The pill over `preview`: above the middle of its seats in the first of its rows.
    fn tip(&self, preview: &[usize]) -> Option<Tip> {
        let hall = &self.hall;
        let row_of = |seat: usize| hall.rows.iter().position(|row| *row == hall.seats[seat].row);
        let row = preview.iter().map(|&seat| row_of(seat)).min()?;
        let numbers = preview
            .iter()
            .filter(|&&seat| row_of(seat) == row)
            .map(|&seat| hall.seats[seat].number);
        let place = |column: usize| column as f32 - 0.5 + hall.aisles_before(column) as f32;
        let (first, last) = (numbers.clone().min()?, numbers.max()?);
        let tracks = (hall.columns + hall.aisles.len()) as f32;
        Some(Tip {
            row: hall.rows.get(row?)?.clone(),
            label: hall.tooltip(preview).into(),
            at: ((place(first) + place(last)) / 2. / tracks).clamp(0.16, 0.84),
        })
    }
}

/// Runs `action` of the card when an element is clicked.
fn on_click(
    booking: &Rc<Booking>,
    action: impl Fn(&Booking, &mut Window, &mut App) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let booking = booking.clone();
    move |_, window, cx| action(&booking, window, cx)
}

/// A pill-shaped button `height` high that shrinks to `press_scale` while pressed, with its ground `(rest, under the
/// pointer)` moving over Tailwind's `transition-colors`.
#[allow(clippy::too_many_arguments)]
fn pill(
    id: ElementId,
    height: f32,
    press_scale: f32,
    enabled: bool,
    (rest, hovered): (Hsla, Hsla),
    border: Option<Hsla>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let pointer = Pointer::of(window, cx, &id);
    let target = if pointer.hovered { hovered } else { rest };
    let bg = motion::transition_color(window, cx, key(&id, "ground"), target, Tween::TAILWIND);
    let ring = focus_ring_color(cx.theme());
    let look = ButtonLook {
        enabled,
        radius: px(height / 2.),
        press_scale,
        press: Spring::FRAMER_SCALE.into(),
        ring: Some(ring),
        outline: false,
        shadow: ShadowSize::None,
    };
    let ground = Ground { bg, border, ring: None };
    let (button, _) = look.build(window, cx, id, |_| ground);
    button
        .h(px(height))
        .when(!enabled, |button| button.cursor_not_allowed())
}

impl RenderOnce for TicketBooking {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let hall = self.hall();
        let free = (0..hall.seats.len()).filter(|&seat| hall.is_free(seat)).count();
        let min = self.min_tickets.max(1);
        let max = self.max_tickets.min(free.max(1)).max(min);
        let is_free = |id: &SharedString| hall.position(id).filter(|&seat| hall.is_free(seat));

        let (tickets, selected) = (
            self.default_ticket_count.clamp(min, max),
            self.default_selected_seats
                .iter()
                .filter(|id| is_free(id).is_some())
                .cloned()
                .collect(),
        );
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            tickets,
            selected,
            hovered: None,
            focused: None,
            booking: None,
            failed: false,
            pass: None,
            last_pass: None,
            view: View::Seats,
            turned: None,
            leaving: false,
            tips: Vec::new(),
        });
        let now = cx.background_executor().now();
        let (view, shown, leaving) = state.update(cx, |state, _| turn(state, now));
        if shown < 1. || leaving {
            window.request_animation_frame();
        }

        let current = state.read(cx);
        let ids = self.selected_seats.as_ref().unwrap_or(&current.selected);
        let selected = ids.iter().filter_map(is_free).collect();
        let tickets = self.ticket_count.unwrap_or(current.tickets).clamp(min, max);
        let confirmed = current.pass.is_some();
        // The seats leave as they were last drawn: while they were booked.
        let pending = current.booking.is_some() || (view == View::Seats && leaving);
        let pass = current.pass.clone().or_else(|| current.last_pass.clone());

        let dark = match self.theme {
            TicketBookingTheme::Auto => cx.theme().is_dark(),
            TicketBookingTheme::Light => false,
            TicketBookingTheme::Dark => true,
        };
        let colors = Colors::of(dark, self.theme != TicketBookingTheme::Auto);
        let wide = window.viewport_size().width >= BREAKPOINT_SM;
        let booking = Rc::new(Booking {
            props: self,
            hall,
            state,
            selected,
            tickets,
            min,
            max,
        });

        let header = header(&booking, &id, pending, confirmed, wide, &colors, window, cx);
        let body = match (view, pass) {
            (View::Pass, Some(pass)) => {
                let drop = if leaving { -6. } else { 8. } * (1. - shown);
                div()
                    .relative()
                    .top(px(drop))
                    .mt_6()
                    .child(confirmation(&booking, &id, &pass, &colors, window, cx))
            }
            _ => div()
                .when(booking.props.show_screen, |body| {
                    body.child(screen(&booking.props.screen_label, &colors))
                })
                .child(seat_map(&booking, &id, pending, wide, &colors, window, cx))
                .when(booking.props.show_legend, |body| body.child(legend(&booking, &colors)))
                .child(checkout(&booking, &id, pending, wide, &colors, window, cx)),
        };

        // `transition-colors duration-200`, when the theme changes.
        let recolor = Tween::tailwind(0.2);
        let bg = motion::transition_color(window, cx, key(&id, "bg"), colors.bg, recolor);
        let border = motion::transition_color(window, cx, key(&id, "border"), colors.border, recolor);
        let shadows = if dark {
            vec![shadow(0., 24., 60., -24., gpui::black().opacity(0.9))]
        } else {
            vec![
                shadow(0., 2., 8., 0., hex(0x0f0f14).opacity(0.04)),
                shadow(0., 22., 50., -24., hex(0x0f0f14).opacity(0.16)),
            ]
        };
        div()
            .id(id)
            .relative()
            .w_full()
            .max_w(px(460.))
            .mx_auto()
            .rounded(px(26.))
            .border_1()
            .border_color(border)
            .bg(bg)
            .shadow(shadows)
            .text_color(colors.text)
            .p(px(if wide { 24. } else { 20. }))
            .when(booking.props.disabled, |card| card.opacity(0.65))
            .child(header)
            .child(body.opacity(shown.clamp(0., 1.)))
    }
}

/// The title, and the number of tickets with the buttons that change it.
#[allow(clippy::too_many_arguments)]
fn header(
    booking: &Rc<Booking>,
    id: &ElementId,
    pending: bool,
    confirmed: bool,
    wide: bool,
    colors: &Colors,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let props = &booking.props;
    let (title, subtitle) = if wide { (19., 12.5) } else { (18., 12.) };
    let stepper = (props.show_ticket_stepper && !confirmed).then(|| {
        let enabled = !props.disabled && !pending;
        let tickets = booking.tickets;
        let (rest, hovered, border, icon) = colors.step;
        let mut step = |name: &'static str, glyph: IconName, enabled: bool, to: usize| {
            pill(
                key(id, name),
                28.,
                0.92,
                enabled,
                (rest, hovered),
                Some(border),
                window,
                cx,
            )
            .w(px(28.))
            .child(
                Icon::new(glyph)
                    .size(px(14.))
                    .stroke_width(2.)
                    .color(icon)
                    .into_any_element(),
            )
            .map(|button| {
                if enabled {
                    button.on_click(on_click(booking, move |booking, window, cx| {
                        booking.step_tickets(to, window, cx)
                    }))
                } else {
                    button.opacity(0.4)
                }
            })
        };
        let fewer = step(
            "fewer",
            IconName::Minus,
            enabled && tickets > booking.min,
            tickets.saturating_sub(1),
        );
        let more = step("more", IconName::Plus, enabled && tickets < booking.max, tickets + 1);
        let label = if tickets == 1 { "ticket" } else { "tickets" };
        let (size, line) = if wide { (13., 13. * 4. / 3.) } else { (12., 16.) };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1p5()
            .p_1()
            .rounded_full()
            .border_1()
            .border_color(colors.shell.1)
            .bg(colors.shell.0)
            .child(fewer)
            .child(
                div()
                    .min_w(px(68.))
                    .flex()
                    .justify_center()
                    .tw_text(size, line)
                    .font_weight(FontWeight::MEDIUM)
                    .tw_tabular_nums()
                    .child(format!("{tickets} {label}")),
            )
            .child(more)
    });
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .tw_text(title, title * 1.375)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.heading)
                        .child(TrackedText::new(props.title.clone(), -0.025).truncate()),
                )
                .when(!props.subtitle.is_empty(), |header| {
                    header.child(
                        div()
                            .mt_0p5()
                            .tw_text(subtitle, subtitle * 4. / 3.)
                            .text_color(colors.muted)
                            .truncate()
                            .child(props.subtitle.clone()),
                    )
                }),
        )
        .children(stepper)
}

/// The curved screen in front of the seats, and its label.
fn screen(label: &SharedString, colors: &Colors) -> impl IntoElement + use<> {
    let (ink, glow, line) = if colors.dark {
        (gpui::white(), 0.1, 0.48)
    } else {
        (hex(0x111113), 0.07, 0.28)
    };
    let arc = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            // `viewBox="0 0 320 22"`, fitted in the middle.
            let (width, height) = vector::size_of(bounds);
            let scale = (width / 320.).min(height / 22.);
            let (left, top) = vector::origin_of(bounds);
            let place = Affine::scale(scale, scale).then(Affine::translate(
                left + (width - 320. * scale) / 2.,
                top + (height - 22. * scale) / 2.,
            ));
            let curve = |from, control, to| std::iter::once(from).chain(quadratic(from, control, to, 32));
            let front: Vec<_> = curve((10., 14.), (160., 2.), (310., 14.)).collect();
            let mut light = front.clone();
            light.extend(curve((296., 22.), (160., 12.), (24., 22.)));
            let stops = [(0., ink.opacity(glow)), (1., ink.opacity(0.))];
            let fade = Linear {
                from: (0., 8.),
                to: (0., 22.),
                stops: &stops,
            };
            vector::fill_linear(window, &light, fade, &place, 1.);
            // One path, as the ends of a translucent line drawn over it would show.
            let width = 2. * scale;
            let mut path = PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: width,
                line_cap: LineCap::Round,
                ..Default::default()
            }));
            let points: Vec<_> = place.apply_all(&front).into_iter().map(to_point).collect();
            path.add_polygon(&points, false);
            if let Ok(path) = path.build() {
                window.paint_path(path, ink.opacity(line));
            }
        },
    );
    div()
        .mt_5()
        .flex()
        .flex_col()
        .items_center()
        .child(arc.h_5().w(relative(0.84)))
        .when(!label.is_empty(), |screen| {
            screen.child(
                div()
                    .mt_0p5()
                    .tw_text(9.5, 14.25)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.muted)
                    .child(TrackedText::new(label.to_uppercase(), 0.22)),
            )
        })
}

/// The rows of seats, with the pill over those a click would take.
fn seat_map(
    booking: &Rc<Booking>,
    id: &ElementId,
    pending: bool,
    wide: bool,
    colors: &Colors,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let (hall, state) = (&booking.hall, &booking.state);
    let enabled = |seat: usize| !booking.props.disabled && !pending && hall.is_free(seat);
    let focus: Vec<FocusHandle> = (0..hall.seats.len())
        .map(|seat| keyed_focus(window, cx, key_n(id, "seat-focus", seat), enabled(seat)))
        .collect();
    let focused = focus.iter().position(|focus| focus.is_focused(window));
    let hovered = state.update(cx, |state, _| {
        if state.focused != focused {
            state.focused = focused;
            state.hovered = focused.map(|seat| hall.seats[seat].id.clone());
        }
        state.hovered.clone()
    });
    let preview = booking.preview(hovered.as_ref());
    let tips = tips(booking, id, &preview, window, cx);

    let gap = if wide { 5. } else { 4. };
    let measured = Measured::new(window, cx, key(id, "seats-width"));
    let (columns, aisles) = (hall.columns as f32, hall.aisles.len() as f32);
    let room = measured.width(cx, 410.) - 2. * 16. - 14. * aisles - gap * (columns + aisles + 1.);
    let cell = (room / columns).max(0.);

    let mut rows = Vec::new();
    for (index, row) in hall.rows.iter().enumerate() {
        let label = || {
            div()
                .w(px(16.))
                .flex_none()
                .flex()
                .justify_center()
                .tw_text(10., 15.)
                .font_weight(FontWeight::MEDIUM)
                .text_color(colors.muted)
                .child(row.clone())
        };
        let mut cells: Vec<AnyElement> = Vec::new();
        for column in 1..=hall.columns {
            let seat = (0..hall.seats.len())
                .rev()
                .find(|&seat| hall.seats[seat].row == *row && hall.seats[seat].number == column);
            cells.push(match seat {
                None => div().size(px(cell)).flex_none().into_any_element(),
                Some(seat) => {
                    let mark = Mark {
                        taken: !hall.is_free(seat),
                        selected: booking.selected.contains(&seat),
                        preview: preview.contains(&seat),
                        enabled: enabled(seat),
                    };
                    let (id, focus) = (key_n(id, "seat", seat), focus[seat].clone());
                    seat_cell(booking, id, focus, seat, mark, (cell, wide), colors, window, cx).into_any_element()
                }
            });
            if hall.aisles.contains(&column) {
                cells.push(div().w(px(14.)).flex_none().into_any_element());
            }
        }
        let over = tips.iter().filter(|(tip, _)| tip.row == *row);
        rows.push(
            div()
                .id(key_n(id, "row", index))
                .relative()
                .flex()
                .items_center()
                .gap(px(gap))
                .child(label())
                .children(cells)
                .child(label())
                .children(over.map(|(tip, drawn)| pill_over(tip, *drawn, colors))),
        );
    }
    let left = state.clone();
    div()
        .id(key(id, "seats"))
        .relative()
        .mt_4()
        .flex()
        .flex_col()
        .gap_2()
        .on_hover(move |over, _, cx| {
            if !over {
                left.update(cx, |state, cx| {
                    state.hovered = None;
                    cx.notify();
                });
            }
        })
        .children(rows)
        .child(measured.probe())
}

/// How far a pill is shown (0 to 1), and whether it is leaving.
type Drawn = (f32, bool);

/// The pills to draw: the one over `preview`, and those that are leaving.
fn tips(booking: &Booking, id: &ElementId, preview: &[usize], window: &mut Window, cx: &mut App) -> Vec<(Tip, Drawn)> {
    let wanted = booking.tip(preview);
    let mut drawn = booking.state.update(cx, |state, _| std::mem::take(&mut state.tips));
    if let Some(tip) = &wanted {
        drawn.retain(|other| other.label != tip.label);
        drawn.push(tip.clone());
    }
    let mut shown = Vec::new();
    for tip in drawn {
        let here = wanted.as_ref() == Some(&tip);
        let motion_key = ElementId::NamedChild(std::sync::Arc::new(key(id, "tip")), tip.label.clone());
        if let Some(along) = motion::presence(window, cx, motion_key, here, Tween::new(0.14, EASE_OUT)) {
            shown.push((tip, (along, !here)));
        }
    }
    let kept = shown.iter().map(|(tip, _)| tip.clone()).collect();
    booking.state.update(cx, |state, _| state.tips = kept);
    shown
}

/// The pill of `tip` over its row, 8px above it.
fn pill_over(tip: &Tip, (shown, leaving): Drawn, colors: &Colors) -> impl IntoElement + use<> {
    // Wide enough for any label, to center the pill on its place.
    const ROOM: f32 = 400.;
    let (drop, scale) = if leaving {
        (2. * (1. - shown), motion::lerp(0.96, 1., shown))
    } else {
        (4. * (1. - shown), motion::lerp(0.94, 1., shown))
    };
    let shade = if colors.dark {
        shadow(0., 8., 20., 0., gpui::black().opacity(0.5))
    } else {
        shadow(0., 8., 20., 0., hex(0x0f0f14).opacity(0.22))
    };
    div()
        .absolute()
        .left(relative(tip.at))
        .ml(px(-ROOM / 2.))
        .w(px(ROOM))
        .bottom(relative(1.))
        .mb(px(8. - drop))
        .h(px(24.5))
        .flex()
        .items_center()
        .justify_center()
        .opacity(shown.clamp(0., 1.))
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .rounded_full()
                .px(px(12. * scale))
                .py(px(4. * scale))
                .bg(colors.tip.0)
                .shadow(vec![shade])
                .tw_text(11. * scale, 16.5 * scale)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.tip.1)
                .child(TrackedText::new(tip.label.clone(), -0.025)),
        )
}

/// What a seat is at the moment.
#[derive(Clone, Copy)]
struct Mark {
    taken: bool,
    selected: bool,
    /// A click would take it.
    preview: bool,
    enabled: bool,
}

/// A seat, `cell` px wide and up to 28px high, and the line under it.
#[allow(clippy::too_many_arguments)]
fn seat_cell(
    booking: &Rc<Booking>,
    id: ElementId,
    focus: FocusHandle,
    seat: usize,
    mark: Mark,
    (cell, wide): (f32, bool),
    colors: &Colors,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let accent = booking.props.accent_color;
    let (dark, black, white) = (colors.dark, gpui::black(), gpui::white());
    let pointer = Pointer::of(window, cx, &id);
    let (bg, border, text, base) = if mark.taken {
        let ground = hex(if dark { 0x27272c } else { 0xe4e4e7 });
        let base = hex(if dark { 0x27272c } else { 0xd4d4d8 });
        (ground, ground, white.opacity(0.), base)
    } else if mark.selected {
        (accent, accent, white, accent.alpha(0.72))
    } else if mark.preview {
        let (tint, text) = if dark { (0.2, white) } else { (0.14, accent) };
        (accent.alpha(tint), accent, text, accent)
    } else if dark {
        let border = if pointer.hovered { 0.4 } else { 0.17 };
        (
            white.opacity(0.),
            white.opacity(border),
            white.opacity(0.),
            white.opacity(0.16),
        )
    } else {
        let border = if pointer.hovered { 0.4 } else { 0.18 };
        let base = hex(0x111113).opacity(0.18);
        (white, black.opacity(border), black.opacity(0.), base)
    };
    // `transition-[background-color,border-color,color,transform] duration-150`.
    let mut moving =
        |name: &str, color: Hsla| motion::transition_color(window, cx, key(&id, name), color, Tween::TAILWIND);
    let (bg, border, text, base) = (
        moving("bg", bg),
        moving("border", border),
        moving("text", text),
        moving("base", base),
    );
    let ring = if cx.theme().is_dark() {
        white.opacity(0.6)
    } else {
        hex(crate::tailwind::NEUTRAL_400).opacity(0.8)
    };
    let look = ButtonLook {
        enabled: mark.enabled,
        radius: px(if wide { 6. } else { 5. }),
        press_scale: 0.9,
        press: Spring::FRAMER_SCALE.into(),
        ring: Some(ring),
        outline: false,
        shadow: ShadowSize::None,
    };
    let ground = Ground {
        bg,
        border: Some(border),
        ring: None,
    };
    let (button, _, scale) = look.build_focused(window, cx, id, ButtonFocus::Handle(focus), |_| ground);
    let size = if wide { 11. } else { 10. } * scale;
    let name = booking.hall.seats[seat].id.clone();
    let state = booking.state.clone();
    let button = button
        .size(px(cell.min(28.)))
        .tw_text(size, size * 1.5)
        .font_weight(FontWeight::SEMIBOLD)
        .tw_tabular_nums()
        .text_color(text)
        .when(mark.selected || mark.preview, |button| {
            button.child(div().relative().child(booking.hall.seats[seat].number.to_string()))
        })
        .map(|button| {
            if !mark.enabled {
                return button.cursor_not_allowed();
            }
            button
                .on_mouse_move(move |_, _, cx| {
                    state.update(cx, |state, cx| {
                        if state.hovered.as_ref() != Some(&name) {
                            state.hovered = Some(name.clone());
                            cx.notify();
                        }
                    })
                })
                .on_click(on_click(booking, move |booking, window, cx| {
                    booking.click(seat, window, cx)
                }))
        });
    div()
        .w(px(cell))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.5))
        .child(button)
        .child(div().h(px(2.)).w(relative(0.72)).rounded_full().bg(base))
}

/// "Free", "Taken" and "Yours", each with the look of such a seat.
fn legend(booking: &Booking, colors: &Colors) -> impl IntoElement + use<> {
    let labels = &booking.props.legend_labels;
    let entry = |label: &SharedString, look: fn(Div, &Colors) -> Div, accent: Option<Hsla>| {
        let swatch = look(div().size_3().flex_none().rounded(px(3.5)), colors);
        div()
            .flex()
            .items_center()
            .gap_1p5()
            .child(swatch.when_some(accent, |swatch, accent| swatch.bg(accent)))
            .child(label.clone())
    };
    let free = |swatch: Div, colors: &Colors| {
        if colors.dark {
            swatch.border_1().border_color(gpui::white().opacity(0.25))
        } else {
            swatch
                .border_1()
                .border_color(gpui::black().opacity(0.25))
                .bg(gpui::white())
        }
    };
    let taken = |swatch: Div, colors: &Colors| swatch.bg(hex(if colors.dark { 0x27272c } else { 0xe4e4e7 }));
    div()
        .mt_5()
        .flex()
        .items_center()
        .justify_center()
        .gap_5()
        .tw_text(11.5, 17.25)
        .text_color(colors.muted)
        .child(entry(&labels.free, free, None))
        .child(entry(&labels.taken, taken, None))
        .child(entry(
            &labels.yours,
            |swatch, _| swatch,
            Some(booking.props.accent_color),
        ))
}

/// The seats chosen, what they cost, and the button that books them.
fn checkout(
    booking: &Rc<Booking>,
    id: &ElementId,
    pending: bool,
    wide: bool,
    colors: &Colors,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let props = &booking.props;
    let Summary { primary, secondary, .. } = booking.hall.summary(&booking.selected);
    let none = booking.selected.is_empty();
    let enabled = !props.disabled && !pending && !none;
    let (ground, text) = if enabled {
        ((colors.cta.0, colors.cta.1), colors.cta.2)
    } else {
        ((colors.cta_disabled.0, colors.cta_disabled.0), colors.cta_disabled.1)
    };
    let text = motion::transition_color(window, cx, key(id, "book-text"), text, Tween::TAILWIND);
    let height = if wide { 48. } else { 44. };
    let button = pill(key(id, "book"), height, 0.985, enabled, ground, None, window, cx)
        .w_full()
        .gap_2()
        .tw_text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(text)
        .map(|button| {
            if pending {
                let spinner = Icon::new(IconName::LoaderCircle)
                    .size(px(16.))
                    .color(text)
                    .with_animation(
                        key(id, "spinner"),
                        Animation::new(Duration::from_secs(1)).repeat(),
                        |icon, turn| icon.rotate(percentage(turn)),
                    );
                button
                    .child(div().relative().child(spinner))
                    .child(div().relative().child("Booking…"))
            } else if none {
                let seats = if booking.tickets == 1 { "seat" } else { "seats" };
                button.child(div().relative().child(format!("Select {} {seats}", booking.tickets)))
            } else {
                let total = props.money(booking.total());
                button.child(
                    div()
                        .relative()
                        .tw_tabular_nums()
                        .child(format!("{} · {total}", props.cta_label)),
                )
            }
        })
        .when(enabled, |button| button.on_click(on_click(booking, Booking::book)));
    let (size, line) = if wide { (13., 13. * 4. / 3.) } else { (12., 16.) };
    div()
        .mt_4()
        .pt_4()
        .border_t_1()
        .border_color(colors.border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .tw_text(size, line)
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .child(div().flex_none().font_weight(FontWeight::SEMIBOLD).child(primary))
                        .when(!secondary.is_empty(), |line| {
                            line.child(
                                div()
                                    .ml_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(colors.muted)
                                    .child(secondary),
                            )
                        }),
                )
                .child(
                    div()
                        .flex_none()
                        .font_weight(FontWeight::MEDIUM)
                        .tw_tabular_nums()
                        .text_color(colors.muted)
                        .child(booking.breakdown()),
                ),
        )
        .when(booking.state.read(cx).failed, |checkout| {
            checkout.child(
                div()
                    .mt_2()
                    .tw_text_xs()
                    .text_color(hex(ROSE_500))
                    .child("Could not complete booking. Please try again."),
            )
        })
        .child(div().mt_3p5().child(button))
}

/// What is shown in place of the seats once they are booked.
fn confirmation(
    booking: &Rc<Booking>,
    id: &ElementId,
    pass: &Pass,
    colors: &Colors,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let Pass {
        booking: booked,
        reference,
    } = pass;
    let caption = |text: String| {
        div()
            .tw_text(10., 10. * 4. / 3.)
            .text_color(colors.muted)
            .child(TrackedText::new(text.to_uppercase(), 0.05))
    };
    let modify = pill(
        key(id, "modify"),
        44.,
        1.,
        true,
        (colors.shell.0, colors.shell.0),
        Some(colors.shell.1),
        window,
        cx,
    )
    .w_full()
    .gap_2()
    .tw_text_sm()
    .font_weight(FontWeight::MEDIUM)
    .child(
        Icon::new(IconName::RotateCcw)
            .size(px(14.))
            .color(colors.text)
            .into_any_element(),
    )
    .child(div().relative().child("Modify seats"))
    .on_click(on_click(booking, |booking, _, cx| {
        booking.state.update(cx, |state, cx| {
            state.pass = None;
            cx.notify();
        })
    }));
    div()
        .child(
            div()
                .rounded(cx.theme().rounded_2xl())
                .border_1()
                .border_color(colors.pass.1)
                .bg(colors.pass.0)
                .p_5()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .child(
                                    div()
                                        .size_8()
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_full()
                                        .bg(booking.props.accent_color)
                                        .child(
                                            Icon::new(IconName::Check)
                                                .size(px(16.))
                                                .stroke_width(2.4)
                                                .color(gpui::white()),
                                        ),
                                )
                                .child(
                                    div()
                                        .child(
                                            div()
                                                .tw_text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child("Seats confirmed"),
                                        )
                                        .child(
                                            div()
                                                .tw_text(11., 16.5)
                                                .tw_tabular_nums()
                                                .text_color(colors.muted)
                                                .child(format!("Ref TKT-{reference}")),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .tw_text_base()
                                .font_weight(FontWeight::SEMIBOLD)
                                .tw_tabular_nums()
                                .child(booked.formatted_total.clone()),
                        ),
                )
                .child(div().my_4().border_t_1().border_dashed().border_color(colors.border))
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .tw_text_xs()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(caption(format!("Seats ({})", booked.ticket_count)))
                                .child(
                                    div()
                                        .mt_0p5()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(booked.formatted_seats.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .items_end()
                                .child(caption("Show".into()))
                                .child(
                                    div()
                                        .mt_0p5()
                                        .max_w_full()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(booking.props.title.clone()),
                                ),
                        ),
                ),
        )
        .child(div().mt_4().child(modify))
}
