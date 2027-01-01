// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Context Meter (<https://easyui.site/components/context-meter>).
//!
//! # Differences from EasyUI
//!
//! - The card shows no ring, at rest or under the pointer, as on easyui.site: its `ring-1` is a box shadow, which the
//!   inline `boxShadow` replaces.
//! - The number's `tracking-[-0.035em]` is drawn by `text::TrackedText`: GPUI has no letter spacing. Its row's
//!   `items-baseline` is laid out with the margins `text::baseline_margins` gives.
//! - A segment under the pointer is 1.3 times as high (`scaleY`) with ends of half its new height: CSS stretches the
//!   ends of the segment at rest, which come out a little flatter.
//! - The Compact button's `active:scale-[0.96]` draws its ground, ring, icon and label 0.96 as large: GPUI has no
//!   transform. It comes and goes at once, as on easyui.site, whose `transition` does not name `scale`.
//! - `role="progressbar"` with its values and its text for screen readers, the `aria-label`s, `aria-pressed` and
//!   `className` are left out: EGPUI fills no accessibility tree.
//! - `prefers-reduced-motion` is not read: turn the motion off with [`ContextMeter::animated`].

use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, FocusHandle, FontWeight, HoverListenerMode, Hsla, IntoElement, ParentElement, RenderOnce,
    SharedString, Stateful, Styled, Window, div, prelude::*, px, relative,
};

use crate::chart::{self, button_ring, card_ground, card_shadow, hex, js_round, key, pick};
use crate::focus::{self, keyed_focus};
use crate::motion::{self, Easing, Spring, Tween};
use crate::path_icon::PathIcon;
use crate::pointer::Pointer;
use crate::pressable::{self, ACTIVE_KEYS};
use crate::tailwind::{
    AMBER_400, AMBER_500, AMBER_600, NEUTRAL_50, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500,
    NEUTRAL_600, NEUTRAL_700, NEUTRAL_900, ROSE_400, ROSE_500, ROSE_600, TailwindText, WHITE,
};
use crate::text::{self, baseline, baseline_margins};
use crate::theme::{ActiveTheme, Theme};
use crate::truncate::truncated;

/// The colors of the categories that give none, in order.
const PALETTE: [u32; 6] = [0x6d7cff, 0x34d1bf, 0xffb44c, 0xa78bfa, 0xff6b8b, 0x5ac8fa];

/// `CompactIcon`, its 16 by 16 view box drawn on [`PathIcon`]'s 24 by 24.
const COMPACT_ICON: &[&str] = &[
    "M8.25 3.75v4.5h-4.5",
    "M15.75 20.25v-4.5h4.5",
    "M3.75 8.25l4.5-4.5",
    "M20.25 15.75l-4.5 4.5",
];
/// Its `strokeWidth` of 1.6, on the 24 by 24 view box.
const COMPACT_ICON_STROKE: f32 = 2.4;

/// The spring of the bar's segments.
const SEGMENT: Spring = Spring::new(260., 28., 0.75);
/// The headline number rolling to another.
const NUMBER: Tween = Tween::new(0.45, Easing::CubicBezier(0.23, 1., 0.32, 1.));

/// The key of the block of the remaining capacity.
const FREE: &str = "__free__";
/// The key of the only segment of a meter without a breakdown.
const USED: &str = "__used__";

/// A category of the tokens in a [`ContextMeter`]: a segment of its bar and a row under it.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextMeterBreakdownItem {
    id: Option<SharedString>,
    label: SharedString,
    tokens: f64,
    color: Option<Hsla>,
}

impl ContextMeterBreakdownItem {
    /// `tokens` tokens of the category named `label`.
    pub fn new(label: impl Into<SharedString>, tokens: f64) -> Self {
        Self {
            id: None,
            label: label.into(),
            tokens,
            color: None,
        }
    }

