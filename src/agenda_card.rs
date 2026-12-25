// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Agenda Card (<https://easyui.site/components/agenda-card>): a small card of a day, with its date on a
//! glowing tile and its next events, which opens in place to all the events, to one of them, or to a form that adds
//! one.
//!
//! ```no_run
//! use egpui::{AgendaCard, AgendaEvent};
//! use gpui::{App, AppContext, Entity, Window};
//!
//! # fn card(window: &mut Window, cx: &mut App) -> Entity<AgendaCard> {
//! cx.new(|cx| {
//!     AgendaCard::new("agenda", window, cx)
//!         .date_label("Oct 30")
//!         .weekday_label("Thursday")
//!         .default_events([
//!             AgendaEvent::new("stand-up", "Stand-up", "10:00", "10:15").location("Studio Room B"),
//!             AgendaEvent::new("review", "Review", "15:00", "15:45"),
//!         ])
//!         .on_add_event(|event, _, _| println!("{} at {}", event.title, event.start_time))
//! })
//! # }
//! ```
//!
//! # Differences from EasyUI
//!
//! - It is an entity, as its form has text fields. [`AgendaCard::events`] gives it events that only its owner changes,
//!   with [`AgendaCard::set_events`].
//! - The two `<input type="time">` are text fields of `HH:MM` in 24 hours. ↑ and ↓ step the hours or the minutes the
//!   cursor is at, as Chrome's field does, but the clock opens no list of times. A text that is no time counts as no
//!   time, which Chrome's field does not let in.
//! - While the view of the date comes and goes, its boxes are drawn at 98.5% of their size, but the text and the plus
//!   button in them keep theirs. So does the text on the date's tile while it is pressed.
//! - The card is plain white in the light appearance, where EasyUI's is 95% white over a blur of what is behind it
//!   (`bg-white/95 backdrop-blur-xl`): GPUI's shadows also fill the inside of the box, and would show through.
//! - The `dark:` colors of "Remove", "Add" and the ring of the chosen color follow [`AgendaCard::theme`]; EasyUI's
//!   follow the page, so a card with `theme="light"` on a dark page has a white "Add".
//! - `prefers-reduced-motion` is not read. `className`, `style` and the other attributes of the `<div>` are left out.

use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, App, BoxShadow, Context, Corners, Div, ElementId, Entity, EntityInputHandler, FocusHandle, FontWeight,
    Hsla, IntoElement, MouseButton, ParentElement, Render, RenderImage, Rgba, ScrollHandle, SharedString, Stateful,
    Styled, Subscription, Window, canvas, div, point, prelude::*, px, relative,
};

use crate::canvas_2d::{bmp, bmp_image, hex, random_base36, rounded_rect};
use crate::data::{ButtonFocus, ButtonLook, EASE_OUT, Ground, focus_ring_color};
use crate::focus::{self, is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Transition, Tween};
use crate::nav_layout::{key, key_n, on_window_key, presence_wait_from};
use crate::path_icon::PathIcon;
use crate::pointer::Pointer;
use crate::pressable::scaled;
use crate::scrollbar::{self, Scrollbar};
use crate::tailwind::{
    BLUE_400, BREAKPOINT_SM, EMERALD_500, NEUTRAL_200, NEUTRAL_400, NEUTRAL_500, NEUTRAL_800, ROSE_400, ROSE_500,
    ROSE_600, ShadowSize, TailwindText,
};
use crate::text::TrackedText;
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::{ActiveTheme, Theme, shadow};
use crate::vector::{self, Affine, Linear};

/// Whether an [`AgendaCard`] is light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AgendaCardTheme {
    /// As the app's [`Theme`].
    #[default]
    Auto,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// An event of an [`AgendaCard`].
#[derive(Clone, Debug, PartialEq)]
pub struct AgendaEvent {
    /// Its name among the events.
    pub id: SharedString,
    /// What it is.
    pub title: SharedString,
    /// When it starts: "10:00". The events are sorted by it as text.
    pub start_time: SharedString,
    /// When it ends: "10:30".
    pub end_time: SharedString,
    /// The color of its bar. Without one, it takes one of six by its place in the list.
    pub color: Option<Hsla>,
    /// Where it is.
    pub location: Option<SharedString>,
    /// What to know about it. Without any, the card writes the day it is on.
    pub notes: Option<SharedString>,
    /// Whether it is done.
    pub completed: bool,
}

