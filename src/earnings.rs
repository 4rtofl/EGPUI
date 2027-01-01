// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Earnings (<https://easyui.site/components/earnings>).
//!
//! # Differences from EasyUI
//!
//! - The trend is drawn on GPUI's `canvas`. Its change between periods (framer-motion springs the SVG `d`) springs
//!   each of its 32 points, and its `pathLength` entrance draws the first part of the line by length.
//! - The split bar's `scaleY` grows the segment's height around its middle, and the source bars' `scaleX` sets their
//!   width, so their round ends keep their shape.
//! - The total's `tracking-[-0.04em]`: GPUI has no letter spacing, so it is drawn by `text::TrackedText`, which paints each glyph after the spacing of the characters before it.
//! - The rows' ▲ and ▼ are drawn in the system UI font: Geist has neither, and the browser takes them from the system
//!   font.
//! - The default sizes are those from the `sm:` breakpoint up. Use [`Earnings::compact`] for the smaller layout.
//! - Amounts default to `en-US`. The caller can supply a formatter, localized readout labels, the direction of
//!   favorable changes, trend color, card background and shadows.
//! - The trend is drawn from the second frame: its width is measured first.
//! - `aria-*`, `role`, the live region, the table for screen readers and `className` are left out: EGPUI fills no
//!   accessibility tree.
//! - `prefers-reduced-motion` is not read: pass it on with [`Earnings::reduce_motion`].

use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ElementId, FocusHandle, FontWeight, HighlightStyle, Hsla, IntoElement, KeyDownEvent,
    MouseButton, ParentElement, RenderOnce, SharedString, Styled, StyledText, Window, canvas, div, linear_color_stop,
    linear_gradient, prelude::*, px, relative,
};

use crate::GoodWhen;
use crate::chart::{
    self, EASE_OUT, P, PillStyle, PillSwitch, card_ground, card_shadow, key, key_at, muted, pct_text, strong,
};
use crate::focus::{self, keyed_focus};
use crate::hover::{HoverColors, HoverColorsExt};
use crate::layout::Measured;
use crate::motion::{self, Easing, Spring, Transition, Tween};
use crate::tailwind::TailwindText;
use crate::tailwind::{
    EMERALD_400, EMERALD_500, EMERALD_600, NEUTRAL_50, NEUTRAL_300, NEUTRAL_700, NEUTRAL_900, ROSE_400, ROSE_500,
    ROSE_600,
};
use crate::text;
use crate::theme::{ActiveTheme, Theme};
use crate::truncate::TruncatedText;

/// `SOURCE_COLORS`: the colors of the sources that have none, in order.
pub const SOURCE_COLORS: [u32; 6] = chart::CHART_COLORS;

/// An income source of an [`EarningsPeriod`].
pub struct EarningsSource {
    id: SharedString,
    label: SharedString,
    amount: f64,
    change: Option<f64>,
    color: Option<Hsla>,
    icon: Option<AnyElement>,
}

impl EarningsSource {
    /// The source `id`, named `label`, that earned `amount`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, amount: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            amount,
            change: None,
            color: None,
            icon: None,
        }
    }

    /// Its change against the previous period, in percent (shown as a small ▲ or ▼).
    pub fn change(mut self, change: f64) -> Self {
        self.change = Some(change);
        self
    }

    /// Its color (by default the next of [`SOURCE_COLORS`]).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The icon in its tile (by default the label's first letter).
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

/// A period of an [`Earnings`] card: its trend and its sources.
pub struct EarningsPeriod {
    id: SharedString,
    label: SharedString,
    comparison: Option<SharedString>,
    total: Option<f64>,
    previous: Option<f64>,
    trend: Vec<f64>,
    trend_labels: Option<Vec<SharedString>>,
    sources: Vec<EarningsSource>,
}

impl EarningsPeriod {
    /// The period `id`, labelled `label` on the switch (`30D`).
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            comparison: None,
            total: None,
            previous: None,
            trend: Vec::new(),
            trend_labels: None,
            sources: Vec::new(),
        }
    }

    /// The line under the change (`vs previous 30 days`).
    pub fn comparison(mut self, comparison: impl Into<SharedString>) -> Self {
        self.comparison = Some(comparison.into());
        self
    }

    /// The total (by default the sum of the sources).
    pub fn total(mut self, total: f64) -> Self {
        self.total = Some(total);
        self
    }

    /// The previous period's total, which the change is computed from.
    pub fn previous(mut self, previous: f64) -> Self {
        self.previous = Some(previous);
        self
    }

    /// The earnings of each point (day, week, month), oldest first.
    pub fn trend(mut self, trend: Vec<f64>) -> Self {
        self.trend = trend;
        self
    }

    /// The name of each point, shown while scrubbing (`Oct 12`).
    pub fn trend_labels(mut self, labels: Vec<SharedString>) -> Self {
        self.trend_labels = Some(labels);
        self
    }

    /// The sources, in the order of their rows.
    pub fn sources(mut self, sources: Vec<EarningsSource>) -> Self {
        self.sources = sources;
        self
    }
}