    /// Names the category between frames, so that it moves to its new size (its label and its place by default).
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The color of its segment and its dot (one of the meter's palette by default).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// The percentages of the context at which a [`ContextMeter`] turns amber and red.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContextMeterThresholds {
    /// From this percentage on it is amber (70 by default).
    pub warning: f64,
    /// From this percentage on it is red (90 by default).
    pub critical: f64,
}

impl Default for ContextMeterThresholds {
    fn default() -> Self {
        Self {
            warning: 70.,
            critical: 90.,
        }
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// How full an AI model's context window is: the tokens used, a bar of what they are and what is left, and a row for
/// each category. Hovering or focusing a segment or a row reads it at the top; clicking it keeps it there.
///
/// ```no_run
/// use egpui::{ContextMeter, ContextMeterBreakdownItem};
/// # fn view() -> impl gpui::IntoElement {
/// ContextMeter::new("context")
///     .breakdown(vec![
///         ContextMeterBreakdownItem::new("Chat", 96_400.),
///         ContextMeterBreakdownItem::new("Files", 42_800.),
///     ])
///     .on_compact(|_, _| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct ContextMeter {
    id: ElementId,
    used: Option<f64>,
    default_used: f64,
    total: f64,
    label: SharedString,
    model: Option<SharedString>,
    breakdown: Vec<ContextMeterBreakdownItem>,
    compact_label: SharedString,
    on_compact: Option<Handler>,
    compact_disabled: bool,
    show_remaining: bool,
    thresholds: ContextMeterThresholds,
    animated: bool,
}

impl ContextMeter {
    /// A meter of a context of 200,000 tokens, none of them used. `id` keeps what is read and pinned between frames.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            used: None,
            default_used: 0.,
            total: 200_000.,
            label: "Context".into(),
            model: None,
            breakdown: Vec::new(),
            compact_label: "Compact".into(),
            on_compact: None,
            compact_disabled: false,
            show_remaining: true,
            thresholds: ContextMeterThresholds::default(),
            animated: true,
        }
    }

    /// The tokens used (the sum of the breakdown by default). A breakdown of more is scaled down to it.
    pub fn used(mut self, used: f64) -> Self {
        self.used = Some(used);
        self
    }

    /// The tokens used when neither [`ContextMeter::used`] nor a breakdown is given.
    pub fn default_used(mut self, used: f64) -> Self {
        self.default_used = used;
        self
    }