impl AgendaEvent {
    /// The event `title` from `start_time` to `end_time` ("10:00").
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        start_time: impl Into<SharedString>,
        end_time: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            start_time: start_time.into(),
            end_time: end_time.into(),
            color: None,
            location: None,
            notes: None,
            completed: false,
        }
    }

    /// The color of its bar.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Where it is.
    pub fn location(mut self, location: impl Into<SharedString>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// What to know about it.
    pub fn notes(mut self, notes: impl Into<SharedString>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Whether it is done.
    pub fn completed(mut self, completed: bool) -> Self {
        self.completed = completed;
        self
    }
}

/// The six events an [`AgendaCard`] starts with.
pub fn default_agenda_events() -> Vec<AgendaEvent> {
    vec![
        AgendaEvent::new("daily-meeting", "Daily Meeting", "10:00", "10:30")
            .color(hex(0x2f6bff))
            .location("Studio Room B")
            .notes("Sync on sprint priorities, design QA, and release blockers."),
        AgendaEvent::new("focus-time", "Focus Time", "11:00", "13:00")
            .color(hex(0x9333ea))
            .notes("Deep work block for shipping component polish."),
        AgendaEvent::new("ui-demo", "UI Demo", "13:30", "14:00")
            .color(hex(0x06b6d4))
            .location("Main Call")
            .notes("Walk through the latest interactions with the product team."),
        AgendaEvent::new("design-review", "Design Review", "15:00", "15:45")
            .color(hex(0x10b981))
            .location("Figma Live")
            .notes("Review mobile spacing and light/dark contrast tokens."),
        AgendaEvent::new("api-handoff", "API Handoff", "16:15", "16:45")
            .color(hex(0xf59e0b))
            .location("Engineering Sync"),
        AgendaEvent::new("wrap-up", "Weekly Wrap-up", "17:30", "18:00").color(hex(0xf43f5e)),
    ]
}

/// lucide's `map-pin`, which [`IconName`] does not have.
const MAP_PIN: [&str; 2] = [
    "M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0",
    "M15 10a3 3 0 1 1-6 0a3 3 0 1 1 6 0",
];

const SWATCHES: [u32; 6] = [0x3b82f6, 0x9333ea, 0x06b6d4, 0x10b981, 0xf59e0b, 0xf43f5e];

/// The color of the bar of `event`, the `index`th of a list.
fn bar_color(event: &AgendaEvent, index: usize) -> Hsla {
    event.color.unwrap_or_else(|| hex(SWATCHES[index % SWATCHES.len()]))
}

fn sort_by_start(events: &mut [AgendaEvent]) {
    events.sort_by(|a, b| a.start_time.cmp(&b.start_time));
}

/// The events the card shows next to the date: the first `count` that are not done, or, when all are done, of all.
fn upcoming(events: &[AgendaEvent], count: usize) -> Vec<AgendaEvent> {
    let pending = events.iter().filter(|event| !event.completed);
    let all_done = pending.clone().next().is_none();
    let pool: Vec<&AgendaEvent> = if all_done {
        events.iter().collect()
    } else {
        pending.collect()
    };
    pool.into_iter().take(count.max(1)).cloned().collect()
}

/// The minutes from midnight that "9:05", "09:05" or "0905" stands for.
fn parse_time(text: &str) -> Option<u32> {
    let text = text.trim();
    let (hours, minutes) = match text.split_once(':') {
        Some(parts) => parts,
        None if text.is_ascii() && matches!(text.len(), 3 | 4) => text.split_at(text.len() - 2),
        None => return None,
    };
    let number = |digits: &str| {
        let digits_only = matches!(digits.len(), 1 | 2) && digits.bytes().all(|byte| byte.is_ascii_digit());
        digits_only.then(|| digits.parse::<u32>().ok()).flatten()
    };
    let (hours, minutes) = (number(hours)?, number(minutes)?);
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

fn format_time(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// One step `up` or down of the hours (`hours`) or the minutes of a time: each goes round by itself, as in Chrome's
/// time field.
fn step_time(time: u32, hours: bool, up: bool) -> u32 {
    let (hour, minute) = (time / 60, time % 60);
    let step = |value: u32, count: u32| (value + if up { 1 } else { count - 1 }) % count;
    if hours {
        step(hour, 24) * 60 + minute
    } else {
        hour * 60 + step(minute, 60)
    }
}

/// The three colors of the light at the bottom of the date's tile, from its middle out: EasyUI's `horizon`, `deep` and
/// `top`.
fn glow_colors(glow: Hsla) -> [Hsla; 3] {
    let glow: Rgba = glow.into();
    let channels = [glow.r, glow.g, glow.b].map(|channel| (channel * 255.).round());
    [
        ([219., 234., 254.], 0.14),
        ([10., 14., 22.], 0.62),
        ([8., 10., 14.], 0.92),
    ]
    .map(|(to, t): ([f32; 3], f32)| {
        let mixed = |i: usize| (channels[i] + (to[i] - channels[i]) * t).round() as u32;
        hex(mixed(0) << 16 | mixed(1) << 8 | mixed(2))
    })
}

/// How many pixels wide and high the picture of the light on the date's tile is: more than the tile has on a Retina
/// screen, as a picture that is stretched takes in what lies around it in GPUI's atlas at its edges.
const LIGHT: usize = 400;

/// The tile's `radial-gradient(120% 72% at 50% 105%, horizon 0%, deep 48%, top 88%)` as a BMP. It is the same picture
/// at every size of the tile, as its measures are all parts of it. EasyUI has a linear gradient under it, which it
/// covers.
fn light_bitmap(glow: Hsla) -> Vec<u8> {
    let [horizon, deep, top] = glow_colors(glow).map(Rgba::from);
    let mut bytes = Vec::new();
    let pixels = bmp(&mut bytes, LIGHT, LIGHT);
    let at = |i: usize| (i as f32 + 0.5) / LIGHT as f32;
    for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (at(i % LIGHT), at(i / LIGHT));
        let t = ((x - 0.5) / 1.2).hypot((y - 1.05) / 0.72);
        let (from, to, along) = if t < 0.48 {
            (horizon, deep, t / 0.48)
        } else {
            (deep, top, ((t - 0.48) / 0.4).min(1.))
        };
        let channel = |from: f32, to: f32| (motion::lerp(from, to, along) * 255.).round() as u8;
        pixel.copy_from_slice(&[channel(from.b, to.b), channel(from.g, to.g), channel(from.r, to.r), 255]);
    }
    bytes
}

type EventsHandler = Rc<dyn Fn(&[AgendaEvent], &mut Window, &mut App) + 'static>;
type EventHandler = Rc<dyn Fn(&AgendaEvent, &mut Window, &mut App) + 'static>;
type IdHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type ToggleHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App) + 'static>;
type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// What the card is open to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    /// The date and the next events.
    Widget,
    /// All the events.
    All,
    /// The form that adds one.
    Add,
    /// One of them.
    Detail,
}

