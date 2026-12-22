// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Inbox Pulse (<https://easyui.site/components/inbox-pulse>): the mail of a day on a 24-hour clock with the
//! threads that wait for a reply, next to a card of commands to search, the minutes saved in the week and the
//! automations' switches.
//!
//! It is a view, as its search is a [`TextInput`]:
//!
//! ```no_run
//! use egpui::InboxPulse;
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Page {
//!     inbox: Entity<InboxPulse>,
//! }
//!
//! impl Page {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let inbox = cx.new(|cx| {
//!             InboxPulse::new(window, cx)
//!                 .on_run_action(|action, _, _| println!("Run: {}", action.label))
//!                 .on_toggle_automation(|id, enabled, _, _| println!("{id} {enabled}"))
//!         });
//!         Self { inbox }
//!     }
//! }
//! # impl Render for Page {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.inbox.clone() }
//! # }
//! ```
//!
//! # Differences from EasyUI
//!
//! - The clock is painted on a `canvas`, its arcs as lines. The pointer finds the hour from its angle.
//! - The cards go side by side from 580px of the component's own width, measured as it is drawn: the first frame of a
//!   narrow one has them side by side.
//! - The menu of the views is drawn over everything else, and moves to stay in the window.
//! - `automations` is controlled through [`InboxPulse::set_automations`], as the view outlives a parent's `render`.
//! - A thread's subject shows next to the pointer in EGPUI's tooltip, not the browser's.
//! - The page's `letter-spacing: -0.011em` is left out, so texts are a little wider (`tracking-*` is drawn).
//! - Enter clicks a button as it comes up, where a browser does as it goes down.
//! - `className`, the `aria-*` attributes and `prefers-reduced-motion` are left out.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    Anchor, AnyElement, App, Bounds, ClickEvent, Context, Div, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, Pixels, Point, Render, SharedString,
    Stateful, Styled, Subscription, Task, Window, black, canvas, div, percentage, point, prelude::*, px, relative, rgb,
    transparent_black, white,
};

use crate::auth_card::is_sm;
use crate::focus::{self, accepts_click, is_focus_visible, keyed_focus, outline, popover_tab};
use crate::html_title;
use crate::icon::{Icon, IconName};
use crate::layout::Measured;
use crate::motion::{self, Easing, Spring, Tween};
use crate::overlay::popover;
use crate::path_icon::PathIcon;
use crate::pointer::Hover;
use crate::pressable::child_id;
use crate::tailwind::{
    AMBER_400, AMBER_500, AMBER_600, BLUE_400, BLUE_600, EMERALD_400, EMERALD_500, EMERALD_700, NEUTRAL_50,
    NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_700, NEUTRAL_800,
    NEUTRAL_900, NEUTRAL_950, ROSE_400, ROSE_500, ROSE_700, SKY_400, SKY_500, TailwindShadow, TailwindText,
};
use crate::text::{TrackedText, baseline, baseline_margins};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::{ActiveTheme, Theme, shadow};
use dial::{Dial, DialColors, Hour};

mod data;
mod dial;

pub use data::{
    InboxActionIcon, InboxAutomationIcon, InboxAutomationItem, InboxCommandAction, InboxHourMetric, InboxPulseViewData,
    InboxSavedDay, InboxWaitingThread, default_inbox_actions, default_inbox_automations, default_inbox_views,
    default_weekly_saved_days,
};

/// Tailwind's `tracking-tight`, in em.
const TIGHT: f32 = -0.025;
/// `@[580px]`: from this width of the component, the cards go side by side.
const SPLIT: f32 = 580.;
/// How long "Ran “…”" shows.
const FEEDBACK: Duration = Duration::from_millis(1800);

// The icons of lucide that `IconName` has not.
const ALARM_CLOCK: &[&str] = &[
    "M4 13a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z",
    "M12 9v4l2 2",
    "M5 3 2 6",
    "m22 6-3-3",
    "M6.38 18.7 4 21",
    "M17.64 18.67 20 21",
];
const CALENDAR: &[&str] = &[
    "M8 2v3",
    "M16 2v3",
    "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z",
    "M3 9h18",
];
const FLAME: &[&str] = &["M12 3q1 4 4 6.5t3 5.5a1 1 0 0 1-14 0 5 5 0 0 1 1-3 1 1 0 0 0 5 0c0-2-1.5-3-1.5-5q0-2 2.5-4Z"];
const PENCIL: &[&str] = &[
    "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 \
     0 0 0 .83-.497z",
    "m15 5 4 4",
];
const TEXT_ALIGN_START: &[&str] = &["M21 5H3", "M15 12H3", "M17 19H3"];

/// Which cards an [`InboxPulse`] shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum InboxPulseLayout {
    /// Both, side by side where there is room.
    #[default]
    Split,
    /// The clock and the waiting threads.
    Pulse,
    /// The search, the commands and the automations.
    Commands,
}

type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App) + 'static>;
type ToggleHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App) + 'static>;
type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A day's mail on a clock, and commands to search. See the [module](self).
pub struct InboxPulse {
    layout: InboxPulseLayout,
    views: Vec<InboxPulseViewData>,
    default_view_id: Option<SharedString>,
    search_placeholder: SharedString,
    weekly_saved_value: SharedString,
    weekly_saved_delta: SharedString,
    weekly_saved_days: Vec<InboxSavedDay>,
    actions: Vec<InboxCommandAction>,
    automations: Vec<InboxAutomationItem>,
    /// Whether the owner keeps the switches (`automations`), or the view (`default_automations`).
    controlled: bool,
    on_run_action: Option<Handler<InboxCommandAction>>,
    on_toggle_automation: Option<ToggleHandler>,
    on_select_thread: Option<Handler<InboxWaitingThread>>,
    on_select_hour: Option<Handler<InboxHourMetric>>,
    on_query_change: Option<Handler<SharedString>>,
    on_close: Option<CloseHandler>,

    search: Entity<TextInput>,
    /// The view, command and day selected first are picked when the first frame is drawn, from the props.
    started: bool,
    active_view_id: SharedString,
    view_menu_open: bool,
    shortest_first: bool,
    hovered_hour: Option<usize>,
    selected_hour: Option<usize>,
    selected_thread_id: Option<SharedString>,
    active_action_id: SharedString,
    selected_day_id: SharedString,
    /// The command that ran last, while the card says so.
    last_triggered: Option<SharedString>,
    feedback: Option<Task<()>>,
    _subscription: Subscription,
}