    /// How many tokens the context holds (200,000 by default).
    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }

    /// The title at the top left (`Context` by default).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The name of the model, in a badge beside the title.
    pub fn model(mut self, model: impl Into<SharedString>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// What the tokens are, each a segment of the bar and a row. Those without a label or tokens are left out.
    pub fn breakdown(mut self, breakdown: Vec<ContextMeterBreakdownItem>) -> Self {
        self.breakdown = breakdown;
        self
    }

    /// The label of the button at the top right (`Compact` by default).
    pub fn compact_label(mut self, label: impl Into<SharedString>) -> Self {
        self.compact_label = label.into();
        self
    }

    /// Shows the button at the top right, and runs `handler` when it is clicked.
    pub fn on_compact(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_compact = Some(Rc::new(handler));
        self
    }

    /// Disables the button at the top right. The segments and the rows can still be read.
    pub fn compact_disabled(mut self, disabled: bool) -> Self {
        self.compact_disabled = disabled;
        self
    }

    /// Whether the bar ends with a block of the remaining capacity (by default it does).
    pub fn show_remaining(mut self, show: bool) -> Self {
        self.show_remaining = show;
        self
    }

    /// The percentages at which the meter turns amber and red (70 and 90 by default).
    pub fn thresholds(mut self, thresholds: ContextMeterThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// Whether the number and the segments move to their new values (by default they do).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

/// `formatCompactTokens`: `950`, `42.8K`, `200K`, `1.2M`.
fn format_tokens(tokens: f64) -> String {
    let safe = if tokens.is_finite() { tokens.max(0.) } else { 0. };
    if safe >= 1_000_000. {
        let value = safe / 1_000_000.;
        if value.fract() == 0. {
            format!("{value}M")
        } else {
            format!("{}M", one_decimal(value))
        }
    } else if safe >= 1000. {
        let value = safe / 1000.;
        let round = js_round(value);
        if (value - round).abs() < 0.05 {
            format!("{round}K")
        } else {
            format!("{}K", one_decimal(value))
        }
    } else {
        format!("{}", js_round(safe))
    }
}

/// JavaScript's `toFixed(1)` of a number that is not negative: from its exact value, as Rust writes it, with a tie
/// (only a quarter can be one) rounded up where Rust rounds it to even.
pub(crate) fn one_decimal(value: f64) -> String {
    let tie = value.fract() == 0.25;
    format!("{:.1}", if tie { value + 0.01 } else { value })
}

/// How full the context is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Neutral,
    Warning,
    Critical,
}

/// A segment of the bar.
#[derive(Clone, Debug, PartialEq)]
struct Segment {
    key: SharedString,
    label: SharedString,
    /// Its tokens, scaled down when the breakdown is more than what is used.
    tokens: f64,
    /// The percentage of the context they take.
    percent: f64,
    color: Hsla,
}

/// The numbers of the meter, worked out from its props.
struct Usage {
    total: f64,
    used: f64,
    remaining: f64,
    used_percent: f64,
    remaining_percent: f64,
    tone: Tone,
    segments: Vec<Segment>,
    /// Whether the segments are those of the breakdown, which have rows.
    has_breakdown: bool,
}

impl Usage {
    fn new(meter: &ContextMeter) -> Self {
        let total = if meter.total.is_finite() && meter.total > 0. {
            meter.total
        } else {
            0.
        };
        let percent = |tokens: f64| if total > 0. { tokens / total * 100. } else { 0. };
        let items: Vec<&ContextMeterBreakdownItem> = meter
            .breakdown
            .iter()
            .filter(|item| item.tokens.is_finite() && item.tokens > 0. && !item.label.trim().is_empty())
            .collect();
        let sum: f64 = items.iter().map(|item| item.tokens).sum();
        let used = match meter.used.filter(|used| used.is_finite()) {
            Some(used) => used,
            None if !items.is_empty() => sum,
            None if meter.default_used.is_finite() => meter.default_used,
            None => 0.,
        }
        .max(0.)
        .min(total);
        let used_percent = percent(used);
        let warning = meter.thresholds.warning.clamp(0., 100.);
        let critical = meter.thresholds.critical.clamp(0., 100.).max(warning);
        let tone = if used_percent >= critical {
            Tone::Critical
        } else if used_percent >= warning {
            Tone::Warning
        } else {
            Tone::Neutral
        };
        let scale = if sum > used { used / sum } else { 1. };
        let has_breakdown = !items.is_empty();
        let segments = if has_breakdown {
            items
                .into_iter()
                .enumerate()
                .map(|(index, item)| Segment {
                    key: item
                        .id
                        .clone()
                        .unwrap_or_else(|| format!("{}-{index}", item.label).into()),
                    label: item.label.trim().to_string().into(),
                    tokens: item.tokens * scale,
                    percent: percent(item.tokens * scale),
                    color: item.color.unwrap_or_else(|| hex(PALETTE[index % PALETTE.len()])),
                })
                .collect()
        } else if used > 0. {
            vec![Segment {
                key: USED.into(),
                label: "Used".into(),
                tokens: used,
                percent: used_percent,
                color: hex(match tone {
                    Tone::Critical => 0xff6b8b,
                    Tone::Warning => 0xffb44c,
                    Tone::Neutral => 0x6d7cff,
                }),
            }]
        } else {
            Vec::new()
        };
        let remaining = (total - used).max(0.);
        Self {
            total,
            used,
            remaining,
            used_percent,
            remaining_percent: percent(remaining),
            tone,
            segments,
            has_breakdown,
        }
    }
}

/// A button of the meter that reads a segment.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Part {
    /// The segment of this key in the bar, or the remaining capacity ([`FREE`]).
    Bar(SharedString),
    /// The row of the segment of this key.
    Row(SharedString),
}

impl Part {
    fn segment(&self) -> &SharedString {
        match self {
            Part::Bar(key) | Part::Row(key) => key,
        }
    }

    fn id(&self, meter: &ElementId) -> ElementId {
        match self {
            Part::Bar(segment) => key(meter, format!("bar-{segment}")),
            Part::Row(segment) => key(meter, format!("row-{segment}")),
        }
    }
}