/// The footer of an [`Earnings`] card: `Next payout · Nov 5` and its amount.
#[derive(Clone, Debug)]
pub struct EarningsPayout {
    label: Option<SharedString>,
    date: SharedString,
    amount: Option<f64>,
}

impl EarningsPayout {
    /// A payout on `date`.
    pub fn new(date: impl Into<SharedString>) -> Self {
        Self {
            label: None,
            date: date.into(),
            amount: None,
        }
    }

    /// The words before the date (`Next payout` by default).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The amount, on the right.
    pub fn amount(mut self, amount: f64) -> Self {
        self.amount = Some(amount);
        self
    }
}

type Money = Rc<dyn Fn(f64, bool) -> String>;
type Share = Rc<dyn Fn(&str) -> String>;
type PeriodHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// "How much did I make, and from where?": a total that counts up with its change, a trend to scrub through, a bar
/// split by source and a row for each source, with a switch between periods.
///
/// ```no_run
/// use egpui::{Earnings, EarningsPeriod, EarningsSource};
/// # fn view() -> impl gpui::IntoElement {
/// Earnings::new("earnings").periods(vec![
///     EarningsPeriod::new("7d", "7D")
///         .trend(vec![180., 210., 195.])
///         .sources(vec![EarningsSource::new("sponsors", "Sponsors", 585.)]),
/// ])
/// # }
/// ```
#[derive(IntoElement)]
pub struct Earnings {
    id: ElementId,
    periods: Vec<EarningsPeriod>,
    default_period: Option<SharedString>,
    on_period_change: Option<PeriodHandler>,
    title: SharedString,
    currency: SharedString,
    format_money: Option<Money>,
    format_share: Share,
    total_label: Option<SharedString>,
    point_label: Rc<dyn Fn(usize) -> String>,
    point_note: SharedString,
    good_when: GoodWhen,
    accent: Option<Hsla>,
    background: Option<Hsla>,
    shadow: Option<Vec<BoxShadow>>,
    compact: bool,
    payout: Option<EarningsPayout>,
    animated: bool,
    reduce_motion: bool,
}

impl Earnings {
    /// A card with no periods yet, titled `Earnings`, in US dollars.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            periods: Vec::new(),
            default_period: None,
            on_period_change: None,
            title: "Earnings".into(),
            currency: "USD".into(),
            format_money: None,
            format_share: Rc::new(|share| format!("{share} of earnings")),
            total_label: None,
            point_label: Rc::new(|i| format!("Point {i}")),
            point_note: "earned".into(),
            good_when: GoodWhen::Up,
            accent: None,
            background: None,
            shadow: None,
            compact: false,
            payout: None,
            animated: true,
            reduce_motion: false,
        }
    }

    /// The periods, in the order of the switch.
    pub fn periods(mut self, periods: Vec<EarningsPeriod>) -> Self {
        self.periods = periods;
        self
    }

    /// The period shown first (by default the second when there are three or more, else the first).
    pub fn default_period(mut self, id: impl Into<SharedString>) -> Self {
        self.default_period = Some(id.into());
        self
    }

    /// Runs `handler` with the id of the period chosen on the switch.
    pub fn on_period_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_period_change = Some(Rc::new(handler));
        self
    }

    /// The title, also shown above the total.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Replaces the title above the total without changing the card heading.
    pub fn total_label(mut self, label: impl Into<SharedString>) -> Self {
        self.total_label = Some(label.into());
        self
    }

    /// Formats a selected source's note given its share as a percentage string.
    pub fn format_share(mut self, format: impl Fn(&str) -> String + 'static) -> Self {
        self.format_share = Rc::new(format);
        self
    }

    /// Fallback label (given a one-based point number) and note when reading a trend point.
    pub fn point_labels(mut self, label: impl Fn(usize) -> String + 'static, note: impl Into<SharedString>) -> Self {
        self.point_label = Rc::new(label);
        self.point_note = note.into();
        self
    }

    /// Formats every amount instead of using the default currency formatter. The second argument is true only
    /// for a total of at least 10,000, which is normally shown without fractional digits.
    pub fn format_money(mut self, format: impl Fn(f64, bool) -> String + 'static) -> Self {
        self.format_money = Some(Rc::new(format));
        self
    }

    /// Which changes are green. Arrows always indicate the direction of the change.
    pub fn good_when(mut self, direction: GoodWhen) -> Self {
        self.good_when = direction;
        self
    }

    /// The line and area color of the trend.
    pub fn accent(mut self, color: impl Into<Hsla>) -> Self {
        self.accent = Some(color.into());
        self
    }

    /// The card's background.
    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// The card's ground, which the dot on the line is cut out of too.
    fn ground(&self, theme: &Theme) -> Hsla {
        self.background.unwrap_or_else(|| card_ground(theme))
    }

    /// Replaces the card shadows, including any outer ring.
    pub fn shadow(mut self, shadow: Vec<BoxShadow>) -> Self {
        self.shadow = Some(shadow);
        self
    }

    /// Whether to use the smaller layout, with larger period targets.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The ISO code of the currency (`USD` by default).
    pub fn currency(mut self, currency: impl Into<SharedString>) -> Self {
        self.currency = currency.into();
        self
    }

    /// The footer line.
    pub fn payout(mut self, payout: EarningsPayout) -> Self {
        self.payout = Some(payout);
        self
    }

    /// Whether the numbers count up and the trend and the bars grow in when the card appears.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Whether the system asks for less motion (`prefers-reduced-motion`, which GPUI does not read):
    /// nothing counts up or grows in, and another period's numbers, trend and bars show at once. Fades stay.
    pub fn reduce_motion(mut self, reduce: bool) -> Self {
        self.reduce_motion = reduce;
        self
    }
}