/// A card of a day's events. See the [module](self).
pub struct AgendaCard {
    id: ElementId,
    date_label: SharedString,
    weekday_label: SharedString,
    upcoming_label: SharedString,
    event_count_label: Option<SharedString>,
    controlled: Option<Vec<AgendaEvent>>,
    internal: Vec<AgendaEvent>,
    on_events_change: Option<EventsHandler>,
    on_add_event: Option<EventHandler>,
    on_delete_event: Option<IdHandler>,
    on_toggle_complete: Option<ToggleHandler>,
    on_event_click: Option<EventHandler>,
    on_add_click: Option<Handler>,
    max_visible_events: usize,
    glow_color: Hsla,
    /// The picture of the light on the date's tile, and the color it has.
    light: Option<(Hsla, Arc<RenderImage>)>,
    show_add_button: bool,
    allow_delete: bool,
    theme: AgendaCardTheme,
    view: View,
    selected: Option<SharedString>,
    /// The event last drawn by [`View::Detail`], which goes on being drawn while the view leaves.
    detailed: Option<AgendaEvent>,
    /// The view last drawn.
    drawn: Option<View>,
    title: Entity<TextInput>,
    start: Entity<TextInput>,
    end: Entity<TextInput>,
    /// The color chosen in the form, one of [`SWATCHES`].
    swatch: usize,
    error: Option<&'static str>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl AgendaCard {
    /// A card of Thursday, Oct 30, with six events.
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let title = cx.new(|cx| TextInput::new(window, cx).placeholder("Event title (e.g. Coffee Chat)"));
        let time = |time: &str, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| TextInput::new(window, cx).default_value(time).max_length(5))
        };
        let (start, end) = (time("14:30", window, cx), time("15:00", window, cx));
        let mut subscriptions = vec![
            cx.subscribe_in(&title, window, |this, _, event, window, cx| match event {
                TextInputEvent::Change => {
                    this.error = None;
                    cx.notify();
                }
                TextInputEvent::Enter => this.add_event(window, cx),
                _ => {}
            }),
        ];
        for field in [&start, &end] {
            subscriptions.push(
                cx.subscribe_in(field, window, |this, field, event, window, cx| match event {
                    TextInputEvent::Enter => this.add_event(window, cx),
                    TextInputEvent::Up => step_field(field, true, window, cx),
                    TextInputEvent::Down => step_field(field, false, window, cx),
                    TextInputEvent::Blur => field.update(cx, |field, cx| {
                        if let Some(time) = parse_time(field.value()).map(format_time)
                            && field.value() != time
                        {
                            field.set_value(time, cx);
                        }
                    }),
                    _ => {}
                }),
            );
        }
        subscriptions.push(cx.on_release(|this, cx| {
            if let Some((_, light)) = this.light.take() {
                cx.drop_image(light, None);
            }
        }));
        Self {
            id: id.into(),
            date_label: "Oct 30".into(),
            weekday_label: "Thursday".into(),
            upcoming_label: "UPCOMING".into(),
            event_count_label: None,
            controlled: None,
            internal: default_agenda_events(),
            on_events_change: None,
            on_add_event: None,
            on_delete_event: None,
            on_toggle_complete: None,
            on_event_click: None,
            on_add_click: None,
            max_visible_events: 3,
            glow_color: hex(0x2563eb),
            light: None,
            show_add_button: true,
            allow_delete: true,
            theme: AgendaCardTheme::default(),
            view: View::Widget,
            selected: None,
            detailed: None,
            drawn: None,
            title,
            start,
            end,
            swatch: 0,
            error: None,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// The date, large at the top of the tile ("Oct 30").
    pub fn date_label(mut self, label: impl Into<SharedString>) -> Self {
        self.date_label = label.into();
        self
    }

    /// The day of the week, at the bottom of the tile ("Thursday").
    pub fn weekday_label(mut self, label: impl Into<SharedString>) -> Self {
        self.weekday_label = label.into();
        self
    }

    /// The heading over the next events ("UPCOMING").
    pub fn upcoming_label(mut self, label: impl Into<SharedString>) -> Self {
        self.upcoming_label = label.into();
        self
    }

    /// The text in place of the number of events ("6 events").
    pub fn event_count_label(mut self, label: impl Into<SharedString>) -> Self {
        self.event_count_label = Some(label.into());
        self
    }

    /// Shows `events`, which only its owner changes (with [`AgendaCard::set_events`], after
    /// [`AgendaCard::on_events_change`]), in the order they are given.
    pub fn events(mut self, events: impl IntoIterator<Item = AgendaEvent>) -> Self {
        self.controlled = Some(events.into_iter().collect());
        self
    }

    /// The events it starts with when it keeps them itself ([`default_agenda_events`]), which it sorts by their start.
    pub fn default_events(mut self, events: impl IntoIterator<Item = AgendaEvent>) -> Self {
        self.internal = events.into_iter().collect();
        sort_by_start(&mut self.internal);
        self
    }

    /// Runs `handler` with all the events, sorted by their start, after one is added, done, not done or removed.
    pub fn on_events_change(mut self, handler: impl Fn(&[AgendaEvent], &mut Window, &mut App) + 'static) -> Self {
        self.on_events_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the event the form added.
    pub fn on_add_event(mut self, handler: impl Fn(&AgendaEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_add_event = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the id of the event "Remove" removed.
    pub fn on_delete_event(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_delete_event = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the id of an event marked as done (`true`) or not done.
    pub fn on_toggle_complete(
        mut self,
        handler: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_complete = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with an event that is clicked, which the card also opens.
    pub fn on_event_click(mut self, handler: impl Fn(&AgendaEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_event_click = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when a plus button is clicked, in place of opening the form.
    pub fn on_add_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add_click = Some(Rc::new(handler));
        self
    }

    /// The most events shown next to the date (3, and at least 1).
    pub fn max_visible_events(mut self, count: usize) -> Self {
        self.max_visible_events = count;
        self
    }

    /// The color of the light at the bottom of the tile (`#2563EB`).
    pub fn glow_color(mut self, color: impl Into<Hsla>) -> Self {
        self.glow_color = color.into();
        self
    }

    /// Shows the plus buttons (on by default).
    pub fn show_add_button(mut self, show: bool) -> Self {
        self.show_add_button = show;
        self
    }

    /// Shows "Remove" on an open event (on by default).
    pub fn allow_delete(mut self, allow: bool) -> Self {
        self.allow_delete = allow;
        self
    }

    /// Whether the card is light or dark: as the app's [`Theme`] by default.
    pub fn theme(mut self, theme: AgendaCardTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Shows `events` from now on, which only its owner changes.
    pub fn set_events(&mut self, events: impl IntoIterator<Item = AgendaEvent>, cx: &mut Context<Self>) {
        self.controlled = Some(events.into_iter().collect());
        cx.notify();
    }

    /// Changes the date, the day of the week, or both.
    pub fn set_date(
        &mut self,
        date_label: impl Into<SharedString>,
        weekday_label: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        (self.date_label, self.weekday_label) = (date_label.into(), weekday_label.into());
        cx.notify();
    }

    /// The events it shows.
    pub fn current_events(&self) -> &[AgendaEvent] {
        self.controlled.as_deref().unwrap_or(&self.internal)
    }

    fn count_text(&self) -> SharedString {
        self.event_count_label.clone().unwrap_or_else(|| {
            let count = self.current_events().len();
            format!("{count} {}", if count == 1 { "event" } else { "events" }).into()
        })
    }

    fn is_dark(&self, cx: &App) -> bool {
        match self.theme {
            AgendaCardTheme::Auto => cx.theme().is_dark(),
            AgendaCardTheme::Light => false,
            AgendaCardTheme::Dark => true,
        }
    }

    // -- What the buttons do ----------------------------------------------------------------------------------
    //
    // The owner may update this card from its handlers, which it cannot while an update of the card runs: they run
    // after it.

    fn show(&mut self, view: View, cx: &mut Context<Self>) {
        if view == View::All && self.view != View::All {
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        self.view = view;
        cx.notify();
    }

    /// Escape: back to the date.
    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        self.error = None;
        self.show(View::Widget, cx);
    }

    fn commit(&mut self, mut next: Vec<AgendaEvent>, window: &mut Window, cx: &mut Context<Self>) {
        sort_by_start(&mut next);
        if self.controlled.is_none() {
            self.internal.clone_from(&next);
        }
        if let Some(handler) = self.on_events_change.clone() {
            window.defer(cx, move |window, cx| handler(&next, window, cx));
        }
        cx.notify();
    }

    fn open_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_add_click.clone() {
            window.defer(cx, move |window, cx| handler(window, cx));
            return;
        }
        self.error = None;
        self.show(View::Add, cx);
    }

    fn open_event(&mut self, event: &AgendaEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_event_click.clone() {
            let event = event.clone();
            window.defer(cx, move |window, cx| handler(&event, window, cx));
        }
        self.selected = Some(event.id.clone());
        self.show(View::Detail, cx);
    }

    /// EasyUI's `handleCreateEvent`: adds the event of the form, or says what it lacks.
    fn add_event(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view != View::Add {
            return;
        }
        let title = self.title.read(cx).value().trim().to_owned();
        let time = |field: &Entity<TextInput>| parse_time(field.read(cx).value());
        let times = time(&self.start).zip(time(&self.end));
        cx.notify();
        if title.is_empty() {
            self.error = Some("Enter an event title.");
            return;
        }
        let Some((start, end)) = times.filter(|(start, end)| start < end) else {
            self.error = Some("End time must be after start time.");
            return;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |now| now.as_millis());
        let id = format!("evt-{now}-{}", random_base36(4));
        let event = AgendaEvent::new(id, title, format_time(start), format_time(end)).color(hex(SWATCHES[self.swatch]));
        let mut next = self.current_events().to_vec();
        next.push(event.clone());
        self.commit(next, window, cx);
        if let Some(handler) = self.on_add_event.clone() {
            window.defer(cx, move |window, cx| handler(&event, window, cx));
        }
        self.title.update(cx, |title, cx| title.clear(cx));
        self.error = None;
        self.show(View::Widget, cx);
    }

    fn remove_event(&mut self, id: &SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let mut next = self.current_events().to_vec();
        next.retain(|event| event.id != *id);
        self.commit(next, window, cx);
        if let Some(handler) = self.on_delete_event.clone() {
            let id = id.clone();
            window.defer(cx, move |window, cx| handler(&id, window, cx));
        }
        self.selected = None;
        self.show(View::Widget, cx);
    }

    fn toggle_event(&mut self, id: &SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let mut next = self.current_events().to_vec();
        let Some(event) = next.iter_mut().find(|event| event.id == *id) else {
            return;
        };
        event.completed = !event.completed;
        let completed = event.completed;
        self.commit(next, window, cx);
        if let Some(handler) = self.on_toggle_complete.clone() {
            let id = id.clone();
            window.defer(cx, move |window, cx| handler(&id, completed, window, cx));
        }
    }

    // -- The four views ---------------------------------------------------------------------------------------

    /// The date's tile and the next events, `shown` (0 to 1) of the way in.
    fn widget(&self, shown: f32, look: &Look, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Look { wide, colors, .. } = look;
        let (height, gap, columns) = if *wide {
            (184., 16., (0.92, 1.08))
        } else {
            (152., 10., (0.82, 1.18))
        };
        // `scale: 0.985` of the whole, about its middle.
        let shrunk = 0.015 / 2. * (1. - shown);
        let column = |share: f32| {
            let mut column = div().flex().flex_basis(px(0.)).min_w_0();
            column.style().flex_grow = Some(share);
            column
        };
        div()
            .flex()
            .min_h(px(height))
            .px(relative(shrunk))
            .py(px(height * shrunk))
            .gap(px(gap))
            .child(column(columns.0).child(self.date_tile(look, window, cx)))
            .child(
                column(columns.1).child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .py(px(if *wide { 4. } else { 2. }))
                        .pr_0p5()
                        .child({
                            let size = if *wide { 11. } else { 9.5 };
                            div()
                                .mb(px(if *wide { 10. } else { 6. }))
                                .tw_text(size, size * 1.5)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors.muted)
                                .child(TrackedText::new(self.upcoming_label.to_uppercase(), 0.08).truncate())
                        })
                        .child(self.next_events(look, window, cx))
                        .when(self.show_add_button, |list| {
                            list.child(self.plus_button(look, window, cx))
                        }),
                ),
            )
            .into_any_element()
    }

    /// The tile with the date, which opens all the events.
    fn date_tile(&self, look: &Look, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (height, radius, padding, date, text) = if look.wide {
            (180., 24., 14., 31., 14.)
        } else {
            (148., 18., 10., 21., 11.5)
        };
        let button = ButtonLook {
            enabled: true,
            radius: px(radius),
            press_scale: 0.985,
            press: Tween::tailwind(0.2).into(),
            ring: Some(gpui::white().opacity(0.55)),
            outline: false,
            shadow: ShadowSize::None,
        };
        let (tile, _, scale) =
            button.build_scaled(window, cx, key(&self.id, "date"), |_| gpui::transparent_black().into());
        let light = self.light.as_ref().map(|(_, light)| light.clone());
        let light = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                if let Some(light) = light {
                    let corners = Corners::all(px(radius * scale));
                    window.paint_image(bounds, bounds, corners, light, 0, false).ok();
                }
            },
        );
        let line = |size: f32| div().tw_text(size, size * 1.375).text_color(gpui::white());
        tile.flex_1()
            .min_w_0()
            .min_h(px(height))
            .flex_col()
            .items_stretch()
            .justify_between()
            .p(px(padding))
            .child(scaled(scale).child(light.size_full()))
            .child(
                scaled(scale)
                    .rounded(px(radius * scale))
                    .border_1()
                    .border_color(gpui::white().opacity(0.14))
                    .shadow(vec![
                        shadow(0., 1., 0., 0., gpui::white().opacity(0.09)).inset(),
                        shadow(0., -10., 22., -12., self.glow_color.opacity(0.42)).inset(),
                    ]),
            )
            .child(
                div()
                    .relative()
                    .tw_text(date, date * 1.05)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::white())
                    .child(TrackedText::new(self.date_label.clone(), -0.03).wrap()),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        line(text)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(gpui::white().opacity(0.95))
                            .child(self.weekday_label.clone()),
                    )
                    .child(
                        line(text)
                            .font_weight(FontWeight::SEMIBOLD)
                            .tw_tabular_nums()
                            .child(self.count_text()),
                    ),
            )
            .on_click(cx.listener(|this, _, _, cx| this.show(View::All, cx)))
    }

    /// The next events, or that there are none.
    fn next_events(&self, look: &Look, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Look { wide, colors, ring } = look;
        // Room for the plus button.
        let room = px(if *wide { 48. } else { 40. });
        let events = upcoming(self.current_events(), self.max_visible_events);
        if events.is_empty() {
            let size = if *wide { 12. } else { 11. };
            return div()
                .my_auto()
                .pr(room)
                .tw_text(size, size * 1.625)
                .text_color(colors.muted)
                .child("No upcoming events. Tap + to add one.")
                .into_any_element();
        }
        let last = events.len() - 1;
        let ((title, title_line), (time, time_line)) = if *wide {
            ((14., 17.5), (12., 16.5))
        } else {
            ((12., 15.), (10.5, 10.5 * 1.375))
        };
        let rows: Vec<Div> = events
            .into_iter()
            .enumerate()
            .map(|(index, event)| {
                let id = key(&self.id, &format!("next-{}", event.id));
                let (row, pointer) =
                    text_button(px(19.6), *ring).build(window, cx, id.clone(), |_| gpui::transparent_black().into());
                // `group-hover:scale-y-105`, over Tailwind's `transition-transform`.
                let stretch = if pointer.hovered { 1.05 } else { 1. };
                let stretch = motion::animate(window, cx, key(&id, "bar"), stretch, Tween::TAILWIND);
                let row = row
                    .w_full()
                    .items_stretch()
                    .justify_start()
                    .gap(px(if *wide { 12. } else { 8. }))
                    .px(px(if *wide { 4. } else { 2. }))
                    .py_0p5()
                    .child(
                        div().relative().w(px(3.)).flex_none().child(
                            crate::pressable::scaled_xy(1., stretch)
                                .rounded_full()
                                .bg(bar_color(&event, index)),
                        ),
                    )
                    .child(
                        div()
                            .relative()
                            .min_w_0()
                            .flex_1()
                            .child(event_title(&event, title, title_line))
                            .child(
                                div()
                                    .mt_0p5()
                                    .truncate()
                                    .tw_text(time, time_line)
                                    .tw_tabular_nums()
                                    .text_color(colors.muted)
                                    .child(span_of(&event)),
                            ),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| this.open_event(&event, window, cx)));
                div()
                    .when(index == last && self.show_add_button, |item| item.pr(room))
                    .child(row)
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(if *wide { 10. } else { 6. }))
            .children(rows)
            .into_any_element()
    }

    /// The round plus button with the blue rim, at the bottom right of the next events.
    fn plus_button(&self, look: &Look, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (size, icon) = if look.wide { (40., 18.) } else { (32., 16.) };
        let id = key(&self.id, "plus");
        let button = ButtonLook {
            enabled: true,
            radius: px(size / 2.),
            press_scale: 0.92,
            press: Spring::FRAMER_SCALE.into(),
            ring: Some(hex(BLUE_400).opacity(0.7)),
            outline: false,
            shadow: ShadowSize::None,
        };
        let (button, pointer, scale) =
            button.build_scaled(window, cx, id.clone(), |_| gpui::transparent_black().into());
        let colors = &look.colors;
        let (rest, hovered) = colors.plus;
        let ground = if pointer.hovered { hovered } else { rest };
        let ground = motion::transition_color(window, cx, key(&id, "ground"), ground, Tween::TAILWIND);
        let (alphas, shadows): ([f32; 3], Vec<BoxShadow>) = if colors.dark {
            (
                [0.58, 0.38, 0.52],
                vec![
                    shadow(0., 0., 12., -4., hex(0x3b82f6).opacity(0.38)),
                    shadow(0., 6., 16., 0., gpui::black().opacity(0.42)),
                ],
            )
        } else {
            (
                [0.65, 0.45, 0.65],
                vec![
                    shadow(0., 0., 12., -4., hex(0x3b82f6).opacity(0.28)),
                    shadow(0., 6., 16., 0., hex(0x0f0f14).opacity(0.14)),
                ],
            )
        };
        let rim = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let ((x, y), (width, height)) = (vector::origin_of(bounds), vector::size_of(bounds));
                // `linear-gradient(145deg, …)`.
                let (sin, cos) = 145f32.to_radians().sin_cos();
                let half = (width * sin.abs() + height * cos.abs()) / 2.;
                let (cx, cy) = (x + width / 2., y + height / 2.);
                let stops = [
                    (0., hex(0x60a5fa).opacity(alphas[0])),
                    (0.55, hex(0x2563eb).opacity(alphas[1])),
                    (1., hex(0x3b82f6).opacity(alphas[2])),
                ];
                let rim = Linear {
                    from: (cx - sin * half, cy + cos * half),
                    to: (cx + sin * half, cy - cos * half),
                    stops: &stops,
                };
                let shape = rounded_rect(x, y, width, height, [width / 2.; 4]);
                vector::fill_linear(window, &shape, rim, &Affine::scale(1., 1.), 1.);
            },
        );
        button
            .absolute()
            .bottom_0()
            .right_0()
            .size(px(size))
            // GPUI's shadows also fill the inside of the box, where the translucent rim would show them.
            .child(scaled(scale).rounded_full().bg(colors.bg).shadow(shadows))
            .child(scaled(scale).child(rim.size_full()))
            .child(
                scaled(scale)
                    .p(px(1.5 * scale))
                    .child(div().size_full().rounded_full().bg(ground)),
            )
            .child(
                div().relative().child(
                    Icon::new(IconName::Plus)
                        .size(px(icon * scale))
                        .stroke_width(1.9)
                        .color(gpui::white()),
                ),
            )
            .on_click(cx.listener(|this, _, window, cx| this.open_form(window, cx)))
    }

    /// All the events.
    fn all_events(&self, look: &Look, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Look { wide, colors, ring } = look;
        let back = self
            .icon_button("back", IconName::ArrowLeft, look, window, cx)
            .on_click(cx.listener(|this, _, _, cx| this.show(View::Widget, cx)));
        let add = self.show_add_button.then(|| {
            self.icon_button("all-plus", IconName::Plus, look, window, cx)
                .on_click(cx.listener(|this, _, window, cx| this.open_form(window, cx)))
        });
        let rows: Vec<Stateful<Div>> = self
            .current_events()
            .to_vec()
            .into_iter()
            .enumerate()
            .map(|(index, event)| {
                let id = key(&self.id, &format!("event-{}", event.id));
                let (row, _) = text_button(px(19.6), *ring).build(window, cx, id, |_| gpui::transparent_black().into());
                row.w_full()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1p5()
                    .child(
                        div()
                            .relative()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(
                                div()
                                    .h_6()
                                    .w(px(3.))
                                    .flex_none()
                                    .rounded_full()
                                    .bg(bar_color(&event, index)),
                            )
                            .child(
                                div().min_w_0().child(event_title(&event, 13., 16.25)).child(
                                    div()
                                        .tw_text(11., 16.5)
                                        .tw_tabular_nums()
                                        .text_color(colors.muted)
                                        .child(span_of(&event)),
                                ),
                            ),
                    )
                    .when(event.completed, |row| {
                        row.child(
                            div()
                                .relative()
                                .flex_none()
                                .child(Icon::new(IconName::Check).size(px(14.)).color(hex(EMERALD_500))),
                        )
                    })
                    .on_click(cx.listener(move |this, _, window, cx| this.open_event(&event, window, cx)))
            })
            .collect();
        let bar_id = key(&self.id, "events");
        let overflows = Scrollbar::shown(&self.scroll, true);
        self.panel(look)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2p5()
                    .border_b_1()
                    .border_color(colors.border)
                    .child(
                        div().min_w_0().flex().items_center().gap_2().child(back).child(
                            div()
                                .min_w_0()
                                .truncate()
                                .tw_text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("{} · {}", self.date_label, self.count_text())),
                        ),
                    )
                    .children(add),
            )
            .child(
                div()
                    .relative()
                    .mt_2()
                    .child(
                        div()
                            .id(bar_id.clone())
                            .max_h(px(if *wide { 138. } else { 120. }))
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .pr(px(4. + if overflows { scrollbar::WIDTH } else { 0. }))
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .children(rows),
                    )
                    .when(overflows, |list| {
                        list.child(Scrollbar::new(bar_id.clone(), &self.scroll, true))
                    })
                    .child(scrollbar::watch_overflow(
                        bar_id,
                        &self.scroll,
                        true,
                        overflows,
                        window,
                        cx,
                    )),
            )
            .into_any_element()
    }

    /// `event`, with what can be done to it.
    fn detail(&self, event: &AgendaEvent, look: &Look, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let colors = &look.colors;
        let close = self
            .icon_button("close", IconName::X, look, window, cx)
            .on_click(cx.listener(|this, _, _, cx| this.show(View::Widget, cx)));
        let label = |glyph: IconName, text: &'static str, color: Hsla| {
            div()
                .relative()
                .flex()
                .items_center()
                .gap_1p5()
                .child(Icon::new(glyph).size(px(14.)).color(color))
                .child(text)
        };
        let mut action = |name: &str, hover: Hsla, border: Option<Hsla>, ring: Hsla, padding: f32| {
            let id = key(&self.id, name);
            let bg = hover_ground(&id, hover, window, cx);
            let ground = Ground { bg, border, ring: None };
            text_button(px(18.), ring)
                .build(window, cx, id, |_| ground)
                .0
                .h_9()
                .px(px(padding))
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
        };
        let done = action("done", colors.hover, Some(colors.border), look.ring, 14.);
        let remove = self.allow_delete.then(|| {
            let rose = hex(ROSE_500);
            action("remove", rose.opacity(0.1), None, rose.opacity(0.6), 12.)
        });
        let (toggled, removed) = (event.id.clone(), event.id.clone());
        let notes = event
            .notes
            .clone()
            .unwrap_or_else(|| format!("Scheduled for {} ({}).", self.date_label, self.weekday_label).into());
        // Its `opacity-70`, mixed with the ground: the ends of the lines of a translucent icon would show.
        let map_pin = motion::mix(colors.inner, colors.location, 0.7);
        let location = event.location.clone().filter(|location| !location.is_empty());
        self.panel(look)
            .justify_between()
            .child(
                div()
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .child(div().h_8().w_1().flex_none().rounded_full().bg(bar_color(event, 0)))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .truncate()
                                                    .tw_text(16., 20.)
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(colors.heading)
                                                    .when(event.completed, |title| title.line_through().opacity(0.6))
                                                    .child(event.title.clone()),
                                            )
                                            .child(
                                                div()
                                                    .mt_0p5()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1()
                                                    .tw_text_xs()
                                                    .tw_tabular_nums()
                                                    .text_color(colors.muted)
                                                    .child(Icon::new(IconName::Clock).size(px(12.)).color(colors.muted))
                                                    .child(span_of(event)),
                                            ),
                                    ),
                            )
                            .child(close),
                    )
                    .child(
                        div()
                            .mt_3p5()
                            .rounded(cx.theme().rounded_2xl())
                            .bg(colors.inner)
                            .p_3()
                            .tw_text(12., 19.5)
                            .when_some(location, |inner, location| {
                                inner.child(
                                    div()
                                        .mb_1p5()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(colors.location)
                                        .child(PathIcon::stroked(&MAP_PIN, 2., px(14.), map_pin))
                                        .child(div().min_w_0().truncate().child(location)),
                                )
                            })
                            .child(div().text_color(colors.muted).child(notes)),
                    ),
            )
            .child(
                div()
                    .mt_3p5()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        done.child(label(
                            IconName::Check,
                            if event.completed { "Mark upcoming" } else { "Mark done" },
                            colors.text,
                        ))
                        .on_click(cx.listener(move |this, _, window, cx| this.toggle_event(&toggled, window, cx))),
                    )
                    .children(remove.map(|remove| {
                        remove
                            .text_color(colors.remove)
                            .child(label(IconName::Trash2, "Remove", colors.remove))
                            .on_click(cx.listener(move |this, _, window, cx| this.remove_event(&removed, window, cx)))
                    })),
            )
            .into_any_element()
    }

    /// The form that adds an event.
    fn form(&self, look: &Look, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let colors = &look.colors;
        let cancel = self
            .icon_button("cancel", IconName::X, look, window, cx)
            .on_click(cx.listener(|this, _, _, cx| {
                this.error = None;
                this.show(View::Widget, cx);
            }));
        let title_size = if look.wide { 13. } else { 12. };
        let title = self
            .field("title", &self.title, look, window, cx)
            .px(px(11.))
            .tw_text(title_size, title_size * 4. / 3.);
        let mut time = |name: &str, input: &Entity<TextInput>| {
            self.field(name, input, look, window, cx)
                .min_w_0()
                // `px-2.5`, and the 2px Chrome puts around the hours.
                .pl(px(11.))
                .pr(px(9.))
                .tw_text_xs()
                .tw_tabular_nums()
                // Chrome's button that opens the list of times.
                .child(
                    div()
                        .mr(px(4.5))
                        .flex_none()
                        .child(Icon::new(IconName::Clock).size(px(12.)).color(colors.text)),
                )
        };
        let (start, end) = (time("start", &self.start), time("end", &self.end));
        let swatches: Vec<_> = (0..SWATCHES.len())
            .map(|index| self.swatch_button(index, look, window, cx))
            .collect();
        let submit_id = key(&self.id, "submit");
        let pointer = Pointer::of(window, cx, &submit_id);
        let (rest, hovered, text) = colors.submit;
        let bg = if pointer.hovered { hovered } else { rest };
        let bg = motion::transition_color(window, cx, key(&submit_id, "ground"), bg, Tween::TAILWIND);
        let (submit, _) = text_button(px(16.), look.ring).build(window, cx, submit_id, |_| bg.into());
        self.panel(look)
            .justify_between()
            .child(
                div()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .min_w_0()
                                    .tw_text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colors.heading)
                                    .child(format!("New event · {}", self.date_label)),
                            )
                            .child(cancel),
                    )
                    .child(
                        div()
                            .mt_3()
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .child(title)
                            .child(
                                // `min-[380px]:grid-cols-2`.
                                div().flex().gap_2().map(|times| {
                                    if window.viewport_size().width >= px(380.) {
                                        times.child(start.flex_1()).child(end.flex_1())
                                    } else {
                                        times.flex_col().child(start).child(end)
                                    }
                                }),
                            )
                            .when_some(self.error, |fields, error| {
                                fields.child(div().tw_text(11., 16.5).text_color(hex(ROSE_500)).child(error))
                            }),
                    ),
            )
            .child(
                div()
                    .mt_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(div().flex().items_center().gap_1p5().children(swatches))
                    .child(
                        submit
                            .h_8()
                            .px_4()
                            .tw_text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text)
                            .child(div().relative().child("Add"))
                            .on_click(cx.listener(|this, _, window, cx| this.add_event(window, cx))),
                    ),
            )
            .into_any_element()
    }

    // -- Their parts ------------------------------------------------------------------------------------------

    /// The box of a view other than the date's.
    fn panel(&self, look: &Look) -> Div {
        let (height, padding) = if look.wide { (184., 6.) } else { (152., 4.) };
        div().flex().flex_col().min_h(px(height)).p(px(padding))
    }

    /// A round button 28px wide with only an icon.
    fn icon_button(
        &self,
        name: &str,
        glyph: IconName,
        look: &Look,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let id = key(&self.id, name);
        let bg = hover_ground(&id, look.colors.hover, window, cx);
        let (button, _) = text_button(px(14.), look.ring).build(window, cx, id, |_| bg.into());
        button.size_7().child(
            div()
                .relative()
                .child(Icon::new(glyph).size(px(14.)).color(look.colors.text)),
        )
    }

    /// The box of a text field.
    fn field(
        &self,
        name: &str,
        input: &Entity<TextInput>,
        look: &Look,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let colors = &look.colors;
        let id = key(&self.id, name);
        let border = if input.read(cx).is_focused(window) {
            colors.field.2
        } else {
            colors.field.1
        };
        let border = motion::transition_color(window, cx, key(&id, "border"), border, Tween::TAILWIND);
        input.update(cx, |input, _| input.set_placeholder_color(hex(0x71717a)));
        let target = input.clone();
        div()
            .id(id)
            .h_9()
            .w_full()
            .flex()
            .items_center()
            .rounded(px(18.))
            .border_1()
            .border_color(border)
            .bg(colors.field.0)
            .text_color(colors.text)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                target.update(cx, |input, cx| input.focus(window, cx))
            })
            .child(div().flex_1().min_w_0().child(input.clone()))
    }

    /// The button of the `index`th color of the form.
    fn swatch_button(
        &self,
        index: usize,
        look: &Look,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = key_n(&self.id, "swatch", index);
        let chosen = self.swatch == index;
        let handle = keyed_focus(window, cx, key(&id, "handle"), true);
        let focused = is_focus_visible(&handle, window, cx);
        // `scale-110`, over Tailwind's `transition-transform`.
        let scale = motion::animate(
            window,
            cx,
            key(&id, "scale"),
            if chosen { 1.1 } else { 1. },
            Tween::TAILWIND,
        );
        let ring = match (focused, chosen) {
            (true, _) => Some(look.colors.swatch_focus),
            (false, true) => Some(look.colors.swatch_ring),
            (false, false) => None,
        };
        // `ring-offset-2`, in the card's color.
        let offset = if chosen { 2. } else { 0. };
        let mut button = text_button(px(10.), gpui::transparent_black());
        button.ring = None;
        let (button, ..) = button.build_focused(window, cx, id, ButtonFocus::Handle(handle), |_| {
            gpui::transparent_black().into()
        });
        button
            .size_5()
            .child(
                scaled(scale)
                    .rounded_full()
                    .bg(hex(SWATCHES[index]))
                    .children(ring.map(|ring| focus::outline(px(10. * scale), 2. * scale, offset * scale, ring))),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.swatch = index;
                cx.notify();
            }))
    }
}