/// What the meter reads: EasyUI's `hoveredKey` and `pinnedKey`, and what last set the first.
#[derive(Default)]
struct Reading {
    hovered: Option<SharedString>,
    pinned: Option<SharedString>,
    /// The part the pointer is over.
    over: Option<Part>,
    /// The part that had the focus when the meter was last drawn.
    focused: Option<Part>,
}

impl Reading {
    /// `onMouseEnter` and `onMouseLeave` of `part`. GPUI tells the parts in the order they are drawn, so the one the
    /// pointer left may hear of it after the one it went to: that one's reading stays.
    fn point(&mut self, part: &Part, over: bool) {
        if over {
            self.hovered = Some(part.segment().clone());
            self.over = Some(part.clone());
        } else if self.over.as_ref() == Some(part) {
            self.hovered = None;
            self.over = None;
        }
    }

    /// `onFocus` and `onBlur`: the focus is on `part` now.
    fn focus(&mut self, part: Option<Part>) {
        if self.focused != part {
            self.hovered = part.as_ref().map(|part| part.segment().clone());
            self.focused = part;
        }
    }

    /// `togglePin`.
    fn toggle_pin(&mut self, segment: &SharedString) {
        self.pinned = if self.pinned.as_ref() == Some(segment) {
            None
        } else {
            Some(segment.clone())
        };
    }

    fn active(&self) -> Option<&SharedString> {
        self.hovered.as_ref().or(self.pinned.as_ref())
    }
}

/// Makes `element` the button of `part`: hovering, focusing and clicking it read its segment.
fn reads(
    element: Stateful<gpui::Div>,
    part: &Part,
    focus: &FocusHandle,
    state: &Entity<Reading>,
) -> Stateful<gpui::Div> {
    let (hover_state, hover_part) = (state.clone(), part.clone());
    let (click_state, segment) = (state.clone(), part.segment().clone());
    element
        .cursor_pointer()
        .track_focus(focus)
        // The pointer stays over a part through key presses, as in a browser.
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(move |over, _, cx| {
            hover_state.update(cx, |state, cx| {
                state.point(&hover_part, *over);
                cx.notify();
            })
        })
        .on_click(move |_, _, cx| {
            click_state.update(cx, |state, cx| {
                state.toggle_pin(&segment);
                cx.notify();
            })
        })
}

/// The ring of `focus-visible:ring-2` around a box with corners of `radius`.
fn focus_ring(theme: &Theme, radius: gpui::Pixels) -> gpui::Div {
    let chart::Ring::Outside(width, color) = button_ring(theme);
    focus::outline(radius, width, 0., color)
}