const N_POINTS: usize = 32;
const SPARK_H: f32 = 76.;
const PAD_X: f32 = 2.;
const PAD_T: f32 = 10.;
const PAD_B: f32 = 6.;
const CURSOR: Spring = Spring::new(600., 44., 0.5);

/// `resample`: `values` stretched linearly to `n` points, so that any two trends can change into each other.
pub fn resample(values: &[f64], n: usize) -> Vec<f64> {
    match values {
        [] => vec![0.; n],
        [only] => vec![*only; n],
        _ => (0..n)
            .map(|i| {
                let x = i as f64 / (n - 1) as f64 * (values.len() - 1) as f64;
                let i0 = x.floor() as usize;
                let i1 = (i0 + 1).min(values.len() - 1);
                values[i0] + (values[i1] - values[i0]) * (x - i0 as f64)
            })
            .collect(),
    }
}

/// The trend's 32 points in a box `width` wide.
fn trend_points(trend: &[f64], width: f32) -> Vec<P> {
    let min = trend.iter().copied().fold(f64::INFINITY, f64::min);
    let max = trend.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = if trend.is_empty() || max - min == 0. {
        1.
    } else {
        max - min
    };
    let min = if trend.is_empty() { 0. } else { min };
    resample(trend, N_POINTS)
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let f = i as f32 / (N_POINTS - 1) as f32;
            (
                PAD_X + f * (width - PAD_X * 2.),
                PAD_T + (1. - ((v - min) / span) as f32) * (SPARK_H - PAD_T - PAD_B),
            )
        })
        .collect()
}

/// The change of the total in percent, rounded to one decimal: from the previous total, else across the trend.
fn rounded_delta(total: f64, previous: Option<f64>, trend: &[f64]) -> f64 {
    let n = trend.len();
    let delta = match previous {
        Some(previous) if previous != 0. => (total - previous) / previous.abs() * 100.,
        _ if n > 1 && trend[0] != 0. => (trend[n - 1] - trend[0]) / trend[0].abs() * 100.,
        _ => 0.,
    };
    chart::js_round(delta * 10.) / 10.
}

fn favorable(direction: GoodWhen, rising: bool) -> bool {
    rising == (direction == GoodWhen::Up)
}

fn money(amount: f64, whole: bool, code: &str, format: Option<&Money>) -> String {
    let digits = if whole { 0 } else { 2 };
    match format {
        Some(format) => format(amount, whole),
        None => chart::currency(amount, code, digits, digits),
    }
}

struct EarningsState {
    period: SharedString,
    active: Option<SharedString>,
    scrub: Option<usize>,
    focus: FocusHandle,
    had_focus: bool,
    /// The source row that had the focus at the last frame.
    focused_source: Option<SharedString>,
}

impl EarningsState {
    fn set(&mut self, active: Option<SharedString>, scrub: Option<usize>) -> bool {
        let changed = self.active != active || self.scrub != scrub;
        self.active = active;
        self.scrub = scrub;
        changed
    }
}