/// A button that does not shrink while pressed, with its `focus-visible:ring-2` in `ring`.
fn text_button(radius: gpui::Pixels, ring: Hsla) -> ButtonLook {
    ButtonLook {
        enabled: true,
        radius,
        press_scale: 1.,
        press: Transition::from(Tween::TAILWIND),
        ring: Some(ring),
        outline: false,
        shadow: ShadowSize::None,
    }
}

/// The ground of the button `id`, which comes under the pointer over Tailwind's `transition-colors`.
fn hover_ground(id: &ElementId, hover: Hsla, window: &mut Window, cx: &mut App) -> Hsla {
    let hovered = Pointer::of(window, cx, id).hovered;
    let target = if hovered { hover } else { hover.alpha(0.) };
    motion::transition_color(window, cx, key(id, "ground"), target, Tween::TAILWIND)
}

/// "10:00 - 10:30".
fn span_of(event: &AgendaEvent) -> String {
    format!("{} - {}", event.start_time, event.end_time)
}

/// The title of `event` in a list, struck through once it is done.
fn event_title(event: &AgendaEvent, size: f32, line: f32) -> Div {
    div()
        .truncate()
        .tw_text(size, line)
        .font_weight(FontWeight::MEDIUM)
        .when(event.completed, |title| title.line_through().opacity(0.55))
        .child(event.title.clone())
}