impl RenderOnce for ContextMeter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let id = self.id.clone();
        let usage = Usage::new(&self);
        let state = window.use_keyed_state(key(&id, "reading"), cx, |_, _| Reading::default());

        let bars = usage.segments.iter().map(|segment| Part::Bar(segment.key.clone()));
        let free = (self.show_remaining && usage.remaining_percent > 0.2).then(|| Part::Bar(FREE.into()));
        let rows = usage
            .segments
            .iter()
            .filter(|_| usage.has_breakdown)
            .map(|segment| Part::Row(segment.key.clone()));
        let parts: Vec<(Part, FocusHandle)> = bars
            .chain(free.clone())
            .chain(rows)
            .map(|part| {
                let focus = keyed_focus(window, cx, key(&part.id(&id), "focus"), true);
                (part, focus)
            })
            .collect();
        let focused = parts
            .iter()
            .find(|(_, focus)| focus.is_focused(window))
            .map(|(part, _)| part.clone());
        let (active, pinned, over) = state.update(cx, |state, _| {
            state.focus(focused);
            (state.active().cloned(), state.pinned.clone(), state.over.clone())
        });
        let focus_of = |part: &Part| {
            parts
                .iter()
                .find(|(other, _)| other == part)
                .map(|(_, focus)| focus.clone())
                .expect("every part has a focus handle")
        };

        let reading_free = active.as_deref() == Some(FREE);
        let read = usage
            .segments
            .iter()
            .find(|segment| Some(&segment.key) == active.as_ref());
        let (tokens, about, summary) = match read {
            Some(segment) => (
                segment.tokens,
                format!("{} · {}%", segment.label, js_round(segment.percent)),
                format!("{}% of used", js_round(segment.tokens / usage.used.max(1.) * 100.)),
            ),
            None => (
                if reading_free { usage.remaining } else { usage.used },
                if reading_free {
                    format!("free · {}%", js_round(usage.remaining_percent))
                } else {
                    format!("/ {}", format_tokens(usage.total))
                },
                format!("{} free", format_tokens(usage.remaining)),
            ),
        };
        let shown = if self.animated {
            let moved = motion::animate(window, cx, key(&id, "tokens"), tokens as f32, NUMBER);
            if moved == tokens as f32 { tokens } else { moved.into() }
        } else {
            tokens
        };

        // `text-neutral-500 dark:text-neutral-400`
        let quiet = pick(&theme, NEUTRAL_500, NEUTRAL_400);
        let (tone_text, tone_ground) = match usage.tone {
            Tone::Critical => (pick(&theme, ROSE_600, ROSE_400), hex(ROSE_500).opacity(0.1)),
            Tone::Warning => (pick(&theme, AMBER_600, AMBER_400), hex(AMBER_500).opacity(0.1)),
            Tone::Neutral => (
                pick(&theme, NEUTRAL_600, NEUTRAL_400),
                if dark { chart::white(0.06) } else { chart::black(0.045) },
            ),
        };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(quiet)
                            .child(self.label.clone()),
                    )
                    .children(
                        self.model
                            .as_ref()
                            .map(|model| model.trim().to_string())
                            .filter(|model| !model.is_empty())
                            .map(|model| {
                                truncated(model)
                                    .rounded(theme.rounded_md())
                                    .bg(if dark { chart::white(0.07) } else { chart::black(0.045) })
                                    .px_1p5()
                                    .py_0p5()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(pick(&theme, NEUTRAL_600, NEUTRAL_300))
                            }),
                    )
                    .child(
                        div()
                            .flex_none()
                            .rounded_full()
                            .bg(tone_ground)
                            .px_2()
                            .py_0p5()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .tw_tabular_nums()
                            .text_color(tone_text)
                            .child(format!("{}%", js_round(usage.used_percent))),
                    ),
            )
            .children(self.on_compact.clone().map(|on_compact| {
                compact_button(
                    window,
                    cx,
                    &key(&id, "compact"),
                    self.compact_label.clone(),
                    self.compact_disabled,
                    on_compact,
                )
            }));

        // `items-baseline`: a 28px number on a 28px line, 12.5px words on an 18.75px line and 12px ones on an 18px line.
        let [number_top, about_top, summary_top] =
            baseline_margins([baseline(28., 28.), baseline(12.5, 18.75), baseline(12., 18.)]);
        let hero = div()
            .mt(px(10.))
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_1p5()
                    .child(
                        text::tracked(&format_tokens(shown), 28., -0.035)
                            .mt(number_top)
                            .line_height(px(28.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tw_tabular_nums()
                            .text_color(pick(&theme, NEUTRAL_900, NEUTRAL_50)),
                    )
                    .child(
                        div()
                            .mt(about_top)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_size(px(12.5))
                            .text_color(quiet)
                            .children(read.map(|segment| dot(segment.color)))
                            .child(div().tw_tabular_nums().child(about)),
                    ),
            )
            .child(
                div()
                    .mt(summary_top)
                    .flex_none()
                    .text_size(px(12.))
                    .tw_tabular_nums()
                    .text_color(pick(&theme, NEUTRAL_400, NEUTRAL_500))
                    .child(summary),
            );

        let animated = self.animated;
        let moved = |window: &mut Window, cx: &mut App, part: &ElementId, name: &'static str, target: f32| {
            if animated {
                motion::animate(window, cx, key(part, name), target, SEGMENT)
            } else {
                target
            }
        };
        let mut bar = div().mt(px(14.)).flex().h(px(10.)).w_full().items_stretch().gap_1();
        for segment in &usage.segments {
            let part = Part::Bar(segment.key.clone());
            let part_id = part.id(&id);
            let is_active = active.as_ref() == Some(&segment.key);
            let dimmed = active.is_some() && !is_active;
            let grow = moved(window, cx, &part_id, "grow", segment.percent.max(0.5) as f32);
            let opacity = moved(window, cx, &part_id, "opacity", if dimmed { 0.3 } else { 1. });
            let scale = moved(
                window,
                cx,
                &part_id,
                "scale",
                if is_active && animated { 1.3 } else { 1. },
            );
            let focus = focus_of(&part);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            bar = bar.child(
                bar_slot(grow, 5.).child(
                    reads(pressable::scaled_xy(1., scale).id(part_id), &part, &focus, &state)
                        .rounded_full()
                        .bg(segment.color)
                        .opacity(opacity)
                        .when(focus_visible, |bar| bar.child(focus_ring(&theme, px(5. * scale)))),
                ),
            );
        }
        if let Some(part) = &free {
            let part_id = part.id(&id);
            let dimmed = active.is_some() && !reading_free;
            let grow = moved(window, cx, &part_id, "grow", usage.remaining_percent.max(1.) as f32);
            let opacity = moved(window, cx, &part_id, "opacity", if dimmed { 0.45 } else { 1. });
            let hovered = over.as_ref() == Some(part);
            // `transition-colors`
            let ground = motion::transition_color(
                window,
                cx,
                key(&part_id, "ground"),
                match (dark, hovered) {
                    (true, false) => chart::white(0.08),
                    (true, true) => chart::white(0.14),
                    (false, false) => chart::black(0.06),
                    (false, true) => chart::black(0.1),
                },
                Tween::TAILWIND,
            );
            let focus = focus_of(part);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            bar = bar.child(
                bar_slot(grow, 8.).child(
                    reads(pressable::scaled(1.).id(part_id), part, &focus, &state)
                        .rounded_full()
                        .bg(ground)
                        .opacity(opacity)
                        .when(focus_visible, |bar| bar.child(focus_ring(&theme, px(5.)))),
                ),
            );
        }

        let rows = usage.has_breakdown.then(|| {
            div()
                .mt(px(14.))
                .grid()
                .grid_cols(2)
                .gap_x_2()
                .gap_y_1()
                .border_t_1()
                .border_color(if dark { chart::white(0.06) } else { chart::black(0.05) })
                .pt_3()
                .children(usage.segments.iter().map(|segment| {
                    let part = Part::Row(segment.key.clone());
                    let part_id = part.id(&id);
                    let dimmed = active.is_some() && active.as_ref() != Some(&segment.key);
                    let ground = if over.as_ref() == Some(&part) {
                        if dark { chart::white(0.06) } else { chart::black(0.04) }
                    } else if pinned.as_ref() == Some(&segment.key) {
                        if dark { chart::white(0.07) } else { chart::black(0.045) }
                    } else {
                        gpui::transparent_black()
                    };
                    // `transition-[background-color,opacity] duration-150`
                    let ground = motion::transition_color(window, cx, key(&part_id, "ground"), ground, Tween::TAILWIND);
                    let opacity = motion::animate(
                        window,
                        cx,
                        key(&part_id, "opacity"),
                        if dimmed { 0.45 } else { 1. },
                        Tween::TAILWIND,
                    );
                    let focus = focus_of(&part);
                    let focus_visible = focus::is_focus_visible(&focus, window, cx);
                    reads(div().id(part_id), &part, &focus, &state)
                        .relative()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .rounded(theme.rounded_lg())
                        .bg(ground)
                        .px_2()
                        .py_1()
                        .text_size(px(12.))
                        .opacity(opacity)
                        .child(
                            div()
                                .flex()
                                .min_w_0()
                                .items_center()
                                .gap_1p5()
                                .child(dot(segment.color))
                                .child(truncated(segment.label.clone()).text_color(pick(
                                    &theme,
                                    NEUTRAL_600,
                                    NEUTRAL_300,
                                ))),
                        )
                        .child(
                            div()
                                .flex_none()
                                .font_weight(FontWeight::MEDIUM)
                                .tw_tabular_nums()
                                .text_color(pick(&theme, NEUTRAL_900, NEUTRAL_100))
                                .child(format_tokens(segment.tokens)),
                        )
                        .when(focus_visible, |row| row.child(focus_ring(&theme, theme.rounded_lg())))
                }))
        });

        let leave_state = state.clone();
        div()
            .id(id)
            .w_full()
            .max_w(px(360.))
            .rounded(theme.rounded_2xl())
            .bg(card_ground(&theme))
            .p_4()
            .line_height(relative(1.5))
            .shadow(card_shadow(18., 36., -28., 0.2))
            // `onMouseLeave={() => setHoveredKey(null)}`
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |over, _, cx| {
                if !over {
                    leave_state.update(cx, |state, cx| {
                        state.hovered = None;
                        state.over = None;
                        cx.notify();
                    })
                }
            })
            .child(header)
            .child(hero)
            .child(bar)
            .children(rows)
    }
}