impl InboxPulse {
    /// Both cards with EasyUI's mail, commands and automations.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(window, cx));
        let subscription = cx.subscribe_in(&search, window, |this, _, event: &TextInputEvent, window, cx| {
            this.on_search(event, window, cx)
        });
        Self {
            layout: InboxPulseLayout::Split,
            views: default_inbox_views(),
            default_view_id: None,
            search_placeholder: "Ask Postal or type /".into(),
            weekly_saved_value: "2h 10m".into(),
            weekly_saved_delta: "+24%".into(),
            weekly_saved_days: default_weekly_saved_days(),
            actions: default_inbox_actions(),
            automations: default_inbox_automations(),
            controlled: false,
            on_run_action: None,
            on_toggle_automation: None,
            on_select_thread: None,
            on_select_hour: None,
            on_query_change: None,
            on_close: None,
            search,
            started: false,
            active_view_id: SharedString::default(),
            view_menu_open: false,
            shortest_first: false,
            hovered_hour: None,
            selected_hour: None,
            selected_thread_id: None,
            active_action_id: SharedString::default(),
            selected_day_id: SharedString::default(),
            last_triggered: None,
            feedback: None,
            _subscription: subscription,
        }
    }

    /// Which cards show ([`InboxPulseLayout::Split`]).
    pub fn layout(mut self, layout: InboxPulseLayout) -> Self {
        self.layout = layout;
        self
    }

    /// The inboxes the pulse card's menu switches between ([`default_inbox_views`]).
    pub fn views(mut self, views: impl IntoIterator<Item = InboxPulseViewData>) -> Self {
        self.views = views.into_iter().collect();
        self
    }

    /// The view shown first (the first of them).
    pub fn default_view_id(mut self, id: impl Into<SharedString>) -> Self {
        self.default_view_id = Some(id.into());
        self
    }

    /// The search's placeholder (`"Ask Postal or type /"`).
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    /// The time saved in the week (`"2h 10m"`).
    pub fn weekly_saved_value(mut self, value: impl Into<SharedString>) -> Self {
        self.weekly_saved_value = value.into();
        self
    }

    /// How the time saved changed (`"+24%"`).
    pub fn weekly_saved_delta(mut self, delta: impl Into<SharedString>) -> Self {
        self.weekly_saved_delta = delta.into();
        self
    }

    /// The days of the saved time's bars ([`default_weekly_saved_days`]). The fifth is selected first, and stands for
    /// the week: the card shows [`InboxPulse::weekly_saved_value`] while it is.
    pub fn weekly_saved_days(mut self, days: impl IntoIterator<Item = InboxSavedDay>) -> Self {
        self.weekly_saved_days = days.into_iter().collect();
        self
    }

    /// The commands the search filters ([`default_inbox_actions`]). The second is active first.
    pub fn actions(mut self, actions: impl IntoIterator<Item = InboxCommandAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// The automations, their switches kept by the owner: [`InboxPulse::on_toggle_automation`] tells it of a press, and
    /// it gives them back with [`InboxPulse::set_automations`].
    pub fn automations(mut self, automations: impl IntoIterator<Item = InboxAutomationItem>) -> Self {
        self.automations = automations.into_iter().collect();
        self.controlled = true;
        self
    }

    /// The automations as they are first, their switches kept by the view ([`default_inbox_automations`]).
    pub fn default_automations(mut self, automations: impl IntoIterator<Item = InboxAutomationItem>) -> Self {
        self.automations = automations.into_iter().collect();
        self.controlled = false;
        self
    }

    /// Replaces the automations.
    pub fn set_automations(
        &mut self,
        automations: impl IntoIterator<Item = InboxAutomationItem>,
        cx: &mut Context<Self>,
    ) {
        self.automations = automations.into_iter().collect();
        cx.notify();
    }

    /// Runs `handler` with a command as it runs: a click, or Enter in the search.
    pub fn on_run_action(mut self, handler: impl Fn(&InboxCommandAction, &mut Window, &mut App) + 'static) -> Self {
        self.on_run_action = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with an automation's id and whether its switch goes on.
    pub fn on_toggle_automation(
        mut self,
        handler: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_automation = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with a waiting thread as its row is clicked.
    pub fn on_select_thread(mut self, handler: impl Fn(&InboxWaitingThread, &mut Window, &mut App) + 'static) -> Self {
        self.on_select_thread = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with an hour of the clock as it is clicked, or stepped to with the arrow keys.
    pub fn on_select_hour(mut self, handler: impl Fn(&InboxHourMetric, &mut Window, &mut App) + 'static) -> Self {
        self.on_select_hour = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the search's text as it changes.
    pub fn on_query_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_query_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` as the pulse card's close button is clicked, which clears what is selected on the card.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// `useState`'s first values, from the props.
    fn start(&mut self) {
        if self.started {
            return;
        }
        self.started = true;
        let first = self.views.first().map(|view| view.id.clone());
        self.active_view_id = self
            .default_view_id
            .clone()
            .filter(|id| self.views.iter().any(|view| view.id == *id))
            .or(first)
            .unwrap_or_default();
        self.active_action_id = self
            .actions
            .get(1)
            .or(self.actions.first())
            .map(|action| action.id.clone())
            .unwrap_or_default();
        self.selected_day_id = self
            .weekly_saved_days
            .get(4)
            .or(self.weekly_saved_days.first())
            .map(|day| day.id.clone())
            .unwrap_or_default();
    }

    /// The view shown: the active one, else the first, else EasyUI's first.
    fn current_view(&self) -> InboxPulseViewData {
        self.views
            .iter()
            .find(|view| view.id == self.active_view_id)
            .or(self.views.first())
            .cloned()
            .unwrap_or_else(|| default_inbox_views().swap_remove(0))
    }

    /// The commands the search leaves.
    fn filtered_actions(&self, cx: &App) -> Vec<InboxCommandAction> {
        let query = self.search.read(cx).value();
        let query = query.strip_prefix('/').unwrap_or(query).trim().to_lowercase();
        self.actions
            .iter()
            .filter(|action| action.label.to_lowercase().contains(&query))
            .cloned()
            .collect()
    }

    fn on_search(&mut self, event: &TextInputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            TextInputEvent::Change => {
                self.query_changed(window, cx);
                cx.notify();
            }
            TextInputEvent::Down | TextInputEvent::Up => {
                let actions = self.filtered_actions(cx);
                let index = actions.iter().position(|action| action.id == self.active_action_id);
                if let Some(next) = step(index, actions.len(), *event == TextInputEvent::Down) {
                    self.active_action_id = actions[next].id.clone();
                    cx.notify();
                }
            }
            TextInputEvent::Enter => {
                let actions = self.filtered_actions(cx);
                let chosen = actions
                    .iter()
                    .find(|action| action.id == self.active_action_id)
                    .or(actions.first());
                if let Some(action) = chosen {
                    self.trigger_action(action, window, cx);
                }
            }
            TextInputEvent::Escape if !self.search.read(cx).value().is_empty() => self.clear_query(window, cx),
            _ => {}
        }
    }

    fn query_changed(&self, window: &mut Window, cx: &mut Context<Self>) {
        let query = SharedString::from(self.search.read(cx).value().to_owned());
        emit(&self.on_query_change, query, window, cx);
    }

    fn clear_query(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.clear(cx));
        self.query_changed(window, cx);
        cx.notify();
    }

    fn trigger_action(&mut self, action: &InboxCommandAction, window: &mut Window, cx: &mut Context<Self>) {
        self.active_action_id = action.id.clone();
        self.last_triggered = Some(action.label.clone());
        self.feedback = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FEEDBACK).await;
            this.update(cx, |this, cx| {
                this.last_triggered = None;
                cx.notify();
            })
            .ok();
        }));
        emit(&self.on_run_action, action.clone(), window, cx);
        cx.notify();
    }

    fn toggle_automation(&mut self, id: &SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.automations.iter_mut().find(|item| item.id == *id) else {
            return;
        };
        let enabled = !item.enabled;
        if !self.controlled {
            item.enabled = enabled;
        }
        if let Some(handler) = self.on_toggle_automation.clone() {
            let id = id.clone();
            window.defer(cx, move |window, cx| handler(&id, enabled, window, cx));
        }
        cx.notify();
    }

    fn select_hour(&mut self, hour: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_hour = Some(hour);
        let metric = hours_of(&self.current_view())[hour];
        emit(&self.on_select_hour, metric, window, cx);
        cx.notify();
    }

    fn set_hovered_hour(&mut self, hour: Option<usize>, cx: &mut Context<Self>) {
        if self.hovered_hour != hour {
            self.hovered_hour = hour;
            cx.notify();
        }
    }
}

/// Runs `handler` with `value` once this view's update has ended, so that it may update the view.
fn emit<T: 'static>(handler: &Option<Handler<T>>, value: T, window: &mut Window, cx: &mut App) {
    if let Some(handler) = handler.clone() {
        window.defer(cx, move |window, cx| handler(&value, window, cx));
    }
}

/// The index ↓ (`forward`) or ↑ moves to among `len` commands, wrapping, from `index`: `None` when the active command
/// is filtered out, which EasyUI's `findIndex` counts as -1.
fn step(index: Option<usize>, len: usize, forward: bool) -> Option<usize> {
    let len = i32::try_from(len).ok().filter(|&len| len > 0)?;
    let index = index.map_or(-1, |index| index as i32);
    let next = if forward { index + 1 } else { index - 1 + len };
    Some((next % len).unsigned_abs() as usize)
}

/// `hourLookup`: the mail of each of the 24 hours.
fn hours_of(view: &InboxPulseViewData) -> [InboxHourMetric; 24] {
    let mut hours: [InboxHourMetric; 24] = std::array::from_fn(|hour| InboxHourMetric::new(hour as u32, 0, 0));
    for metric in &view.hours {
        hours[metric.hour.min(23) as usize] = *metric;
    }
    hours
}

/// `id` with `name` and the id of an item after it.
fn item_id(id: &ElementId, name: &'static str, item: &SharedString) -> ElementId {
    ElementId::NamedChild(Arc::new(child_id(id, name)), item.clone())
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// The color at the end of `transition-colors`, moving to `target`.
fn color(window: &mut Window, cx: &mut App, id: &ElementId, name: &'static str, target: Hsla) -> Hsla {
    motion::transition_color(window, cx, child_id(id, name), target, Tween::TAILWIND)
}

/// The colors that differ between the light and the dark theme.
#[derive(Clone, Copy)]
struct Colors {
    dark: bool,
}

impl Colors {
    /// A Tailwind color in the light theme, and another in the dark one (`text-… dark:text-…`).
    fn pick(self, light: u32, dark: u32) -> Hsla {
        hex(if self.dark { dark } else { light })
    }

    /// A Tailwind color in the light theme, and white at an opacity in the dark one (`dark:bg-white/[…]`).
    fn over(self, light: u32, dark: f32) -> Hsla {
        if self.dark { white().opacity(dark) } else { hex(light) }
    }

    fn surface(self) -> Hsla {
        self.pick(0xffffff, 0x171719)
    }

    /// `text-neutral-950 dark:text-white`
    fn strong(self) -> Hsla {
        self.pick(NEUTRAL_950, 0xffffff)
    }

    /// `text-neutral-900 dark:text-neutral-100`
    fn text(self) -> Hsla {
        self.pick(NEUTRAL_900, NEUTRAL_100)
    }

    /// `text-neutral-500 dark:text-neutral-400`
    fn muted(self) -> Hsla {
        self.pick(NEUTRAL_500, NEUTRAL_400)
    }

    /// `text-neutral-400 dark:text-neutral-500`
    fn faint(self) -> Hsla {
        self.pick(NEUTRAL_400, NEUTRAL_500)
    }

    /// `border-neutral-200/80 dark:border-white/[…]`
    fn line(self, dark: f32) -> Hsla {
        if self.dark {
            white().opacity(dark)
        } else {
            hex(NEUTRAL_200).opacity(0.8)
        }
    }

    /// `text-amber-600 dark:text-amber-400`
    fn amber(self) -> Hsla {
        self.pick(AMBER_600, AMBER_400)
    }

    /// `focus-visible:ring-neutral-400/70 dark:focus-visible:ring-white/40`
    fn ring(self) -> Hsla {
        if self.dark {
            white().opacity(0.4)
        } else {
            hex(NEUTRAL_400).opacity(0.7)
        }
    }

    fn dial(self) -> DialColors {
        DialColors {
            tick: self.over(NEUTRAL_300, 0.2),
            tick_label: self.faint(),
            center: self.surface(),
            center_border: self.over(NEUTRAL_200, 0.12),
            center_value: self.strong(),
            center_label: self.muted(),
            needle: self.pick(NEUTRAL_900, 0xffffff),
            needle_label: self.pick(NEUTRAL_700, NEUTRAL_300),
        }
    }
}

/// A `<button>` with `focus-visible:ring-2` around corners of `radius`, and what its hover and its focus are now.
struct Control {
    element: Stateful<Div>,
    hover: Hover,
    focus: FocusHandle,
}

fn control(
    id: &ElementId,
    radius: Pixels,
    colors: Colors,
    window: &mut Window,
    cx: &mut Context<InboxPulse>,
    on_click: impl Fn(&mut InboxPulse, &mut Window, &mut Context<InboxPulse>) + 'static,
) -> Control {
    let focus = keyed_focus(window, cx, child_id(id, "focus"), true);
    let hover = Hover::colors(window, cx, id.clone());
    let click_focus = focus.clone();
    let element = div()
        .id(id.clone())
        .track_focus(&focus)
        .relative()
        .cursor_pointer()
        .on_hover(hover.listener())
        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            if accepts_click(&click_focus, event, cx) {
                on_click(this, window, cx);
            }
        }))
        .when(is_focus_visible(&focus, window, cx), |button| {
            button.child(outline(radius, 2., 0., colors.ring()))
        });
    Control { element, hover, focus }
}

/// Text in capitals, `tracking` em apart (`uppercase tracking-[…em]`), `size` px high in lines of 1.5.
fn caps(text: impl AsRef<str>, size: f32, tracking: f32) -> Div {
    div()
        .text_size(px(size))
        .line_height(relative(1.5))
        .child(TrackedText::new(text.as_ref().to_uppercase(), tracking))
}

/// A `rounded-full px-2 py-0.5` pill of a change: green, or red when it is bad.
fn delta_pill(label: SharedString, good: bool, size: f32, colors: Colors) -> Div {
    let (ground, light, dark) = if good {
        (EMERALD_500, EMERALD_700, EMERALD_400)
    } else {
        (ROSE_500, ROSE_700, ROSE_400)
    };
    div()
        .flex_none()
        .rounded_full()
        .px_2()
        .py_0p5()
        .bg(hex(ground).opacity(if colors.dark { 0.15 } else { 0.12 }))
        .text_size(px(size))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .tw_tabular_nums()
        .text_color(colors.pick(light, dark))
        .child(label)
}

/// A figure and its caption on one baseline (`flex items-baseline gap-2`).
fn figure(value: SharedString, size: f32, line_height: f32, caption: Div, caption_size: f32, colors: Colors) -> Div {
    let [value_top, caption_top] =
        baseline_margins([baseline(size, line_height), baseline(caption_size, caption_size * 1.5)]);
    div()
        .flex()
        .items_start()
        .gap_2()
        .child(
            div()
                .mt(value_top)
                .text_size(px(size))
                .line_height(px(line_height))
                .font_weight(FontWeight::SEMIBOLD)
                .tw_tabular_nums()
                .text_color(colors.strong())
                .child(TrackedText::new(value, TIGHT)),
        )
        .child(caption.mt(caption_top).text_color(colors.muted()))
}

/// One of the two cards.
fn card(sm: bool, colors: Colors) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .rounded(px(24.))
        .p(px(if sm { 20. } else { 16. }))
        .bg(colors.surface())
        .text_color(colors.text())
        // The inline `boxShadow` takes the place of the `ring-1`.
        .shadow(vec![
            shadow(0., 1., 2., 0., black().opacity(0.05)),
            shadow(0., 18., 40., -28., black().opacity(0.32)),
        ])
}

impl InboxPulse {
    /* ------------------------------- the pulse card ------------------------------- */

    /// The view's name, which opens the menu of the views.
    fn view_menu(
        &self,
        id: &ElementId,
        view: &InboxPulseViewData,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = child_id(id, "views");
        let open = self.view_menu_open;
        let trigger = control(&id, theme.rounded_lg(), colors, window, cx, |this, _, cx| {
            this.view_menu_open = !this.view_menu_open;
            cx.notify();
        });
        let turn = motion::animate(
            window,
            cx,
            child_id(&id, "turn"),
            if open { 0.5 } else { 0. },
            Tween::TAILWIND,
        );
        let color = trigger.hover.mix(colors.text(), colors.pick(NEUTRAL_700, 0xffffff));
        let button = trigger
            .element
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .pr_1p5()
            .text_size(px(13.))
            .line_height(relative(1.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .child(Icon::new(IconName::Activity).size(px(16.)).color(hex(0x3b82f6)))
            .child(view.label.clone())
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(14.))
                    .color(hex(NEUTRAL_400))
                    .rotate(percentage(turn)),
            );

        let menu_bounds = Measured::new(window, cx, child_id(&id, "menu-bounds"));
        let shown = open && self.views.len() > 1;
        let mut stops = Vec::new();
        let menu = shown.then(|| {
            let options: Vec<AnyElement> = self
                .views
                .iter()
                .map(|option| {
                    let (element, focus) =
                        Self::view_option(&id, option, option.id == view.id, colors, theme, window, cx);
                    stops.push(focus);
                    element
                })
                .collect();
            let panel = div()
                .relative()
                .occlude()
                .min_w(px(164.))
                .flex()
                .flex_col()
                .rounded(theme.rounded_xl())
                .border_1()
                .border_color(colors.over(NEUTRAL_200, 0.1))
                .bg(colors.pick(0xffffff, 0x1f1f23))
                .p_1()
                .tw_shadow_md()
                .child(menu_bounds.probe())
                .children(options);
            div()
                .absolute()
                .top_full()
                .left_0()
                .child(popover(Anchor::TopLeft, point(px(0.), px(6.)), panel))
        });

        let trigger_focus = trigger.focus;
        div()
            .relative()
            .h(px(28.25))
            .flex()
            .items_start()
            .on_key_down(move |event, window, cx| {
                popover_tab(event, &trigger_focus, &stops, window, cx);
            })
            .when(open, |menu| {
                menu.on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let inside = menu_bounds
                        .bounds(cx)
                        .is_some_and(|bounds| shown && bounds.contains(&event.position));
                    if !inside {
                        this.view_menu_open = false;
                        cx.notify();
                    }
                }))
            })
            .child(button)
            .children(menu)
            .into_any_element()
    }

    /// A view in the menu, and its focus.
    fn view_option(
        id: &ElementId,
        view: &InboxPulseViewData,
        selected: bool,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, FocusHandle) {
        let id = item_id(id, "option", &view.id);
        let view_id = view.id.clone();
        let option = control(&id, theme.rounded_lg(), colors, window, cx, move |this, window, cx| {
            this.active_view_id = view_id.clone();
            this.selected_hour = None;
            this.selected_thread_id = None;
            this.view_menu_open = false;
            // The option goes with the menu: a browser moves the focus to the page.
            focus::leave(window, cx);
            cx.notify();
        });
        let (ground, text) = if selected {
            (colors.over(NEUTRAL_100, 0.1), colors.strong())
        } else {
            let ground = if option.hover.hovered {
                colors.over(NEUTRAL_50, 0.05)
            } else {
                transparent_black()
            };
            (ground, colors.pick(NEUTRAL_600, NEUTRAL_300))
        };
        let ground = color(window, cx, &id, "ground", ground);
        let text = color(window, cx, &id, "text", text);
        let element = option
            .element
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .rounded(theme.rounded_lg())
            .px_2p5()
            .py_1p5()
            .bg(ground)
            .tw_text_xs()
            .text_color(text)
            .when(selected, |option| option.font_weight(FontWeight::MEDIUM))
            .child(view.label.clone())
            .child(
                div()
                    .text_size(px(10.))
                    .line_height(relative(4. / 3.))
                    .text_color(hex(NEUTRAL_400))
                    .child(view.avg_reply.clone()),
            )
            .into_any_element();
        (element, option.focus)
    }

    /// "Reset view selection", the round button at the end of the header.
    fn close_button(
        id: &ElementId,
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = child_id(id, "close");
        let button = control(&id, px(14.), colors, window, cx, |this, window, cx| {
            this.selected_hour = None;
            this.hovered_hour = None;
            this.selected_thread_id = None;
            if let Some(handler) = this.on_close.clone() {
                window.defer(cx, move |window, cx| handler(window, cx));
            }
            cx.notify();
        });
        let ground = button
            .hover
            .mix(colors.over(NEUTRAL_100, 0.06), colors.over(NEUTRAL_200, 0.12));
        let color = button.hover.mix(colors.muted(), colors.text());
        button
            .element
            .flex_none()
            .size_7()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(ground)
            .child(Icon::new(IconName::X).size(px(14.)).color(color))
    }

    /// The 24-hour clock.
    fn dial(
        &self,
        id: &ElementId,
        view: &InboxPulseViewData,
        hours: &[InboxHourMetric; 24],
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = child_id(id, "dial");
        let max = hours.iter().map(|hour| hour.received).max().unwrap_or(0).max(1);
        let inspected = self.hovered_hour.or(self.selected_hour);
        let drawn = hours
            .iter()
            .enumerate()
            .map(|(hour, metric)| {
                let key = ElementId::NamedInteger("inbox-pulse-hour".into(), hour as u64);
                let is_inspected = inspected == Some(hour);
                let (received, replied) = dial::fractions(metric, max);
                let track = if is_inspected {
                    colors.over(NEUTRAL_200, 0.12)
                } else {
                    colors.over(NEUTRAL_100, 0.045)
                };
                let fill = hex(if is_inspected {
                    0x60a5fa
                } else if received >= 0.45 {
                    0x2e6df6
                } else {
                    0x234b9e
                });
                Hour {
                    received,
                    replied,
                    track: color(window, cx, &key, "track", track),
                    fill: color(window, cx, &key, "fill", fill),
                }
            })
            .collect();
        let metric = inspected.map(|hour| hours[hour]);
        let dial = Dial {
            hours: drawn,
            center_value: metric.map_or(view.peak_label.clone(), |metric| {
                format!("{:02}:00", metric.hour).into()
            }),
            center_label: metric.map_or("PEAK".into(), |metric| {
                format!("{} IN · {} R", metric.received, metric.replied).into()
            }),
            now: view.now_hour,
            colors: colors.dial(),
        };

        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let focus_shown = is_focus_visible(&focus, window, cx);
        let measured = Measured::new(window, cx, child_id(&id, "bounds"));
        let bounds = measured.bounds_or_default(cx);
        let side = bounds.size.width;
        let hour_under = move |at: Point<Pixels>| -> Option<usize> {
            let scale = dial::VIEW_BOX / f32::from(side).max(1.);
            dial::hour_at((
                f32::from(at.x - bounds.origin.x) * scale,
                f32::from(at.y - bounds.origin.y) * scale,
            ))
        };
        div()
            .id(id)
            .track_focus(&focus)
            .relative()
            .mt_3()
            .mx_auto()
            .w_full()
            .max_w(px(258.))
            .h(if measured.is_measured(cx) { side } else { px(258.) })
            .cursor_pointer()
            // EasyUI's `onPointerDown` keeps a press from focusing the clock.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                // Between the wedges, the one the pointer came from stays.
                if let Some(hour) = hour_under(event.position) {
                    this.set_hovered_hour(Some(hour), cx);
                }
            }))
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                if !over {
                    this.set_hovered_hour(None, cx);
                }
            }))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                let ClickEvent::Mouse(event) = event else {
                    return;
                };
                let Some(hour) = hour_under(event.up.position) else {
                    return;
                };
                let deselected = this.selected_hour == Some(hour);
                this.select_hour(hour, window, cx);
                if deselected {
                    this.selected_hour = None;
                }
            }))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if focus::modified_move(&event.keystroke) {
                    return;
                }
                let step = match event.keystroke.key.as_str() {
                    "right" => 1,
                    "left" => 23,
                    "escape" => {
                        this.selected_hour = None;
                        this.hovered_hour = None;
                        cx.notify();
                        return;
                    }
                    _ => return,
                };
                this.select_hour((this.selected_hour.unwrap_or(10) + step) % 24, window, cx);
                cx.stop_propagation();
            }))
            .child(measured.probe())
            // Under the clock, whose needle may reach over it, as a `box-shadow` is.
            .when(focus_shown, |dial| {
                dial.child(outline(side / 2., 2., 0., colors.ring()))
            })
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window, _| dial.paint(bounds, window),
                )
                .absolute()
                .inset_0(),
            )
    }

    /// The row under the clock: what its colors mean, and the day's mail.
    fn legend(hours: &[InboxHourMetric; 24], colors: Colors) -> Div {
        let received: u32 = hours.iter().map(|hour| hour.received).sum();
        let replied: u32 = hours.iter().map(|hour| hour.replied).sum();
        let entry = |mark: Div, label: &'static str| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(mark.flex_none())
                .child(caps(label, 10.5, 0.05))
        };
        div()
            .mt_3()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .text_color(colors.muted())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(entry(div().h_2().w_3().rounded(px(2.)).bg(hex(0x2e6df6)), "RECEIVED"))
                    .child(entry(
                        div().h(px(1.5)).w_2p5().bg(colors.pick(NEUTRAL_900, 0xffffff)),
                        "REPLIED",
                    )),
            )
            .child(
                caps(format!("{received} IN · {replied} REPL"), 10.5, 0.05)
                    .tw_tabular_nums()
                    .text_color(colors.pick(NEUTRAL_600, NEUTRAL_400)),
            )
    }

    /// "WAITING ON YOU": the threads by how long they have waited.
    fn queue(
        &self,
        id: &ElementId,
        view: &InboxPulseViewData,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let sort = control(
            &child_id(id, "sort"),
            theme.rounded(),
            colors,
            window,
            cx,
            |this, _, cx| {
                this.shortest_first = !this.shortest_first;
                cx.notify();
            },
        );
        let sort_color = sort.hover.mix(hex(NEUTRAL_500), colors.pick(NEUTRAL_800, NEUTRAL_300));
        let order = if self.shortest_first {
            "SHORTEST FIRST"
        } else {
            "LONGEST FIRST"
        };

        let mut threads = view.waiting_threads.clone();
        threads.sort_by(|a, b| {
            if self.shortest_first {
                a.wait_hours.total_cmp(&b.wait_hours)
            } else {
                b.wait_hours.total_cmp(&a.wait_hours)
            }
        });
        let max = threads.iter().map(|thread| thread.wait_hours).fold(4.5, f64::max);
        let rows: Vec<AnyElement> = threads
            .iter()
            .map(|thread| self.thread(id, thread, max, colors, theme, window, cx))
            .collect();
        div()
            .mt_4()
            .border_t_1()
            .border_color(colors.line(0.06))
            .pt_3p5()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .text_color(hex(NEUTRAL_500))
                    .child(caps("WAITING ON YOU", 10., 0.08))
                    .child(
                        sort.element
                            .rounded(theme.rounded())
                            .px_1()
                            .py_0p5()
                            .text_color(sort_color)
                            .child(caps(order, 10., 0.08)),
                    ),
            )
            .child(div().mt_2p5().flex().flex_col().gap_2().children(rows))
    }

    #[allow(clippy::too_many_arguments)]
    fn thread(
        &self,
        id: &ElementId,
        thread: &InboxWaitingThread,
        max: f64,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item_id(id, "thread", &thread.id);
        let clicked = thread.clone();
        let row = control(&id, theme.rounded_lg(), colors, window, cx, move |this, window, cx| {
            let selected = this.selected_thread_id.as_ref() == Some(&clicked.id);
            this.selected_thread_id = (!selected).then(|| clicked.id.clone());
            emit(&this.on_select_thread, clicked.clone(), window, cx);
            cx.notify();
        });
        let ground = if self.selected_thread_id.as_ref() == Some(&thread.id) {
            colors.over(NEUTRAL_100, 0.06)
        } else if row.hover.hovered {
            colors.over(NEUTRAL_50, 0.03)
        } else {
            transparent_black()
        };
        let ground = color(window, cx, &id, "ground", ground);
        let part = (thread.wait_hours / max).clamp(0.12, 1.) as f32;
        let filled = motion::animate_from(
            window,
            cx,
            child_id(&id, "bar"),
            0.,
            part,
            Tween::new(0.35, Easing::CubicBezier(0.22, 1., 0.36, 1.)),
        );
        let urgent = thread.wait_hours >= 3.5;
        row.element
            .w_full()
            .flex()
            .items_center()
            .gap_2p5()
            .rounded(theme.rounded_lg())
            .px_1p5()
            .py_1()
            .bg(ground)
            .when_some(thread.subject.clone(), |row, subject| {
                row.tooltip(html_title::tooltip(subject))
            })
            .child(
                div()
                    .w(px(84.))
                    .flex_none()
                    .text_size(px(10.5))
                    .line_height(relative(1.5))
                    .text_color(colors.pick(NEUTRAL_700, NEUTRAL_300))
                    .child(TrackedText::new(thread.sender.to_uppercase(), 0.04).truncate()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_1p5()
                    .rounded_full()
                    .bg(colors.over(NEUTRAL_100, 0.06))
                    .child(div().h_full().w(relative(filled)).rounded_full().bg(hex(if urgent {
                        0xe39a1c
                    } else {
                        0x4687e8
                    }))),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(px(11.))
                    .line_height(relative(1.5))
                    .font_weight(FontWeight::MEDIUM)
                    .tw_tabular_nums()
                    .text_color(if urgent {
                        colors.amber()
                    } else {
                        colors.pick(NEUTRAL_700, NEUTRAL_200)
                    })
                    .child(format!("{:.1}H", thread.wait_hours)),
            )
            .into_any_element()
    }

    /// The pill at the bottom: the days in a row the inbox was emptied.
    fn streak(days: u32, colors: Colors, theme: &Theme) -> Div {
        let lit = colors.pick(AMBER_500, AMBER_400);
        let unlit = colors.over(NEUTRAL_300, 0.14);
        div()
            .mt_3p5()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .rounded(theme.rounded_xl())
            .bg(if colors.dark {
                white().opacity(0.04)
            } else {
                hex(NEUTRAL_100).opacity(0.9)
            })
            .px_3()
            .py_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .size_3p5()
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .child(PathIcon::filled(FLAME, px(14.), hex(AMBER_500))),
                            )
                            .child(div().absolute().inset_0().child(PathIcon::stroked(
                                FLAME,
                                2.,
                                px(14.),
                                hex(AMBER_500),
                            ))),
                    )
                    .child(caps("INBOX ZERO", 10.5, 0.06).text_color(colors.pick(NEUTRAL_700, NEUTRAL_300)))
                    .child(
                        caps(format!("{days} DAYS"), 10.5, 0.06)
                            .font_weight(FontWeight::SEMIBOLD)
                            .tw_tabular_nums()
                            .text_color(colors.amber()),
                    ),
            )
            .child(
                div().flex().items_center().gap_1().children(
                    (0..7).map(|day| div().size_1p5().rounded_full().bg(if day < days { lit } else { unlit })),
                ),
            )
    }

    fn pulse_card(
        &self,
        id: &ElementId,
        sm: bool,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = self.current_view();
        let hours = hours_of(&view);
        card(sm, colors)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(self.view_menu(id, &view, colors, theme, window, cx))
                    .child(Self::close_button(id, colors, window, cx)),
            )
            .child(
                div()
                    .mt_2p5()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        figure(
                            view.avg_reply.clone(),
                            26.,
                            26.,
                            caps("AVG REPLY", 10.5, 0.06),
                            10.5,
                            colors,
                        )
                        .h(px(26.25)),
                    )
                    .child(delta_pill(view.delta_label.clone(), view.delta_positive, 11., colors)),
            )
            .child(self.dial(id, &view, &hours, colors, window, cx))
            .child(Self::legend(&hours, colors))
            .child(self.queue(id, &view, colors, theme, window, cx))
            .child(Self::streak(view.streak_days, colors, theme))
    }

    /* ------------------------------ the command card ------------------------------ */

    /// The search, with the button that focuses it ("/") or clears it ("×").
    fn search_row(&self, id: &ElementId, colors: Colors, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let placeholder = self.search_placeholder.clone();
        let faint = colors.faint();
        self.search.update(cx, |search, cx| {
            search.set_placeholder_color(faint);
            if *search.placeholder_text() != placeholder {
                search.set_placeholder(placeholder, cx);
            }
        });
        let filled = !self.search.read(cx).value().is_empty();
        let button = control(
            &child_id(id, "search"),
            px(5.),
            colors,
            window,
            cx,
            |this, window, cx| {
                if this.search.read(cx).value().is_empty() {
                    this.search.update(cx, |search, cx| search.focus(window, cx));
                } else {
                    this.clear_query(window, cx);
                }
            },
        );
        let ground = button
            .hover
            .mix(colors.over(NEUTRAL_100, 0.08), colors.over(NEUTRAL_200, 0.14));
        div()
            .flex()
            .items_center()
            .gap_2p5()
            .border_b_1()
            .border_color(colors.line(0.07))
            .pb_3()
            .child(Icon::new(IconName::Search).size(px(16.)).color(faint))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(13.))
                    .line_height(relative(1.5))
                    .text_color(colors.text())
                    .child(self.search.clone()),
            )
            .child(
                button
                    .element
                    .flex_none()
                    .h_5()
                    .min_w(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .px_1p5()
                    .bg(ground)
                    .text_size(px(10.))
                    .line_height(relative(1.5))
                    .text_color(colors.muted())
                    .child(if filled { "×" } else { "/" }),
            )
    }

    /// The minutes saved in the week, a bar a day.
    fn weekly_saved(
        &self,
        id: &ElementId,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // The fifth day stands for the week.
        let week = self.weekly_saved_days.get(4).map(|day| &day.id);
        let inspected = self
            .weekly_saved_days
            .iter()
            .find(|day| day.id == self.selected_day_id)
            .filter(|day| Some(&day.id) != week);
        let value = inspected.map_or(self.weekly_saved_value.clone(), |day| {
            format!("{}m", day.minutes_saved).into()
        });
        let caption = inspected.map_or("SAVED THIS WEEK".to_owned(), |day| format!("SAVED {}", day.full_day));
        let max = self
            .weekly_saved_days
            .iter()
            .map(|day| day.minutes_saved)
            .fold(1., f64::max);
        let bars: Vec<AnyElement> = self
            .weekly_saved_days
            .iter()
            .map(|day| self.saved_day(id, day, max, colors, theme, window, cx))
            .collect();
        div()
            .mt_3p5()
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(colors.line(0.06))
            .bg(if colors.dark {
                hex(0x1e1e21)
            } else {
                hex(NEUTRAL_50).opacity(0.8)
            })
            .p_3p5()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(figure(value, 16., 24., caps(caption, 10., 0.06), 10., colors))
                    .child(delta_pill(self.weekly_saved_delta.clone(), true, 10.5, colors)),
            )
            .child(div().mt_3().flex().items_end().gap_2().children(bars))
    }

    #[allow(clippy::too_many_arguments)]
    fn saved_day(
        &self,
        id: &ElementId,
        day: &InboxSavedDay,
        max: f64,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item_id(id, "day", &day.id);
        let day_id = day.id.clone();
        let button = control(&id, theme.rounded_md(), colors, window, cx, move |this, _, cx| {
            this.selected_day_id = day_id.clone();
            cx.notify();
        });
        let active = day.id == self.selected_day_id;
        let hovered = button.hover.hovered;
        let (upper, lower) = match (active, colors.dark) {
            (true, false) => (hex(0x60a5fa), hex(0x3b82f6)),
            (true, true) => (hex(0x4e8cf7), hex(0x2f6fed)),
            (false, false) if hovered => (hex(SKY_400).opacity(0.8), hex(SKY_500)),
            (false, false) => (hex(SKY_400).opacity(0.5), hex(SKY_500).opacity(0.75)),
            (false, true) if hovered => (hex(0x5b84b1), hex(0x4578b8)),
            (false, true) => (hex(0x5b84b1).opacity(0.7), hex(0x3a68a1).opacity(0.85)),
        };
        let upper = color(window, cx, &id, "upper", upper);
        let lower = color(window, cx, &id, "lower", lower);
        let letter = if active { colors.strong() } else { colors.faint() };
        let letter = color(window, cx, &id, "letter", letter);
        let (upper_height, lower_height) = bar_heights(day, max);
        let piece = |height: f64, color: Hsla| {
            div()
                .flex_none()
                .w_full()
                .max_w(px(26.))
                .h(px(height as f32))
                .rounded(px(3.))
                .bg(color)
        };
        // GPUI keeps a flex item at least as wide as its content: `min_w_0` is `grid-cols-7`'s `minmax(0, 1fr)`.
        button
            .element
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .gap_1p5()
            .rounded(theme.rounded_md())
            .py_0p5()
            .child(
                div()
                    .h_9()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap(px(2.))
                    .child(piece(upper_height, upper))
                    .child(piece(lower_height, lower)),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .line_height(relative(1.5))
                    .when(active, |letter| letter.font_weight(FontWeight::SEMIBOLD))
                    .text_color(letter)
                    .child(day.day.clone()),
            )
            .into_any_element()
    }

    /// "CATCH UP": the commands the search leaves.
    fn commands(
        &self,
        id: &ElementId,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let actions = self.filtered_actions(cx);
        let rows: Vec<AnyElement> = actions
            .iter()
            .map(|action| self.command(id, action, colors, theme, window, cx))
            .collect();
        let list = div().mt_1p5().flex().flex_col().gap_1();
        div()
            .mt_4()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_1()
                    .child(caps("CATCH UP", 10., 0.08).text_color(hex(NEUTRAL_500)))
                    .children(self.last_triggered.as_ref().map(|label| {
                        div()
                            .text_size(px(10.))
                            .line_height(relative(1.5))
                            .text_color(colors.pick(BLUE_600, BLUE_400))
                            .child(format!("Ran “{label}”"))
                    })),
            )
            .child(if rows.is_empty() {
                list.child(
                    div()
                        .px_3()
                        .py_2p5()
                        .tw_text_xs()
                        .text_color(colors.faint())
                        .child("No matching commands"),
                )
            } else {
                list.children(rows)
            })
    }

    fn command(
        &self,
        id: &ElementId,
        action: &InboxCommandAction,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item_id(id, "command", &action.id);
        let clicked = action.clone();
        let radius = theme.rounded_xl();
        let row = control(&id, radius, colors, window, cx, move |this, window, cx| {
            this.trigger_action(&clicked, window, cx)
        });
        let selected = action.id == self.active_action_id;
        // `onMouseEnter` makes the row under the pointer the active one, unless ↑ and ↓ have moved on since.
        let (ground, text) = if selected {
            (colors.over(NEUTRAL_100, 0.08), colors.strong())
        } else if row.hover.hovered {
            (colors.over(NEUTRAL_50, 0.04), colors.pick(NEUTRAL_900, NEUTRAL_300))
        } else {
            (transparent_black(), colors.pick(NEUTRAL_600, NEUTRAL_300))
        };
        let ground = color(window, cx, &id, "ground", ground);
        let text = color(window, cx, &id, "text", text);
        let icon_color = if selected { colors.text() } else { colors.faint() };
        let focus_shown = is_focus_visible(&row.focus, window, cx);
        let action_id = action.id.clone();
        row.element
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .rounded(radius)
            .px_2p5()
            .py_2()
            .bg(ground)
            .child(
                div()
                    .id("enter")
                    .absolute()
                    .inset_0()
                    .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                        if *over {
                            this.active_action_id = action_id.clone();
                            cx.notify();
                        }
                    })),
            )
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .text_size(px(13.))
                    .line_height(relative(1.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text)
                    .child(div().flex_none().size_4().child(action_icon(action.icon, icon_color)))
                    .child(div().min_w_0().truncate().child(action.label.clone()))
                    .when(action.badge_count > 0, |label| {
                        label.child(
                            div()
                                .flex_none()
                                .h_4()
                                .min_w(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .bg(hex(0x2e6df6))
                                .px_1()
                                .text_size(px(10.))
                                .line_height(relative(1.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .tw_tabular_nums()
                                .text_color(white())
                                .child(action.badge_count.to_string()),
                        )
                    }),
            )
            .child(match action.shortcut.clone() {
                Some(shortcut) => div()
                    .flex_none()
                    .rounded(px(5.))
                    .bg(if colors.dark {
                        white().opacity(0.06)
                    } else {
                        hex(NEUTRAL_200).opacity(0.7)
                    })
                    .px_1p5()
                    .py_0p5()
                    .text_size(px(10.))
                    .line_height(relative(1.5))
                    .text_color(colors.muted())
                    .child(shortcut)
                    .into_any_element(),
                None => Icon::new(IconName::ChevronRight)
                    .size(px(14.))
                    .color(colors.faint())
                    .into_any_element(),
            })
            // `ring-1`, which the focus' `ring-2` replaces.
            .when(selected && !focus_shown, |row| {
                let ring = if colors.dark {
                    white().opacity(0.06)
                } else {
                    black().opacity(0.05)
                };
                row.child(outline(radius, 1., 0., ring))
            })
            .into_any_element()
    }

    /// "AUTOMATIONS" and their switches.
    fn automation_list(
        &self,
        id: &ElementId,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows: Vec<AnyElement> = self
            .automations
            .iter()
            .map(|item| Self::automation(id, item, colors, theme, window, cx))
            .collect();
        div()
            .mt_4()
            .border_t_1()
            .border_color(colors.line(0.06))
            .pt_3p5()
            .flex()
            .flex_col()
            .child(
                // The `<span>` is inline: its text is on the baseline of a line of the card's 16px text.
                div()
                    .h_6()
                    .px_1()
                    .pt(px(baseline(16., 24.) - baseline(10., 15.)))
                    .text_color(hex(NEUTRAL_500))
                    .child(caps("AUTOMATIONS", 10., 0.08)),
            )
            .child(div().mt_2().flex().flex_col().gap_2p5().children(rows))
    }

    fn automation(
        id: &ElementId,
        item: &InboxAutomationItem,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = item_id(id, "automation", &item.id);
        let (clicked, labelled) = (item.id.clone(), item.id.clone());
        let switch = control(&id, px(10.), colors, window, cx, move |this, window, cx| {
            this.toggle_automation(&clicked, window, cx)
        });
        let ground = if item.enabled {
            hex(0x2e6df6)
        } else {
            colors.over(NEUTRAL_200, 0.14)
        };
        let ground = motion::transition_color(window, cx, child_id(&id, "ground"), ground, Tween::tailwind(0.2));
        let x = motion::animate(
            window,
            cx,
            child_id(&id, "knob"),
            if item.enabled { 16. } else { 0. },
            Spring::new(420., 30., 0.5),
        );
        let icon = match item.icon {
            InboxAutomationIcon::Archive => Icon::new(IconName::Archive)
                .size(px(16.))
                .color(colors.faint())
                .into_any_element(),
            InboxAutomationIcon::Alarm => {
                PathIcon::stroked(ALARM_CLOCK, 2., px(16.), colors.faint()).into_any_element()
            }
        };
        let label_focus = switch.focus.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .rounded(theme.rounded_xl())
            .px_1p5()
            .py_1()
            .child(
                div()
                    .id(child_id(&id, "label"))
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .cursor_pointer()
                    // `<label htmlFor>`: it focuses the switch and clicks it.
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.focus(&label_focus, cx);
                        this.toggle_automation(&labelled, window, cx);
                    }))
                    .child(div().flex_none().size_4().child(icon))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.))
                                    .line_height(relative(1.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(colors.text())
                                    .child(item.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .line_height(relative(1.5))
                                    .text_color(colors.faint())
                                    .child(TrackedText::new(item.subtitle.to_uppercase(), 0.05).truncate()),
                            ),
                    ),
            )
            .child(
                switch
                    .element
                    .flex_none()
                    .h_5()
                    .w_9()
                    .flex()
                    .items_center()
                    .rounded_full()
                    .p(px(2.))
                    .bg(ground)
                    .child(
                        div()
                            .relative()
                            .left(px(x))
                            .size_4()
                            .rounded_full()
                            .bg(white())
                            .tw_shadow_xs(),
                    ),
            )
            .into_any_element()
    }

    fn command_card(
        &self,
        id: &ElementId,
        sm: bool,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        card(sm, colors)
            .child(self.search_row(id, colors, window, cx))
            .child(self.weekly_saved(id, colors, theme, window, cx))
            .child(self.commands(id, colors, theme, window, cx))
            .child(self.automation_list(id, colors, theme, window, cx))
    }
}

/// The heights of a day's upper and lower pieces, in whole px: together up to 32 of `max` minutes.
fn bar_heights(day: &InboxSavedDay, max: f64) -> (f64, f64) {
    let total = data::js_round(day.minutes_saved / max * 32.).max(3.);
    let lower = data::js_round(total * (1. - day.assisted_ratio.clamp(0.2, 0.8))).max(2.);
    ((total - lower).max(1.), lower)
}

/// The icon of a command, 16px.
fn action_icon(icon: InboxActionIcon, color: Hsla) -> AnyElement {
    let lucide = |name: IconName| Icon::new(name).size(px(16.)).color(color).into_any_element();
    let drawn = |paths| PathIcon::stroked(paths, 2., px(16.), color).into_any_element();
    match icon {
        InboxActionIcon::Summary => drawn(TEXT_ALIGN_START),
        InboxActionIcon::Zap => lucide(IconName::Zap),
        InboxActionIcon::Draft => drawn(PENCIL),
        InboxActionIcon::Calendar => drawn(CALENDAR),
        InboxActionIcon::Sparkles => lucide(IconName::Sparkles),
    }
}

impl Render for InboxPulse {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.start();
        let id = ElementId::from(("inbox-pulse", cx.entity_id()));
        let theme = cx.theme().clone();
        let colors = Colors { dark: theme.is_dark() };
        let sm = is_sm(window);
        let measured = Measured::new(window, cx, child_id(&id, "bounds"));
        let side_by_side = measured.width(cx, SPLIT) >= SPLIT;

        let pulse =
            (self.layout != InboxPulseLayout::Commands).then(|| self.pulse_card(&id, sm, colors, &theme, window, cx));
        let commands =
            (self.layout != InboxPulseLayout::Pulse).then(|| self.command_card(&id, sm, colors, &theme, window, cx));

        let cards = match self.layout {
            InboxPulseLayout::Split => {
                // The columns are boxes without padding: a flex item's padding would add to its share of the width.
                let column = |card: Div| {
                    let column = div().min_w_0().child(card);
                    if side_by_side { column.flex_1() } else { column.w_full() }
                };
                div()
                    .w_full()
                    .flex()
                    .gap_4()
                    .map(|cards| {
                        if side_by_side {
                            cards.items_start()
                        } else {
                            cards.flex_col()
                        }
                    })
                    .children(pulse.map(column))
                    .children(commands.map(column))
            }
            _ => div()
                .mx_auto()
                .w_full()
                .max_w(px(380.))
                .children(pulse)
                .children(commands),
        };
        div()
            .id(id)
            .relative()
            .w_full()
            .font_family(theme.font_sans.clone())
            .child(measured.probe())
            .child(cards)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ↓ and ↑ wrap, and count from before the first command when the active one is filtered out.
    #[test]
    fn the_arrows_step_as_easyui_does() {
        assert_eq!(step(Some(3), 4, true), Some(0));
        assert_eq!(step(Some(0), 4, false), Some(3));
        assert_eq!(step(None, 4, true), Some(0));
        assert_eq!(step(None, 4, false), Some(2));
        assert_eq!(step(None, 1, false), Some(0));
        assert_eq!(step(None, 0, true), None);
    }

    // The heights easyui.site draws.
    #[test]
    fn the_bars_are_as_high_as_on_easyui() {
        let heights: Vec<_> = default_weekly_saved_days()
            .iter()
            .map(|day| bar_heights(day, 36.))
            .collect();
        assert_eq!(
            heights,
            [(6., 8.), (9., 10.), (9., 14.), (8., 9.), (15., 17.), (3., 4.), (2., 2.)]
        );
    }

    // The totals easyui.site shows under the clock.
    #[test]
    fn the_default_views_have_easyuis_mail() {
        let totals = default_inbox_views()
            .iter()
            .map(|view| {
                let hours = hours_of(view);
                (
                    hours.iter().map(|hour| hour.received).sum::<u32>(),
                    hours.iter().map(|hour| hour.replied).sum::<u32>(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(totals, [(118, 84), (103, 77)]);
    }
}