/// ↑ and ↓ in a time field: a step of the hours or the minutes, whichever the cursor is at.
fn step_field(field: &Entity<TextInput>, up: bool, window: &mut Window, cx: &mut App) {
    field.update(cx, |field, cx| {
        let Some(time) = parse_time(field.value()) else {
            return;
        };
        if field.value() != format_time(time) {
            field.set_value(format_time(time), cx);
        }
        let at = field
            .selected_text_range(true, window, cx)
            .map_or(0, |selection| selection.range.start);
        let hours = at <= 2;
        let next = format_time(step_time(time, hours, up));
        // The cursor stays in the part that is stepped.
        let part = if hours { 0..2 } else { 3..5 };
        field.replace_text_in_range(Some(part.clone()), &next[part], window, cx);
    });
}

/// How the card is drawn this frame.
struct Look {
    /// Tailwind's `sm:`.
    wide: bool,
    colors: Colors,
    /// The `focus-visible:ring-2` of most buttons.
    ring: Hsla,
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
    /// The ground of a button under the pointer.
    hover: Hsla,
    /// A text field's ground, its border, and its border with the focus.
    field: (Hsla, Hsla, Hsla),
    /// The plus button's ground, and under the pointer.
    plus: (Hsla, Hsla),
    /// The ground of an event's notes.
    inner: Hsla,
    location: Hsla,
    remove: Hsla,
    /// The ground of "Add", under the pointer, and its text.
    submit: (Hsla, Hsla, Hsla),
    swatch_ring: Hsla,
    swatch_focus: Hsla,
}