/// The dot of a segment's color, 6px.
fn dot(color: Hsla) -> gpui::Div {
    div().flex_none().size(px(6.)).rounded_full().bg(color)
}

/// The place of a segment in the bar: `grow` parts of its width, and at least `min` px.
fn bar_slot(grow: f32, min: f32) -> gpui::Div {
    div()
        .relative()
        .flex_grow(grow)
        .flex_shrink_1()
        .flex_basis(px(0.))
        .min_w(px(min))
}

/// The button at the top right.
fn compact_button(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    label: SharedString,
    disabled: bool,
    on_click: Handler,
) -> impl IntoElement + use<> {
    let theme = cx.theme().clone();
    let dark = theme.is_dark();
    let focus = keyed_focus(window, cx, key(id, "focus"), !disabled);
    if disabled && focus.is_focused(window) {
        focus::leave(window, cx);
    }
    let pointer = Pointer::of(window, cx, id);
    let held = pressable::key_press(window, cx, id, "key-press", &focus);
    let hovered = pointer.hovered && !disabled;
    let pressed = (pointer.pressed || *held.read(cx)) && !disabled;
    // `transition-[background-color,transform,opacity] duration-150`: the text's color changes at once.
    let ground = motion::transition_color(
        window,
        cx,
        key(id, "ground"),
        match (dark, hovered) {
            (true, false) => chart::white(0.06),
            (true, true) => chart::white(0.11),
            (false, false) => chart::black(0.04),
            (false, true) => chart::black(0.08),
        },
        Tween::TAILWIND,
    );
    let opacity = motion::animate(
        window,
        cx,
        key(id, "opacity"),
        if disabled { 0.45 } else { 1. },
        Tween::TAILWIND,
    );
    let color = match (dark, hovered) {
        (true, false) => hex(NEUTRAL_200),
        (true, true) => hex(WHITE),
        (false, false) => hex(NEUTRAL_700),
        (false, true) => hex(NEUTRAL_900),
    };
    let scale = if pressed { 0.96 } else { 1. };
    let content = |scale: f32| {
        div()
            .flex()
            .items_center()
            .gap(px(6. * scale))
            .text_size(px(12. * scale))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(PathIcon::stroked(
                COMPACT_ICON,
                COMPACT_ICON_STROKE,
                px(12. * scale),
                color,
            ))
            .child(label.clone())
    };
    let radius = theme.rounded_lg() * scale;
    // `ring-1 ring-black/[0.06] dark:ring-white/[0.08]`, which the ring of `focus-visible` replaces.
    let (ring_width, ring_color) = if focus::is_focus_visible(&focus, window, cx) {
        let chart::Ring::Outside(width, color) = button_ring(&theme);
        (width, color)
    } else {
        (1., if dark { chart::white(0.08) } else { chart::black(0.06) })
    };
    let button = div()
        .id(id.clone())
        .relative()
        .flex()
        .flex_none()
        .h(px(28.))
        .items_center()
        .px_2p5()
        .text_color(color)
        .opacity(opacity)
        .track_focus(&focus)
        // The button's size: what shows is the layer over it, which `active:scale-[0.96]` scales.
        .child(content(1.).invisible())
        .child(
            pressable::scaled(scale)
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .bg(ground)
                .child(content(scale))
                .child(focus::outline(radius, ring_width * scale, 0., ring_color)),
        );
    pressable::track_key_press(pointer.track(button), &held, ACTIVE_KEYS).when(!disabled, |button| {
        button
            .cursor_pointer()
            .on_click(move |_, window, cx| on_click(window, cx))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &'static str, tokens: f64) -> ContextMeterBreakdownItem {
        ContextMeterBreakdownItem::new(label, tokens)
    }

    #[test]
    fn tokens_read_as_easyui_writes_them() {
        for (tokens, text) in [
            (0., "0"),
            (949.5, "950"),
            (1000., "1K"),
            (175_600., "175.6K"),
            // Within 0.05 of a whole number of thousands, it is written whole.
            (24_040., "24K"),
            (24_960., "25K"),
            // `(1.45).toFixed(1)` is below a tie and `(1.25).toFixed(1)` is one.
            (1450., "1.4K"),
            (1250., "1.3K"),
            (1_000_000., "1M"),
            (1_250_000., "1.3M"),
            (f64::NAN, "0"),
        ] {
            assert_eq!(format_tokens(tokens), text, "{tokens}");
        }
    }

    #[test]
    fn a_breakdown_of_more_than_is_used_is_scaled_down() {
        let meter = ContextMeter::new("m").total(1000.).used(500.).breakdown(vec![
            item("Chat", 600.),
            item(" ", 5.),
            item("Files", 400.),
            item("None", 0.),
        ]);
        let usage = Usage::new(&meter);
        assert_eq!(usage.segments.len(), 2);
        assert_eq!((usage.segments[0].tokens, usage.segments[1].tokens), (300., 200.));
        assert_eq!((usage.segments[0].percent, usage.segments[1].percent), (30., 20.));
        assert_eq!((usage.remaining, usage.remaining_percent), (500., 50.));
        // The palette goes by the place among those shown.
        assert_eq!(usage.segments[1].color, hex(PALETTE[1]));
    }

    #[test]
    fn the_tone_follows_the_thresholds() {
        let tone = |used: f64, warning: f64, critical: f64| {
            let meter = ContextMeter::new("m")
                .total(100.)
                .used(used)
                .thresholds(ContextMeterThresholds { warning, critical });
            Usage::new(&meter).tone
        };
        assert_eq!(tone(69.9, 70., 90.), Tone::Neutral);
        assert_eq!(tone(70., 70., 90.), Tone::Warning);
        assert_eq!(tone(90., 70., 90.), Tone::Critical);
        // A critical threshold under the warning one is raised to it.
        assert_eq!(tone(60., 70., 50.), Tone::Neutral);
        assert_eq!(tone(70., 70., 50.), Tone::Critical);
        // More than the context holds fills it.
        assert_eq!(tone(500., 70., 90.), Tone::Critical);
    }

    #[test]
    fn what_is_read_follows_the_pointer_and_the_focus() {
        let (chat, files) = (Part::Row("chat".into()), Part::Row("files".into()));
        let mut reading = Reading::default();
        reading.point(&files, true);
        // The pointer goes up a row: the row above, drawn first, hears of it before the one the pointer left.
        reading.point(&chat, true);
        reading.point(&files, false);
        assert_eq!(reading.active().map(|key| key.as_ref()), Some("chat"));
        reading.toggle_pin(&"chat".into());
        reading.point(&chat, false);
        assert_eq!(reading.active().map(|key| key.as_ref()), Some("chat"));
        // Focus reads over the pin, and leaves it when it goes.
        reading.focus(Some(files));
        assert_eq!(reading.active().map(|key| key.as_ref()), Some("files"));
        reading.focus(None);
        assert_eq!(reading.active().map(|key| key.as_ref()), Some("chat"));
        reading.toggle_pin(&"chat".into());
        assert_eq!(reading.active(), None);
    }
}
