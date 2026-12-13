//! EasyUI's Date Picker (<https://easyui.site/components/date-picker>): [`DatePicker`] and [`DateRangePicker`].
//!
//! ## Differences from EasyUI
//!
//! - The popover fades in and out without its `scale` (0.96 to 1 in, to 0.97 out): GPUI cannot scale a calendar's
//!   elements. It is drawn over the rest of the window, as `z-50` puts it.
//! - Dates show as `en-US` does (`Dec 13, 2026`), whatever the locale; see [`Calendar`](crate::Calendar).
//! - `className` is the picker's own [`Styled`] methods: they change its root, after its own styles.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, BoxShadow, ElementId, Entity, Hsla, IntoElement, MouseDownEvent, Refineable, RenderOnce, SharedString,
    StyleRefinement, Styled, Subscription, Window, deferred, div, point, prelude::*, px, relative,
};

use crate::Calendar;
use crate::calendar::{CalendarDate, CalendarMode, CalendarOptions, DateRange, calendar_options, format_medium};
use crate::card_canvas::{flag, hex, hexa, key, measure};
use crate::focus::{focus_from_key, focus_visible, is_focus_visible, outline};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Tween};
use crate::tailwind::{
    NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_700, NEUTRAL_800,
    NEUTRAL_900, NEUTRAL_950, TailwindText,
};
use crate::theme::ActiveTheme;

/// Which edge of the trigger the popover lines up with (`align`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePickerAlign {
    /// `"start"`: the left edges.
    #[default]
    Start,
    /// `"end"`: the right edges.
    End,
}

/// Where the popover opens (`side`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePickerSide {
    /// `"auto"`: below, or above when there is less than 340px below and at least that above, in a window at least
    /// 640px wide.
    #[default]
    Auto,
    /// `"bottom"`
    Bottom,
    /// `"top"`
    Top,
}

type SingleHandler = Rc<dyn Fn(&Option<CalendarDate>, &mut Window, &mut App)>;
type RangeHandler = Rc<dyn Fn(&DateRange, &mut Window, &mut App)>;

/// The builder methods of [`ShellProps`], for each type that has a `shell` field.
macro_rules! shell_methods {
    () => {
        /// The text shown while there is no date (`placeholder`).
        pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
            self.shell.placeholder = placeholder.into();
            self
        }

        /// Which edge of the trigger the popover lines up with (`align`).
        pub fn align(mut self, align: DatePickerAlign) -> Self {
            self.shell.align = align;
            self
        }

        /// Where the popover opens (`side`).
        pub fn side(mut self, side: DatePickerSide) -> Self {
            self.shell.side = side;
            self
        }

        /// Whether the trigger is dimmed and does nothing (`disabled`).
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.shell.disabled = disabled;
            self
        }
    };
}
use shell_methods;

/// A button showing a date, which opens a [`Calendar`](crate::Calendar) to pick it.
///
/// ```no_run
/// use egpui::{CalendarDate, DatePicker};
/// # fn view() -> impl gpui::IntoElement {
/// DatePicker::new("due").on_change(|date: &Option<CalendarDate>, _, _| println!("{date:?}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    options: CalendarOptions,
    value: Option<Option<CalendarDate>>,
    default_value: Option<CalendarDate>,
    on_change: Option<SingleHandler>,
    shell: ShellProps,
}

impl DatePicker {
    /// A picker with no date. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: CalendarOptions::default(),
            value: None,
            default_value: None,
            on_change: None,
            shell: ShellProps::new("Pick a date", 256.),
        }
    }

    calendar_options!();

    /// The date, kept by the parent (`value`).
    pub fn value(mut self, date: Option<CalendarDate>) -> Self {
        self.value = Some(date);
        self
    }

    /// The date at first, when the picker keeps its own (`defaultValue`).
    pub fn default_value(mut self, date: Option<CalendarDate>) -> Self {
        self.default_value = date;
        self
    }

    /// Runs `handler` with the date picked (`onChange`).
    pub fn on_change(mut self, handler: impl Fn(&Option<CalendarDate>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    shell_methods!();
}

/// A button showing a range of dates, which opens a [`Calendar`](crate::Calendar) to pick its two ends.
///
/// ```no_run
/// use egpui::{DateRange, DateRangePicker};
/// # fn view() -> impl gpui::IntoElement {
/// DateRangePicker::new("stay").on_change(|range: &DateRange, _, _| println!("{range:?}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct DateRangePicker {
    id: ElementId,
    options: CalendarOptions,
    value: Option<DateRange>,
    default_value: DateRange,
    on_change: Option<RangeHandler>,
    shell: ShellProps,
}