impl Colors {
    fn of(dark: bool) -> Self {
        let (black, white) = (gpui::black(), gpui::white());
        if dark {
            Self {
                dark,
                bg: hex(0x141417),
                border: white.opacity(0.08),
                text: hex(0xf4f4f5),
                heading: Theme::dark().text_primary,
                muted: hex(0x8a8a93),
                hover: white.opacity(0.05),
                field: (hex(0x0f0f12), white.opacity(0.1), white.opacity(0.25)),
                plus: (hex(0x141417), hex(0x1c1c21)),
                inner: hex(0x101013),
                location: hex(NEUTRAL_200),
                remove: hex(ROSE_400),
                submit: (white, hex(NEUTRAL_200), hex(0x09090b)),
                swatch_ring: white.opacity(0.7),
                swatch_focus: white.opacity(0.6),
            }
        } else {
            Self {
                dark,
                bg: white,
                border: black.opacity(0.08),
                text: hex(0x111113),
                heading: Theme::light().text_primary,
                muted: hex(0x71717a),
                hover: black.opacity(0.035),
                field: (hex(0xf4f4f5), black.opacity(0.09), black.opacity(0.25)),
                plus: (hex(0x111113), hex(0x27272a)),
                inner: hex(0xf4f4f5),
                location: hex(NEUTRAL_800),
                remove: hex(ROSE_600),
                submit: (hex(0x111113), hex(0x27272a), white),
                swatch_ring: hex(NEUTRAL_500).opacity(0.5),
                swatch_focus: hex(NEUTRAL_400).opacity(0.7),
            }
        }
    }
}