impl RenderOnce for Earnings {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page_outline = focus::chart_outline(cx);
        let id = self.id.clone();
        let reduce = self.reduce_motion;
        let anim = self.animated && !reduce;
        let first = self
            .default_period
            .clone()
            .or_else(|| {
                self.periods
                    .get(if self.periods.len() > 2 { 1 } else { 0 })
                    .map(|p| p.id.clone())
            })
            .unwrap_or_default();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, cx| EarningsState {
            period: first,
            active: None,
            scrub: None,
            // The trend's `tabIndex={0}`
            focus: cx.focus_handle().tab_stop(true),
            had_focus: false,
            focused_source: None,
        });
        // The trend's `onBlur={() => setScrub(null)}`
        state.update(cx, |s, cx| {
            if chart::blurred(&mut s.had_focus, &s.focus, window) {
                s.scrub = None;
                cx.notify();
            }
        });
        let size_state = Measured::new(window, cx, key(&id, "size"));
        let measured = size_state.is_measured(cx);
        let spark_bounds = size_state.bounds(cx);
        let width = size_state.width(cx, 480.);

        let ground = self.ground(&theme);
        let mut periods = self.periods;
        let period_id = state.read(cx).period.clone();
        let Some(index) = periods
            .iter()
            .position(|p| p.id == period_id)
            .or((!periods.is_empty()).then_some(0))
        else {
            return div().into_any_element();
        };
        let options: Vec<(SharedString, SharedString)> =
            periods.iter().map(|p| (p.id.clone(), p.label.clone())).collect();
        let period = periods.swap_remove(index);

        /* numbers */
        let sources = period.sources;
        let sum: f64 = sources.iter().map(|s| s.amount.max(0.)).sum();
        let total = period.total.unwrap_or(sum);
        let big = period.total.unwrap_or_else(|| sources.iter().map(|s| s.amount).sum()) >= 10_000.;
        let money_exact = |n: f64| money(n, false, &self.currency, self.format_money.as_ref());
        let value_size = if self.compact { 36. } else { 44. };
        let trend = period.trend;
        let n = trend.len();
        let delta = rounded_delta(total, period.previous, &trend);
        // The sources are `<button>`s with `focus`, which show their source while they have the focus
        // (`onFocus={() => setActiveSource(s.id)}`, `onBlur={() => setActiveSource(null)}`).
        let row_focus: Vec<FocusHandle> = sources
            .iter()
            .map(|s| keyed_focus(window, cx, key(&id, format!("row-focus-{}", s.id)), true))
            .collect();
        let focused_source = sources
            .iter()
            .zip(&row_focus)
            .find(|(_, focus)| focus.is_focused(window))
            .map(|(s, _)| s.id.clone());
        state.update(cx, |s, cx| {
            if s.focused_source != focused_source {
                if s.focused_source.is_some() {
                    s.active = None;
                }
                if focused_source.is_some() {
                    s.active = focused_source.clone();
                }
                s.focused_source = focused_source;
                cx.notify();
            }
        });
        let active = state.read(cx).active.clone();
        let scrub = state.read(cx).scrub.filter(|s| *s < n);
        let src = active.as_ref().and_then(|a| sources.iter().position(|s| &s.id == a));
        let max_amount = sources.iter().map(|s| s.amount).fold(1e-9, f64::max);

        let (label, value, change, note): (SharedString, f64, Option<f64>, SharedString) = match (src, scrub) {
            (Some(i), _) => {
                let s = &sources[i];
                let share = if sum != 0. { s.amount / sum * 100. } else { 0. };
                (
                    s.label.clone(),
                    s.amount,
                    s.change,
                    (self.format_share)(&pct_text(share.abs())).into(),
                )
            }
            (None, Some(k)) => (
                period
                    .trend_labels
                    .as_ref()
                    .and_then(|labels| labels.get(k).cloned())
                    .unwrap_or_else(|| (self.point_label)(k + 1).into()),
                trend[k],
                None,
                self.point_note,
            ),
            (None, None) => (
                self.total_label.unwrap_or_else(|| self.title.clone()),
                total,
                Some(delta),
                period.comparison.clone().unwrap_or_else(|| "vs previous period".into()),
            ),
        };
        let quick = src.is_some() || scrub.is_some();
        let shown = motion::animate_from(
            window,
            cx,
            key(&id, "readout"),
            if anim { 0. } else { value as f32 },
            value as f32,
            Transition::from(Tween::new(if quick { 0.25 } else { 0.9 }, EASE_OUT)).unless(reduce),
        );
        let shown = chart::settled(shown, value);
        let readout_text = if value == total && !quick {
            money(shown, big, &self.currency, self.format_money.as_ref())
        } else {
            money_exact(shown)
        };
        let rising = change.filter(|c| *c != 0.).map(|c| c > 0.);

        /* trend */
        let accent = self.accent.unwrap_or_else(|| chart::hex(SOURCE_COLORS[0]));
        let morph = Transition::from(Spring::from_duration(0.6, 0.)).unless(reduce);
        let spark = (n > 1 && measured).then(|| {
            let target = trend_points(&trend, width);
            let pts: Vec<P> = target
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    (
                        motion::animate(window, cx, key_at(&id, "px", i), p.0, morph),
                        motion::animate(window, cx, key_at(&id, "py", i), p.1, morph),
                    )
                })
                .collect();
            let (area_opacity, line_length) = if anim {
                let t = chart::elapsed(window, cx, key(&id, "clock"));
                let area = ((t - 0.4) / 0.8).clamp(0., 1.);
                let line = ((t - 0.1) / 1.1).clamp(0., 1.);
                if area < 1. || line < 1. {
                    window.request_animation_frame();
                }
                (Easing::EASE_IN_OUT.apply(area), EASE_OUT.apply(line))
            } else {
                (1., 1.)
            };
            let scrub_opacity = motion::animate(
                window,
                cx,
                key(&id, "scrub-o"),
                if scrub.is_some() { 1. } else { 0. },
                Tween::ease_in_out(0.12),
            );
            let cursor = scrub.map(|k| {
                let f = k as f32 / (n - 1) as f32;
                let i0 = ((f * (N_POINTS - 1) as f32).floor() as usize).min(N_POINTS - 2);
                let lf = f * (N_POINTS - 1) as f32 - i0 as f32;
                (
                    PAD_X + f * (width - PAD_X * 2.),
                    target[i0].1 + (target[i0 + 1].1 - target[i0].1) * lf,
                )
            });
            let cur_x = chart::follow(window, cx, key(&id, "cur-x"), cursor.map(|c| c.0), CURSOR);
            let cur_y = chart::follow(window, cx, key(&id, "cur-y"), cursor.map(|c| c.1), CURSOR);
            let dash = if theme.is_dark() {
                chart::white(0.25)
            } else {
                chart::black(0.2)
            };
            // The dot is cut out of the card it is on.
            let ring = ground;
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let origin = bounds.origin;
                    let line = chart::flatten(pts[0], &chart::monotone(&pts));
                    let mut area = line.clone();
                    area.push((pts[N_POINTS - 1].0, SPARK_H));
                    area.push((pts[0].0, SPARK_H));
                    chart::fill_polygon(
                        window,
                        origin,
                        &area,
                        linear_gradient(
                            180.,
                            linear_color_stop(accent.opacity(0.26 * area_opacity), 0.),
                            linear_color_stop(accent.opacity(0.), 1.),
                        ),
                    );
                    if line_length > 0. {
                        chart::stroke_line(
                            window,
                            origin,
                            &crate::svg_path::partial(&line, line_length),
                            2.,
                            accent,
                        );
                    }
                    if scrub_opacity > 0. {
                        chart::dashed_line(
                            window,
                            origin,
                            (cur_x, 0.),
                            (cur_x, SPARK_H),
                            1.,
                            &[2., 3.],
                            dash.opacity(scrub_opacity),
                        );
                        chart::circle(
                            window,
                            origin,
                            (cur_x, cur_y),
                            4.5,
                            accent.opacity(scrub_opacity),
                            Some((2., ring.opacity(scrub_opacity))),
                        );
                    }
                },
            )
            .size_full()
        });

        let set =
            |state: &gpui::Entity<EarningsState>, active: Option<SharedString>, scrub: Option<usize>, cx: &mut App| {
                state.update(cx, |s, cx| {
                    if s.set(active, scrub) {
                        cx.notify();
                    }
                })
            };
        let scrub_at = move |x: gpui::Pixels| -> Option<usize> {
            let bounds = spark_bounds?;
            if n < 2 {
                return None;
            }
            let f = ((f32::from(x - bounds.origin.x) - PAD_X) / (width - PAD_X * 2.)).clamp(0., 1.);
            Some(chart::js_round(f64::from(f) * (n - 1) as f64) as usize)
        };
        let focus = state.read(cx).focus.clone();
        let trend_visible = focus::is_focus_visible(&focus, window, cx);
        let key_focus = focus.clone();

        let header = {
            let style = PillStyle {
                height: px(if self.compact { 36. } else { 32. }),
                padding_x: px(if self.compact { 14. } else { 12. }),
                ..PillStyle::segmented(&theme)
            };
            let switch_state = state.clone();
            let on_change = self.on_period_change.clone();
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted())
                        .child(self.title.clone()),
                )
                .children((options.len() > 1).then(|| {
                    PillSwitch::new(key(&id, "period"), period.id.clone(), options, style).on_change(
                        move |value: &SharedString, window, cx| {
                            switch_state.update(cx, |s, cx| {
                                s.period = value.clone();
                                s.active = None;
                                s.scrub = None;
                                cx.notify();
                            });
                            if let Some(handler) = &on_change {
                                handler(value, window, cx);
                            }
                        },
                    )
                }))
        };

        let pill = rising.map(|rising| {
            let (ground, color) = if favorable(self.good_when, rising) {
                (
                    chart::hex(EMERALD_500).opacity(0.1),
                    chart::pick(&theme, EMERALD_600, EMERALD_400),
                )
            } else {
                (
                    chart::hex(ROSE_500).opacity(0.1),
                    chart::pick(&theme, ROSE_600, ROSE_400),
                )
            };
            div()
                .tw_tabular_nums()
                .flex()
                .items_center()
                .gap_1()
                .rounded_full()
                .px_2()
                .py_0p5()
                .bg(ground)
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            // `M5 1.5 9 7.5H1Z` of a 10×10 box drawn at 8px, turned over for a decrease.
                            let flip = |y: f32| if rising { y } else { 8. - y };
                            let points = [(4., flip(1.2)), (7.2, flip(6.)), (0.8, flip(6.))];
                            chart::fill_polygon(window, bounds.origin, &points, color);
                        },
                    )
                    .size_2(),
                )
                .child(pct_text(change.unwrap_or(0.).abs()))
        });

        let readout = div()
            .mt_4()
            .child(
                div()
                    .h(px(18.))
                    .truncate()
                    .text_size(px(12.5))
                    .text_color(muted())
                    .child(TruncatedText::new(label)),
            )
            .child(
                div()
                    .tw_tabular_nums()
                    .mt_1()
                    .text_size(px(value_size))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(relative(1.))
                    .text_color(chart::pick(&theme, NEUTRAL_900, NEUTRAL_50))
                    // `tracking-[-0.04em]`
                    .child(text::tracked(&readout_text, value_size, -0.04)),
            )
            .child(
                div()
                    .mt_2()
                    .flex()
                    .flex_wrap()
                    .min_h(px(24.))
                    .items_center()
                    .gap_x_2()
                    .gap_y_1()
                    .text_size(px(12.5))
                    .children(pill)
                    .child(div().text_color(muted()).child(note)),
            );

        let spark = {
            let (move_state, down_state, hover_state, out_state, key_state) = (
                state.clone(),
                state.clone(),
                state.clone(),
                state.clone(),
                state.clone(),
            );
            div()
                .id(key(&id, "trend"))
                .relative()
                .mt_4()
                .h(px(SPARK_H))
                .track_focus(&focus)
                .child(size_state.probe())
                .children(spark)
                .on_mouse_move(move |event, _, cx| {
                    if let Some(k) = scrub_at(event.position.x) {
                        set(&move_state, None, Some(k), cx);
                    }
                })
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    if let Some(k) = scrub_at(event.position.x) {
                        set(&down_state, None, Some(k), cx);
                    }
                })
                .on_hover(move |hovered, _, cx| {
                    if !hovered {
                        let active = hover_state.read(cx).active.clone();
                        set(&hover_state, active, None, cx);
                    }
                })
                .on_mouse_down_out(move |_, _, cx| {
                    let active = out_state.read(cx).active.clone();
                    set(&out_state, active, None, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    chart::key_pressed(event, &key_focus, window, cx);
                    if focus::modified_move(&event.keystroke) {
                        return;
                    }
                    if n < 2 {
                        return;
                    }
                    let last = n as i64 - 1;
                    let handled = key_state.update(cx, |s, cx| {
                        s.scrub = match event.keystroke.key.as_str() {
                            "right" => Some((s.scrub.map_or(last - 1, |k| k as i64) + 1).clamp(0, last) as usize),
                            "left" => Some((s.scrub.map_or(last + 1, |k| k as i64) - 1).clamp(0, last) as usize),
                            "escape" => None,
                            _ => return false,
                        };
                        cx.notify();
                        true
                    });
                    if handled {
                        cx.stop_propagation();
                    }
                })
                .children(chart::focus_outlines(
                    trend_visible,
                    theme.rounded_md(),
                    Some(chart::plot_ring(&theme)),
                    1.,
                    page_outline,
                ))
        };

        let color_of = |s: &EarningsSource, i: usize| {
            s.color
                .unwrap_or_else(|| chart::hex(SOURCE_COLORS[i % SOURCE_COLORS.len()]))
        };
        let grow_transition = |i: usize| -> Transition {
            if anim {
                Transition::from(Spring::from_duration(0.8, 0.1)).delay(i as f32 * 0.06)
            } else {
                morph
            }
        };
        let split =
            div()
                .mt_6()
                .flex()
                .items_center()
                .h_3()
                .w_full()
                .gap(px(3.))
                .children(sources.iter().enumerate().map(|(i, s)| {
                    let share = if sum != 0. { s.amount.max(0.) / sum } else { 0. };
                    let on = active.as_ref() == Some(&s.id);
                    let dim = active.is_some() && !on;
                    let target = share.max(0.004) as f32;
                    let grow = motion::animate_from(
                        window,
                        cx,
                        key(&id, format!("grow-{}", s.id)),
                        if anim { 0. } else { target },
                        target,
                        grow_transition(i),
                    );
                    let scale_y = motion::animate(
                        window,
                        cx,
                        key(&id, format!("lift-{}", s.id)),
                        if on { 1.5 } else { 1. },
                        grow_transition(i),
                    );
                    let opacity = motion::animate(
                        window,
                        cx,
                        key(&id, format!("dim-{}", s.id)),
                        if dim { 0.3 } else { 1. },
                        Tween::css(0.2),
                    );
                    let (enter_state, click_state) = (state.clone(), state.clone());
                    let (enter_id, click_id) = (s.id.clone(), s.id.clone());
                    let mut segment = div()
                        .id(key_at(&id, "segment", i))
                        .debug_selector(|| format!("earnings-segment-{i}"))
                        .h(px(12. * scale_y))
                        .min_w(px(3.))
                        .rounded_full()
                        .bg(color_of(s, i))
                        .opacity(opacity)
                        .cursor_pointer()
                        .on_hover(move |hovered, _, cx| {
                            enter_state.update(cx, |s, cx| {
                                let next = if *hovered {
                                    Some(enter_id.clone())
                                } else if s.active.as_ref() == Some(&enter_id) {
                                    None
                                } else {
                                    return;
                                };
                                let scrub = if *hovered { None } else { s.scrub };
                                if s.set(next, scrub) {
                                    cx.notify();
                                }
                            })
                        })
                        .on_click(move |_, _, cx| {
                            click_state.update(cx, |s, cx| {
                                let next = (s.active.as_ref() != Some(&click_id)).then(|| click_id.clone());
                                if s.set(next, None) {
                                    cx.notify();
                                }
                            })
                        });
                    segment.style().flex_grow = Some(grow);
                    segment
                }));

        let dark = theme.is_dark();
        let strong_color = strong(&theme);
        let rows = div().mt_3().children(sources.into_iter().enumerate().map(|(i, s)| {
            let c = color_of(&s, i);
            let on = active.as_ref() == Some(&s.id);
            let share = if sum != 0. { s.amount.max(0.) / sum * 100. } else { 0. };
            let up = s.change.unwrap_or(0.) > 0.;
            let on_t = motion::animate(
                window,
                cx,
                key(&id, format!("row-on-{}", s.id)),
                if on { 1. } else { 0. },
                Tween::tailwind(0.15),
            );
            let opacity = motion::animate(
                window,
                cx,
                key(&id, format!("row-o-{}", s.id)),
                if active.is_some() && !on { 0.55 } else { 1. },
                Tween::tailwind(0.15),
            );
            let on_ground = if dark { chart::white(0.05) } else { chart::black(0.04) };
            let hover_ground = if dark { chart::white(0.04) } else { chart::black(0.03) };
            let rest = on_ground.opacity(on_t);
            let amount_target = s.amount;
            let amount = motion::animate_from(
                window,
                cx,
                key(&id, format!("amount-{}", s.id)),
                if anim { 0. } else { amount_target as f32 },
                amount_target as f32,
                Transition::from(Tween::new(0.9, EASE_OUT)).unless(reduce),
            );
            let bar_target = (s.amount / max_amount).max(0.01) as f32;
            let bar = motion::animate_from(
                window,
                cx,
                key(&id, format!("bar-{}", s.id)),
                if anim { 0. } else { bar_target },
                bar_target,
                if anim {
                    Transition::from(Tween::new(0.9, EASE_OUT)).delay(0.1 + i as f32 * 0.06)
                } else {
                    morph
                },
            );
            let (enter_state, click_state) = (state.clone(), state.clone());
            let (enter_id, click_id) = (s.id.clone(), s.id.clone());
            let initial: SharedString = s
                .label
                .chars()
                .next()
                .map(|c| c.to_uppercase().collect::<String>())
                .unwrap_or_default()
                .into();
            let row_visible = focus::is_focus_visible(&row_focus[i], window, cx);
            let mut row = div()
                .id(key_at(&id, "source", i))
                .debug_selector(|| format!("earnings-source-{i}"))
                .track_focus(&row_focus[i])
                .relative()
                .flex()
                .min_h(px(56.))
                .w_full()
                .items_center()
                .gap_3()
                .rounded(theme.rounded_2xl())
                .px_2p5()
                .py_2()
                .hover_colors(HoverColors::default().bg(rest, if on { rest } else { hover_ground }))
                .opacity(opacity)
                .on_hover(move |hovered, _, cx| {
                    enter_state.update(cx, |s, cx| {
                        let next = if *hovered {
                            Some(enter_id.clone())
                        } else if s.active.as_ref() == Some(&enter_id) {
                            None
                        } else {
                            return;
                        };
                        let scrub = if *hovered { None } else { s.scrub };
                        if s.set(next, scrub) {
                            cx.notify();
                        }
                    })
                })
                .on_click(move |_, _, cx| {
                    click_state.update(cx, |s, cx| {
                        let next = (s.active.as_ref() != Some(&click_id)).then(|| click_id.clone());
                        if s.set(next, None) {
                            cx.notify();
                        }
                    })
                });
            row = row.children(chart::focus_outlines(
                row_visible,
                theme.rounded_2xl(),
                Some(chart::button_ring(&theme)),
                1.,
                page_outline,
            ));
            row.child(
                div()
                    .flex()
                    .flex_none()
                    .size_9()
                    .items_center()
                    .justify_center()
                    .rounded(theme.rounded_xl())
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(c.opacity(0.16))
                    .text_color(c)
                    .child(match s.icon {
                        Some(icon) => icon,
                        None => initial.into_any_element(),
                    }),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(strong_color)
                                    .child(TruncatedText::new(s.label.clone())),
                            )
                            .child(
                                div()
                                    .tw_tabular_nums()
                                    .flex_none()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(strong_color)
                                    .child(money_exact(chart::settled(amount, amount_target))),
                            ),
                    )
                    .child(
                        div()
                            .mt_1p5()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .relative()
                                    .h_1()
                                    .flex_1()
                                    .overflow_hidden()
                                    .rounded_full()
                                    .bg(if dark { chart::white(0.07) } else { chart::black(0.06) })
                                    .child(
                                        div()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .left_0()
                                            .w(relative(bar))
                                            .rounded_full()
                                            .bg(c),
                                    ),
                            )
                            .child(
                                div()
                                    .tw_tabular_nums()
                                    .flex()
                                    .flex_none()
                                    .w(px(84.))
                                    .items_center()
                                    .justify_end()
                                    .gap_1p5()
                                    .text_size(px(11.5))
                                    .text_color(muted())
                                    .children(s.change.filter(|c| *c != 0.).map(|change| {
                                        // Geist has no ▲ or ▼: the browser takes them from the system font.
                                        div()
                                            .flex()
                                            .text_color(chart::hex(if favorable(self.good_when, up) {
                                                EMERALD_500
                                            } else {
                                                ROSE_500
                                            }))
                                            .child(div().font_family(".SystemUIFont").child(if up {
                                                "▲"
                                            } else {
                                                "▼"
                                            }))
                                            .child(format!(" {}", pct_text(change.abs())))
                                    }))
                                    .child(pct_text(share)),
                            ),
                    ),
            )
        }));

        let payout = self.payout.map(|payout| {
            let head = format!("{} · ", payout.label.unwrap_or_else(|| "Next payout".into()));
            let start = head.len();
            let text = format!("{head}{}", payout.date);
            let end = text.len();
            div()
                .mt_3()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .border_t_1()
                .border_color(if dark { chart::white(0.07) } else { chart::black(0.06) })
                .pt_4()
                .text_size(px(12.5))
                .child(div().text_color(muted()).child(StyledText::new(text).with_highlights([(
                    start..end,
                    HighlightStyle {
                        color: Some(chart::pick(&theme, NEUTRAL_700, NEUTRAL_300)),
                        ..Default::default()
                    },
                )])))
                .children(payout.amount.map(|amount| {
                    div()
                        .tw_tabular_nums()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(strong_color)
                        .child(money_exact(amount))
                }))
        });

        let out_state = state.clone();
        div()
            .id(key(&id, "card"))
            .w_full()
            .min_w_0()
            .rounded(px(22.))
            .bg(ground)
            .p(px(if self.compact { 16. } else { 24. }))
            .text_color(chart::body(&theme))
            .line_height(relative(1.5))
            .shadow(self.shadow.unwrap_or_else(|| card_shadow(28., 56., -36., 0.25)))
            .on_mouse_down_out(move |_, _, cx| set(&out_state, None, None, cx))
            .child(header)
            .child(readout)
            .child(spark)
            .child(split)
            .child(rows)
            .children(payout)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_direction_of_a_change_does_not_depend_on_its_color() {
        for rising in [true, false] {
            assert_eq!(favorable(GoodWhen::Up, rising), rising);
            assert_ne!(favorable(GoodWhen::Down, rising), rising);
        }
    }

    #[test]
    fn the_ground_is_the_callers_or_the_cards() {
        let theme = Theme::dark();
        assert_eq!(Earnings::new("t").ground(&theme), card_ground(&theme));
        assert_eq!(Earnings::new("t").background(gpui::red()).ground(&theme), gpui::red());
    }

    #[test]
    fn only_large_totals_request_whole_amounts() {
        let custom: Money = Rc::new(|n, whole| {
            if whole {
                format!("￥{n:.0}")
            } else {
                format!("￥{n:.1}")
            }
        });
        assert_eq!(money(1.5, false, "USD", None), "$1.50");
        assert_eq!(money(1.5, false, "JPY", Some(&custom)), "￥1.5");
        assert_eq!(money(12345.2, true, "JPY", Some(&custom)), "￥12345");
    }

    #[test]
    fn resampling_stretches_linearly() {
        assert_eq!(resample(&[], 3), vec![0., 0., 0.]);
        assert_eq!(resample(&[4.], 2), vec![4., 4.]);
        assert_eq!(resample(&[0., 10.], 5), vec![0., 2.5, 5., 7.5, 10.]);
        assert_eq!(resample(&[0., 10., 0.], 5), vec![0., 5., 10., 5., 0.]);
    }

    #[test]
    fn deltas_come_from_the_previous_total_first() {
        assert_eq!(rounded_delta(110., Some(100.), &[]), 10.);
        assert_eq!(rounded_delta(110., Some(0.), &[50., 75.]), 50.);
        assert_eq!(rounded_delta(110., None, &[0., 75.]), 0.);
    }

    #[test]
    fn the_trend_fills_its_box() {
        let points = trend_points(&[10., 20.], 404.);
        assert_eq!(points.len(), N_POINTS);
        assert_eq!(points[0], (2., SPARK_H - PAD_B));
        assert_eq!(points[N_POINTS - 1], (402., PAD_T));
    }

    #[gpui::test]
    fn another_period_shows_at_once_where_motion_is_reduced(cx: &mut gpui::TestAppContext) {
        use gpui::{Modifiers, VisualTestContext};

        for reduce in [true, false] {
            let (_, cx) = cx.add_window_view(|_, _| crate::focus::Holder {
                draw: Rc::new(move || {
                    let period = |id: &'static str, a, b| {
                        let sources = vec![EarningsSource::new("a", "A", a), EarningsSource::new("b", "B", b)];
                        EarningsPeriod::new(id, id).trend(vec![1., 2.]).sources(sources)
                    };
                    let card = Earnings::new("earnings")
                        .periods(vec![period("7D", 300., 100.), period("30D", 100., 300.)])
                        .animated(false)
                        .reduce_motion(reduce);
                    div().w(px(600.)).child(card).into_any_element()
                }),
                keys: Default::default(),
            });
            let part = |cx: &mut VisualTestContext| {
                for _ in 0..2 {
                    cx.update(|window, _| window.refresh());
                    cx.run_until_parked();
                }
                cx.debug_bounds("earnings-segment-0").expect("drawn").size.width
            };
            let first = part(cx);
            let other = cx.debug_bounds("pill-option-1").expect("drawn").center();
            cx.simulate_click(other, Modifiers::default());
            let at_once = part(cx);
            cx.executor().advance_clock(std::time::Duration::from_secs(2));
            let settled = part(cx);
            assert!(settled < first, "{settled:?} of {first:?}");
            assert_eq!(at_once == settled, reduce, "{at_once:?}, then {settled:?}");
        }
    }
}