impl DateRangePicker {
    /// A picker with no range. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: CalendarOptions::default(),
            value: None,
            default_value: DateRange::default(),
            on_change: None,
            shell: ShellProps::new("Pick a range", 288.),
        }
    }

    calendar_options!();

    /// The range, kept by the parent (`value`).
    pub fn value(mut self, range: DateRange) -> Self {
        self.value = Some(range);
        self
    }

    /// The range at first, when the picker keeps its own (`defaultValue`).
    pub fn default_value(mut self, range: DateRange) -> Self {
        self.default_value = range;
        self
    }

    /// Runs `handler` with the range after each pick (`onChange`).
    pub fn on_change(mut self, handler: impl Fn(&DateRange, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    shell_methods!();
}

/// `PickerShell`'s props.
struct ShellProps {
    placeholder: SharedString,
    align: DatePickerAlign,
    side: DatePickerSide,
    disabled: bool,
    width: f32,
    style: StyleRefinement,
}

impl ShellProps {
    fn new(placeholder: &'static str, width: f32) -> Self {
        Self {
            placeholder: placeholder.into(),
            align: DatePickerAlign::Start,
            side: DatePickerSide::Auto,
            disabled: false,
            width,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for DatePicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.shell.style
    }
}

impl Styled for DateRangePicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.shell.style
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let default_value = self.default_value;
        let internal = window.use_keyed_state(key(&id, "value"), cx, move |_, _| default_value);
        let date = self.value.unwrap_or(*internal.read(cx));
        let text = date.map(format_medium);
        let (options, on_change, controlled) = (self.options, self.on_change, self.value.is_some());
        render_shell(id.clone(), text, self.shell, window, cx, move |close| {
            let mut calendar = Calendar::new(key(&id, "calendar"))
                .mode(CalendarMode::Single)
                .value(date)
                .on_change(move |date, window, cx| {
                    if !controlled {
                        internal.update(cx, |value, cx| {
                            *value = *date;
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(date, window, cx);
                    }
                    close(window, cx);
                });
            calendar.options = options;
            calendar
        })
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let default_value = self.default_value;
        let internal = window.use_keyed_state(key(&id, "value"), cx, move |_, _| default_value);
        let range = self.value.unwrap_or(*internal.read(cx));
        let text = range.from.map(|from| {
            let to = range.to.map_or_else(|| "…".to_string(), format_medium);
            format!("{} – {to}", format_medium(from))
        });
        let (options, on_change, controlled) = (self.options, self.on_change, self.value.is_some());
        render_shell(id.clone(), text, self.shell, window, cx, move |close| {
            let mut calendar = Calendar::new(key(&id, "calendar"))
                .mode(CalendarMode::Range)
                .range_value(range)
                .on_range_change(move |range, window, cx| {
                    if !controlled {
                        internal.update(cx, |value, cx| {
                            *value = *range;
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(range, window, cx);
                    }
                    if range.from.is_some() && range.to.is_some() {
                        close(window, cx);
                    }
                });
            calendar.options = options;
            calendar
        })
    }
}

/// `{ type: "spring", stiffness: 520, damping: 38, mass: 0.7 }`
const OPEN: Spring = Spring::new(520., 38., 0.7);
/// `exit: { transition: { duration: 0.1 } }`, framer-motion's ease for a duration without a type.
const CLOSE: Tween = Tween::ease_in_out(0.1);
/// The height `usePopover` wants for the popover when it chooses a side.
const POPOVER_H: f32 = 340.;

struct ShellState {
    open: bool,
    top: bool,
    /// Counts the delayed closes, so that only the last one closes.
    closes: u64,
}

type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// `usePopover`'s `keydown` listener on the document, which closes an open popover on Escape.
#[derive(Default)]
struct Listeners {
    _keys: Option<Subscription>,
    escape: Rc<RefCell<Option<Close>>>,
}

fn render_shell(
    id: ElementId,
    text: Option<String>,
    props: ShellProps,
    window: &mut Window,
    cx: &mut App,
    calendar: impl FnOnce(Close) -> Calendar,
) -> gpui::Stateful<gpui::Div> {
    let dark = cx.theme().is_dark();
    let state = window.use_keyed_state(key(&id, "shell"), cx, |_, _| ShellState {
        open: false,
        top: false,
        closes: 0,
    });
    // The root's handle tells whether the focus is inside the picker; the trigger's `<button>` is the tab stop.
    let focus = window
        .use_keyed_state(key(&id, "focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let trigger_focus = window
        .use_keyed_state(key(&id, "trigger-focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
        .tab_stop(!props.disabled);
    let trigger_ring = !props.disabled && is_focus_visible(&trigger_focus, window, cx);
    let (open, top) = {
        let state = state.read(cx);
        (state.open, state.top)
    };
    let (hovered, hover) = flag(window, cx, key(&id, "trigger-hover"));
    let (root_bounds, root_probe) = measure(window, cx, key(&id, "root-bounds"));
    let (popover_bounds, popover_probe) = measure(window, cx, key(&id, "popover-bounds"));

    let hover_light = motion::animate(
        window,
        cx,
        key(&id, "hover-light"),
        if hovered && !props.disabled { 1. } else { 0. },
        Tween::TAILWIND,
    );
    let open_light = motion::animate(
        window,
        cx,
        key(&id, "open-light"),
        if open { 1. } else { 0. },
        Tween::TAILWIND,
    );
    let popover = motion::animate_from(
        window,
        cx,
        key(&id, "popover"),
        0.,
        if open { 1. } else { 0. },
        if open {
            motion::Transition::from(OPEN)
        } else {
            CLOSE.into()
        },
    );

    let tone = |light: u32, dark_tone: u32| hex(if dark { dark_tone } else { light });
    let border: Hsla = motion::mix_css(
        motion::mix_css(
            tone(NEUTRAL_200, NEUTRAL_800),
            tone(NEUTRAL_300, NEUTRAL_700),
            hover_light,
        ),
        tone(NEUTRAL_400, NEUTRAL_600),
        open_light,
    );
    let ground = if dark { hex(NEUTRAL_950) } else { hex(0xffffff) };

    let trigger = {
        let state = state.clone();
        let mut trigger = div()
            .id(key(&id, "trigger"))
            .relative()
            .flex()
            .h_10()
            .w_full()
            .items_center()
            .gap_2p5()
            .rounded(px(14.))
            .border_1()
            .border_color(border)
            .bg(ground)
            .px_3()
            .tw_text_sm()
            .child(Icon::new(IconName::CalendarDays).size(px(16.)).color(hex(NEUTRAL_400)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(match (text.is_some(), dark) {
                        (true, true) => hex(NEUTRAL_100),
                        (true, false) => hex(NEUTRAL_900),
                        (false, true) => hex(NEUTRAL_500),
                        (false, false) => hex(NEUTRAL_400),
                    })
                    .child(SharedString::from(
                        text.unwrap_or_else(|| props.placeholder.to_string()),
                    )),
            );
        if props.disabled {
            trigger = trigger.opacity(0.5);
        } else {
            let preferred = props.side;
            trigger = trigger
                .on_hover(move |hovered, _, cx| hover.set(*hovered, cx))
                .on_click(move |_, window, cx| {
                    let viewport = window.viewport_size();
                    let top = match preferred {
                        DatePickerSide::Top => true,
                        DatePickerSide::Bottom => false,
                        _ if f32::from(viewport.width) < 640. => false,
                        _ => root_bounds.is_some_and(|bounds| {
                            let below = f32::from(viewport.height - bounds.bottom());
                            below < POPOVER_H && f32::from(bounds.top()) >= POPOVER_H
                        }),
                    };
                    state.update(cx, |state, cx| {
                        state.open = !state.open;
                        if state.open {
                            state.top = top;
                        }
                        cx.notify();
                    });
                });
            trigger = trigger.track_focus(&trigger_focus).when(trigger_ring, |trigger| {
                // `focus-visible:ring-2`, and the page's outline, which `outline-none` does not take away.
                let ring = if dark {
                    hexa(NEUTRAL_600, 0.5)
                } else {
                    hexa(NEUTRAL_400, 0.4)
                };
                trigger
                    .child(outline(px(14.), 2., 0., ring))
                    .child(focus_visible(px(14.), cx.theme().indicator_active))
            });
        }
        trigger
    };

    let close: Close = {
        let state = state.clone();
        let (focus, trigger_focus) = (focus.clone(), trigger_focus.clone());
        Rc::new(move |window: &mut Window, cx: &mut App| {
            let ticket = state.update(cx, |state, _| {
                state.closes += 1;
                state.closes
            });
            let (state, focus, trigger_focus) = (state.clone(), focus.clone(), trigger_focus.clone());
            // A brief beat so that the selection's pill lands before the popover closes.
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(160)).await;
                    let _ = cx.update(|window, cx| {
                        let last = state.update(cx, |state, cx| {
                            let last = state.closes == ticket;
                            if last {
                                state.open = false;
                                cx.notify();
                            }
                            last
                        });
                        if last && (window.focused(cx).is_none() || focus.contains_focused(window, cx)) {
                            // `triggerRef.current?.focus()` matches `:focus-visible` when the day was picked from the
                            // keyboard, as the focus it moves from did.
                            let from_key = window
                                .focused(cx)
                                .is_some_and(|focused| is_focus_visible(&focused, window, cx));
                            if from_key {
                                focus_from_key(&trigger_focus, window, cx);
                            } else {
                                window.focus(&trigger_focus);
                            }
                        }
                    });
                })
                .detach();
        })
    };

    let mut root = div()
        .id(id.clone())
        .track_focus(&focus)
        .relative()
        .w(px(props.width))
        .max_w_full()
        .child(root_probe)
        .child(trigger);
    root.style().refine(&props.style);

    if open || popover > 0. {
        let mut layer = div()
            .absolute()
            .w(px(7. * 36. + 24. + 2.))
            .rounded(px(19.6))
            .border_1()
            .border_color(tone(NEUTRAL_200, NEUTRAL_800))
            .bg(ground)
            .opacity(popover.clamp(0., 1.))
            .shadow(shadow_lg(if dark {
                hexa(0x000000, 0.4)
            } else {
                hexa(NEUTRAL_900, 0.05)
            }))
            .child(popover_probe)
            .child(calendar(close));
        layer = if top {
            layer.bottom(relative(1.)).mb_2()
        } else {
            layer.top(relative(1.)).mt_2()
        };
        layer = match props.align {
            DatePickerAlign::End => layer.right_0(),
            _ => layer.left_0(),
        };
        root = root.child(deferred(layer).with_priority(1));
    }

    // Escape anywhere closes the open popover and gives the trigger the focus back, from the key.
    let listeners = window.use_keyed_state(key(&id, "listeners"), cx, |_, _| Listeners::default());
    if listeners.read(cx)._keys.is_none() {
        let (slot, own_window) = (listeners.read(cx).escape.clone(), window.window_handle());
        let subscription = cx.observe_keystrokes(move |event, window, cx| {
            if window.window_handle() != own_window || event.keystroke.key != "escape" {
                return;
            }
            let escape = slot.borrow().clone();
            if let Some(escape) = escape {
                escape(window, cx);
            }
        });
        listeners.update(cx, |listeners, _| listeners._keys = Some(subscription));
    }
    let escape: Option<Close> = open.then(|| {
        let state = state.clone();
        Rc::new(move |window: &mut Window, cx: &mut App| {
            close_now(&state, cx);
            focus_from_key(&trigger_focus, window, cx);
        }) as Close
    });
    *listeners.read(cx).escape.borrow_mut() = escape;

    let outside = state.clone();
    root.on_mouse_down_out(move |event: &MouseDownEvent, _, cx| {
        let inside = popover_bounds.is_some_and(|bounds| bounds.contains(&event.position));
        if !inside && outside.read(cx).open {
            close_now(&outside, cx);
        }
    })
}

fn close_now(state: &Entity<ShellState>, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.open = false;
        state.closes += 1;
        cx.notify();
    });
}

/// Tailwind's `shadow-lg` in `color`.
fn shadow_lg(color: Hsla) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color,
            offset: point(px(0.), px(10.)),
            blur_radius: px(15.),
            spread_radius: px(-3.),
        },
        BoxShadow {
            color,
            offset: point(px(0.), px(4.)),
            blur_radius: px(6.),
            spread_radius: px(-4.),
        },
    ]
}