impl Render for AgendaCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = self.id.clone();
        let look = Look {
            wide: window.viewport_size().width >= BREAKPOINT_SM,
            colors: Colors::of(self.is_dark(cx)),
            ring: focus_ring_color(cx.theme()),
        };

        // EasyUI listens on the browser's `window`.
        let card = cx.weak_entity();
        on_window_key(window, cx, key(&id, "escape"), move |keystroke, _, cx| {
            if keystroke.key != "escape" {
                return;
            }
            card.update(cx, |card, cx| {
                if card.view != View::Widget && !card.title.read(cx).is_composing() {
                    card.dismiss(cx);
                }
            })
            .ok();
        });

        let selected = self.selected.as_ref();
        let event = selected.and_then(|id| self.current_events().iter().find(|event| event.id == *id).cloned());
        // An event its owner took away leaves the card empty.
        let current = Some(self.view).filter(|view| *view != View::Detail || event.is_some());
        if self.view == View::Detail && event.is_some() {
            self.detailed = event;
        }
        let drawn = presence_wait_from(
            window,
            cx,
            &id,
            current,
            |view| key(&id, &format!("view-{view:?}")),
            Tween::new(0.16, EASE_OUT),
            false,
        );

        let view = drawn.as_ref().map(|(view, ..)| *view);
        if self.drawn != view {
            // A browser gives the focus back to the page when the focused element goes away with its view.
            if self.focus.contains_focused(window, cx) {
                focus::leave(window, cx);
            }
            // `autoFocus`.
            if view == Some(View::Add) {
                cx.defer_in(window, |this, window, cx| {
                    this.title.update(cx, |title, cx| title.focus(window, cx))
                });
            }
            self.drawn = view;
        }

        if self.light.as_ref().is_none_or(|(color, _)| *color != self.glow_color) {
            let light = bmp_image(light_bitmap(self.glow_color), cx).map(|light| (self.glow_color, light));
            if let Some((_, stale)) = std::mem::replace(&mut self.light, light) {
                window.drop_image(stale).ok();
            }
        }

        let body = drawn.and_then(|(view, shown, leaving)| {
            let body = match view {
                View::Widget => self.widget(shown, &look, window, cx),
                View::All => self.all_events(&look, window, cx),
                View::Add => self.form(&look, window, cx),
                View::Detail => {
                    let event = self.detailed.clone()?;
                    self.detail(&event, &look, window, cx)
                }
            };
            let drop = match (view, leaving) {
                (View::Widget, _) => 0.,
                (_, false) => 6. * (1. - shown),
                (_, true) => -4. * (1. - shown),
            };
            Some(div().relative().top(px(drop)).opacity(shown.clamp(0., 1.)).child(body))
        });

        // `transition-colors duration-200`, when the theme changes.
        let Look { wide, colors, .. } = look;
        let recolor = Tween::tailwind(0.2);
        let bg = motion::transition_color(window, cx, key(&id, "bg"), colors.bg, recolor);
        let border = motion::transition_color(window, cx, key(&id, "border"), colors.border, recolor);
        let shadows = if colors.dark {
            vec![shadow(0., 24., 56., -22., gpui::black().opacity(0.75))]
        } else {
            vec![
                shadow(0., 2., 10., 0., hex(0x0f0f14).opacity(0.05)),
                shadow(0., 22., 50., -24., hex(0x0f0f14).opacity(0.16)),
            ]
        };
        let radius = if wide { 32. } else { 24. };
        div()
            .id(id)
            .track_focus(&self.focus)
            .relative()
            .w_full()
            .max_w(px(420.))
            .mx_auto()
            .overflow_hidden()
            .rounded(px(radius))
            .border_1()
            .border_color(border)
            .bg(bg)
            .shadow(shadows)
            .p(px(if wide { 14. } else { 10. }))
            .text_color(colors.text)
            .when(colors.dark, |card| {
                // CSS draws an inset shadow inside the border.
                let edge = shadow(0., 1., 0., 0., gpui::white().opacity(0.05)).inset();
                card.child(div().absolute().inset_0().rounded(px(radius - 1.)).shadow(vec![edge]))
            })
            .children(body)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use gpui::{TestAppContext, VisualTestContext};

    use super::*;

    /// Waits for the views to come and go.
    fn settle(cx: &mut VisualTestContext) {
        for _ in 0..60 {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn the_form_adds_an_event_in_its_place(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let told: Rc<RefCell<Vec<String>>> = Rc::default();
        let (changed, added) = (told.clone(), told.clone());
        let (card, cx) = cx.add_window_view(|window, cx| {
            AgendaCard::new("agenda", window, cx)
                .on_events_change(move |events, _, _| changed.borrow_mut().push(format!("{} events", events.len())))
                .on_add_event(move |event, _, _| {
                    let AgendaEvent {
                        title,
                        start_time,
                        end_time,
                        ..
                    } = event;
                    added.borrow_mut().push(format!("{title} {start_time} {end_time}"));
                })
        });
        cx.update(|window, _| window.activate_window());
        settle(cx);
        let open = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| card.update(cx, |card, cx| card.open_form(window, cx)));
            settle(cx);
        };
        let error = |cx: &mut VisualTestContext| card.read_with(cx, |card, _| card.error);
        let view = |cx: &mut VisualTestContext| card.read_with(cx, |card, _| card.view);

        open(cx);
        cx.simulate_keystrokes("enter");
        assert_eq!(error(cx), Some("Enter an event title."));
        cx.simulate_input("Lunch");
        assert_eq!(error(cx), None);
        // The end, at 15:00, is not after 16:05.
        cx.simulate_keystrokes("tab");
        cx.simulate_input("1605");
        cx.simulate_keystrokes("end enter");
        assert_eq!(error(cx), Some("End time must be after start time."));
        // Leaving the field writes the time out, and ↑ steps the hours.
        cx.simulate_keystrokes("tab");
        settle(cx);
        let start = card.read_with(cx, |card, cx| card.start.read(cx).value().to_owned());
        assert_eq!(start, "16:05");
        cx.simulate_keystrokes("home up up enter");
        settle(cx);
        assert_eq!(view(cx), View::Widget);
        assert_eq!(*told.borrow(), ["7 events", "Lunch 16:05 17:00"]);
        let titles = card.read_with(cx, |card, _| {
            let titles = card.current_events().iter().map(|event| event.title.clone());
            titles.collect::<Vec<_>>()
        });
        assert_eq!(
            titles[4..],
            ["Lunch", "API Handoff", "Weekly Wrap-up"].map(SharedString::from)
        );

        open(cx);
        cx.simulate_keystrokes("escape");
        assert_eq!(view(cx), View::Widget);
    }

    #[test]
    fn the_glow_has_easyuis_colors() {
        // The `background` easyui.site's card has for `#2563EB`.
        assert_eq!(
            glow_colors(hex(0x2563eb)),
            [hex(0x3e76ee), hex(0x142e67), hex(0x0a1120)]
        );
    }

    #[test]
    fn a_time_is_read_as_typed_and_stepped_in_its_parts() {
        assert_eq!(parse_time("09:05"), Some(545));
        assert_eq!(parse_time(" 9:5 "), Some(545));
        assert_eq!(parse_time("0905"), Some(545));
        for wrong in ["", "9", "24:00", "10:60", "1:2:3", "+1:00", "１０:00", "ab:cd"] {
            assert_eq!(parse_time(wrong), None, "{wrong}");
        }
        let step = |time, hours, up| format_time(step_time(parse_time(time).unwrap(), hours, up));
        assert_eq!(step("23:59", true, true), "00:59");
        assert_eq!(step("23:59", false, true), "23:00");
        assert_eq!(step("00:00", true, false), "23:00");
        assert_eq!(step("00:00", false, false), "00:59");
    }

    #[test]
    fn done_events_are_not_upcoming_unless_all_are_done() {
        let mut events = default_agenda_events();
        events[0].completed = true;
        let ids = |events: &[AgendaEvent]| -> Vec<SharedString> {
            upcoming(events, 3).into_iter().map(|event| event.id).collect()
        };
        assert_eq!(ids(&events), ["focus-time", "ui-demo", "design-review"]);
        for event in &mut events {
            event.completed = true;
        }
        assert_eq!(ids(&events), ["daily-meeting", "focus-time", "ui-demo"]);
    }
}
