// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Dot Matrix Chart (<https://easyui.site/components/dot-matrix-chart>): a curve drawn as a halftone of dots,
//! made of impulses that rise and decay (`events`) or of a series of values (`data`), with a marker to scrub it.
//!
//! # Differences from EasyUI
//!
//! - The dots are drawn into a picture at the window's scale, as the `<canvas>` draws them, and the picture is kept
//!   until they change: GPUI rounds a quad to whole device pixels, which would leave the halftone a few sizes of dots.
//! - `hour` and `x` of an event are one `x`, and `data` is two methods: [`DotMatrixChart::data`] for one series and
//!   [`DotMatrixChart::ranges`] for several. Colors are `Hsla` rather than CSS strings; their alpha is not used, as
//!   EasyUI does not use a hex color's.
//! - `theme="auto"` is the theme of EGPUI. A change of theme is drawn at once, without the card's
//!   `transition-colors duration-200`.
//! - The arrow keys with Ctrl, Alt or Cmd are left to what holds the chart. EasyUI moves the marker with them too.
//! - A touch does not differ from the mouse: EasyUI drops the marker's hovering when a finger is lifted.
//! - `ring-1` is left out: on easyui.site, the card's inline `box-shadow` takes its place.
//! - `role`, `aria-label` and `className` are left out: EGPUI fills no accessibility tree.

use std::{rc::Rc, sync::Arc};

use gpui::{
    App, Bounds, Corners, CursorStyle, DispatchPhase, ElementId, Entity, FontWeight, HitboxBehavior, Hsla, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, RenderImage, RenderOnce, Rgba, SharedString, Styled, Window, canvas, div, point, prelude::*, px, relative,
    size,
};

use crate::canvas_2d::{self, Mesh};
use crate::chart::{self, Anchor, Baseline, Ring, TextStyle, button_ring, hex, js_round, key, key_at};
use crate::context_meter::one_decimal;
use crate::focus::{self, keyed_focus};
use crate::hover::{HoverColors, HoverColorsExt};
use crate::layout::Measured;
use crate::motion::{self, Tween};
use crate::tailwind::{
    EMERALD_400, EMERALD_600, NEUTRAL_50, NEUTRAL_100, NEUTRAL_400, NEUTRAL_500, NEUTRAL_900, ROSE_400, ROSE_600,
    TailwindShadow, TailwindText, WHITE,
};
use crate::text::{self, TrackedText, baseline, baseline_margins};
use crate::theme::{ActiveTheme, shadow};

const DAY_MS: f64 = 86_400_000.;

/// An impulse of a [`DotMatrixChart`]: the curve rises by `amount` from `x` on, then decays.
#[derive(Clone, Debug, PartialEq)]
pub struct DotMatrixEvent {
    /// Where it starts on the timeline, in hours unless the chart has other units.
    pub x: f64,
    /// How much it adds to the curve.
    pub amount: f64,
    /// The label shown while scrubbing near it.
    pub label: Option<SharedString>,
    /// The color of its dots. Without one, they are the ink of the theme.
    pub color: Option<Hsla>,
    /// Its own half-life, in place of the chart's.
    pub half_life: Option<f64>,
}

impl DotMatrixEvent {
    /// An impulse of `amount` at `x`, in the ink of the theme.
    pub fn new(x: f64, amount: f64) -> Self {
        Self {
            x,
            amount,
            label: None,
            color: None,
            half_life: None,
        }
    }

    /// The label shown while scrubbing near it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The color of its dots.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Its own half-life, in place of the chart's.
    pub fn half_life(mut self, half_life: f64) -> Self {
        self.half_life = Some(half_life);
        self
    }
}

/// A value of a series of a [`DotMatrixChart`]. It is at its `date`, or its `x`, or its place in the series.
#[derive(Clone, Debug, PartialEq)]
pub struct DotMatrixPoint {
    /// Its place on the x axis.
    pub x: Option<f64>,
    /// Its time in milliseconds since the epoch (UTC).
    pub date: Option<f64>,
    /// The value.
    pub value: f64,
    /// The color of the dots near it, in place of the chart's accent.
    pub color: Option<Hsla>,
    /// The label shown while scrubbing near it.
    pub label: Option<SharedString>,
}

impl DotMatrixPoint {
    /// A `value` at its place in the series.
    pub fn new(value: f64) -> Self {
        Self {
            x: None,
            date: None,
            value,
            color: None,
            label: None,
        }
    }

    /// Its place on the x axis.
    pub fn x(mut self, x: f64) -> Self {
        self.x = Some(x);
        self
    }

    /// Its time in milliseconds since the epoch (UTC). The chart then writes positions as days (`Oct 13`).
    pub fn date(mut self, date: f64) -> Self {
        self.date = Some(date);
        self
    }

    /// The color of the dots near it.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The label shown while scrubbing near it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// The colors a [`DotMatrixChart`] is drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DotMatrixTheme {
    /// Those of the app's theme.
    #[default]
    Auto,
    /// Light, whatever the app's theme.
    Light,
    /// Dark, whatever the app's theme.
    Dark,
}

/// What [`DotMatrixChart::on_scrub`] is given: the place read and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct DotMatrixSample {
    /// The place on the x axis.
    pub x: f64,
    /// The curve's value there.
    pub value: f64,
    /// The place as the chart writes it.
    pub formatted_x: SharedString,
}

type Format = Rc<dyn Fn(f64) -> String>;
type ScrubHandler = Rc<dyn Fn(Option<&DotMatrixSample>, &mut Window, &mut App)>;

/// The `data` of the chart: one series, or one for each range.
enum Data {
    Series(Vec<DotMatrixPoint>),
    Ranges(Vec<(SharedString, Vec<DotMatrixPoint>)>),
}

/// A chart drawn as a halftone of dots, with a marker that follows the pointer. A click pins the marker, a click on it
/// or a double click lets it go, and dragging moves it.
///
/// ```no_run
/// use egpui::{DotMatrixChart, DotMatrixPoint};
/// use gpui::rgb;
/// # fn view(week: Vec<DotMatrixPoint>, month: Vec<DotMatrixPoint>) -> impl gpui::IntoElement {
/// DotMatrixChart::new("revenue")
///     .title("Revenue")
///     .ranges([("7D", week), ("30D", month)])
///     .default_range("30D")
///     .accent_color(rgb(0x2563eb))
///     .format_value(|v| format!("${}", v.round()))
///     .show_x_labels(true)
/// # }
/// ```
#[derive(IntoElement)]
pub struct DotMatrixChart {
    id: ElementId,
    events: Vec<DotMatrixEvent>,
    data: Option<Data>,
    default_range: Option<SharedString>,
    title: Option<SharedString>,
    half_life: f64,
    rise_duration: f64,
    domain: Option<(f64, f64)>,
    start_hour: f64,
    end_hour: f64,
    max_value: Option<f64>,
    /// `None` until it is given: 50 with events, no line with data.
    threshold: Option<Option<f64>>,
    threshold_label: Option<SharedString>,
    marker_hour: f64,
    marker_label: SharedString,
    unit: SharedString,
    accent_color: Option<Hsla>,
    format_x: Option<Format>,
    format_value: Option<Format>,
    show_x_labels: bool,
    dot_spacing: f32,
    theme: DotMatrixTheme,
    height: f32,
    on_scrub: Option<ScrubHandler>,
}

impl DotMatrixChart {
    /// The caffeine of three coffees over a day, 290px high, with the marker resting at 23:00.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            events: default_events(),
            data: None,
            default_range: None,
            title: None,
            half_life: 5.3,
            rise_duration: 0.85,
            domain: None,
            start_hour: 5.5,
            end_hour: 32.,
            max_value: None,
            threshold: None,
            threshold_label: None,
            marker_hour: 23.,
            marker_label: "BED 23:00".into(),
            unit: "MG STILL IN YOU".into(),
            accent_color: None,
            format_x: None,
            format_value: None,
            show_x_labels: false,
            dot_spacing: 7.,
            theme: DotMatrixTheme::Auto,
            height: 290.,
            on_scrub: None,
        }
    }

    /// The impulses of the curve. They are not drawn when there is `data`.
    pub fn events(mut self, events: impl IntoIterator<Item = DotMatrixEvent>) -> Self {
        self.events = events.into_iter().collect();
        self
    }

    /// One series of values, in place of the events.
    pub fn data(mut self, points: impl IntoIterator<Item = DotMatrixPoint>) -> Self {
        self.data = Some(Data::Series(points.into_iter().collect()));
        self
    }

    /// A series for each range, in place of the events, with a button for each.
    pub fn ranges<K: Into<SharedString>>(mut self, ranges: impl IntoIterator<Item = (K, Vec<DotMatrixPoint>)>) -> Self {
        self.data = Some(Data::Ranges(
            ranges
                .into_iter()
                .map(|(range, points)| (range.into(), points))
                .collect(),
        ));
        self
    }

    /// The range shown first (the first one by default).
    pub fn default_range(mut self, range: impl Into<SharedString>) -> Self {
        self.default_range = Some(range.into());
        self
    }

    /// A title above the value, which is then over the chart rather than beside the marker, as with ranges.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The half-life of the decay, in units of the timeline (5.3 by default).
    pub fn half_life(mut self, half_life: f64) -> Self {
        self.half_life = half_life;
        self
    }

    /// How long an impulse rises, in units of the timeline (0.85 by default).
    pub fn rise_duration(mut self, duration: f64) -> Self {
        self.rise_duration = duration;
        self
    }

    /// The ends of the x axis, in place of the hours and of the ends of the data.
    pub fn domain(mut self, min: f64, max: f64) -> Self {
        self.domain = Some((min, max));
        self
    }

    /// The hour the timeline starts at (5.5 by default).
    pub fn start_hour(mut self, hour: f64) -> Self {
        self.start_hour = hour;
        self
    }

    /// The hour the timeline ends at (32 by default: 08:00 of the next day).
    pub fn end_hour(mut self, hour: f64) -> Self {
        self.end_hour = hour;
        self
    }

    /// The top of the y axis (185 by default with events, 18% above the highest value with data).
    pub fn max_value(mut self, max: f64) -> Self {
        self.max_value = Some(max);
        self
    }

    /// The value of the dashed line, or `None` for no line (50 by default with events, `None` with data).
    pub fn threshold(mut self, threshold: impl Into<Option<f64>>) -> Self {
        self.threshold = Some(threshold.into());
        self
    }

    /// The label beside the dashed line (its value by default).
    pub fn threshold_label(mut self, label: impl Into<SharedString>) -> Self {
        self.threshold_label = Some(label.into());
        self
    }

    /// Where the marker rests with events (23 by default).
    pub fn marker_hour(mut self, hour: f64) -> Self {
        self.marker_hour = hour;
        self
    }

    /// The label of the resting marker (`BED 23:00` by default).
    pub fn marker_label(mut self, label: impl Into<SharedString>) -> Self {
        self.marker_label = label.into();
        self
    }

    /// The unit after the value with events (`MG STILL IN YOU` by default).
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The color of the dots of `data` (the ink of the theme by default).
    pub fn accent_color(mut self, color: impl Into<Hsla>) -> Self {
        self.accent_color = Some(color.into());
        self
    }

    /// Formats a place on the x axis (`23:00` by default, or `Oct 13` with dates).
    pub fn format_x(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_x = Some(Rc::new(format));
        self
    }

    /// Formats the value read.
    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_value = Some(Rc::new(format));
        self
    }

    /// Whether to write five places under the bottom axis (`false` by default).
    pub fn show_x_labels(mut self, show: bool) -> Self {
        self.show_x_labels = show;
        self
    }

    /// The distance between dots, from 4 to 16px (7 by default).
    pub fn dot_spacing(mut self, spacing: f32) -> Self {
        self.dot_spacing = spacing;
        self
    }

    /// The colors to draw in (the app's by default).
    pub fn theme(mut self, theme: DotMatrixTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The height of the plot (290 by default).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Runs `handler` when what is hovered or pinned changes, with `None` when nothing is, as at first.
    pub fn on_scrub(mut self, handler: impl Fn(Option<&DotMatrixSample>, &mut Window, &mut App) + 'static) -> Self {
        self.on_scrub = Some(Rc::new(handler));
        self
    }
}

/// `DEFAULT_EVENTS`.
fn default_events() -> Vec<DotMatrixEvent> {
    vec![
        DotMatrixEvent::new(7.8, 68.)
            .color(hex(0x2563eb))
            .label("Morning coffee"),
        DotMatrixEvent::new(11.2, 82.).label("Midday espresso"),
        DotMatrixEvent::new(16., 82.).label("Afternoon brew"),
    ]
}

/* ---------------------------------- the curve --------------------------------- */

fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let span = if edge1 == edge0 { 1. } else { edge1 - edge0 };
    let t = ((x - edge0) / span).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

type Rgb = [u8; 3];

/// `parseHex` of a color: its bytes, without its alpha.
fn bytes(color: Hsla) -> Rgb {
    let Rgba { r, g, b, .. } = color.into();
    [r, g, b].map(|c| (c * 255.).round() as u8)
}

/// `formatHour`: `23:00`, wrapped to a day.
fn format_hour(hour: f64) -> String {
    let minutes = js_round(hour * 60.).rem_euclid(1440.) as u32;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// `dateFormatter`: `Oct 13`.
fn format_day(ms: f64) -> String {
    let (_, month, day) = chart::civil_from_days((ms / DAY_MS).floor() as i64);
    format!("{} {day}", chart::MONTHS[month as usize - 1])
}

/// The curve at a place, and how its dots there are lit.
#[derive(Clone, Debug, PartialEq)]
struct Sample {
    total: f64,
    spine_glow: f64,
    tail_glow: f64,
    rgb: Rgb,
    nearest_label: Option<SharedString>,
}

/// A value of a series at its place.
#[derive(Clone, Debug)]
struct Placed {
    x: f64,
    value: f64,
    rgb: Rgb,
    label: Option<SharedString>,
}

/// What the chart draws.
enum Curve {
    Events {
        /// In the order they start.
        events: Vec<DotMatrixEvent>,
        half_life: f64,
        rise: f64,
        ink: Rgb,
    },
    Series {
        /// From left to right.
        points: Vec<Placed>,
        max_y: f64,
        ink: Rgb,
    },
}

impl Curve {
    fn sample(&self, x: f64) -> Sample {
        match self {
            Curve::Events {
                events,
                half_life,
                rise,
                ink,
            } => evaluate_events(x, events, *half_life, *rise, *ink),
            Curve::Series { points, max_y, ink } => evaluate_series(x, points, *max_y, *ink),
        }
    }
}

/// `evaluateEvents`.
fn evaluate_events(x: f64, events: &[DotMatrixEvent], default_half_life: f64, rise: f64, ink: Rgb) -> Sample {
    let (mut total, mut spine_glow, mut tail_glow) = (0., 0f64, 0f64);
    let (mut weights, mut mixed) = (0., [0.; 3]);
    let (mut nearest_label, mut nearest) = (None, 1.1);
    let rise = rise.max(0.05);
    for event in events.iter().filter(|event| x >= event.x) {
        let dt = x - event.x;
        let half_life = event.half_life.unwrap_or(default_half_life).max(0.25);
        let after_peak = dt - rise;
        let (part, highlight, tail) = if dt < rise {
            let u = dt / rise;
            (event.amount * smoothstep(0., 1., u), 0.5 + 0.5 * u, 0.65)
        } else {
            (
                event.amount * 0.5f64.powf(after_peak / half_life),
                (-after_peak / (half_life * 0.22).max(0.6)).exp(),
                (-after_peak / (half_life * 1.1)).exp(),
            )
        };
        total += part;
        spine_glow = spine_glow.max(highlight);
        tail_glow = tail_glow.max(tail);

        let to_peak = (dt - rise * 0.7).abs();
        if to_peak < nearest
            && let Some(label) = event.label.as_ref().filter(|label| !label.is_empty())
        {
            nearest = to_peak;
            nearest_label = Some(label.clone());
        }

        let weight = (-after_peak.max(0.) / 2.2).exp() * (0.4 + event.amount / 120.);
        for (sum, c) in mixed.iter_mut().zip(event.color.map_or(ink, bytes)) {
            *sum += c as f64 * weight;
        }
        weights += weight;
    }
    Sample {
        total,
        spine_glow,
        tail_glow,
        rgb: if weights > 0.0001 {
            mixed.map(|sum| js_round(sum / weights) as u8)
        } else {
            ink
        },
        nearest_label,
    }
}

/// `evaluateDataSeries`.
fn evaluate_series(x: f64, points: &[Placed], max_y: f64, ink: Rgb) -> Sample {
    let at = |point: &Placed, spine_glow: f64, tail_glow: f64| Sample {
        total: point.value,
        spine_glow,
        tail_glow,
        rgb: point.rgb,
        nearest_label: point.label.clone(),
    };
    let (first, last) = match points {
        [] => {
            return Sample {
                total: 0.,
                spine_glow: 0.,
                tail_glow: 0.,
                rgb: ink,
                nearest_label: None,
            };
        }
        [only] => return at(only, 0.7, 0.8),
        [first, .., last] => (first, last),
    };
    if x <= first.x {
        return at(first, 0.65, 0.8);
    }
    if x >= last.x {
        return at(last, 0.75, 0.85);
    }
    // The last point at or before `x`, and the one after it.
    let hi = points.partition_point(|point| point.x <= x);
    let lo = hi - 1;
    let (p1, p2) = (&points[lo], &points[hi]);
    let p0 = points[lo.saturating_sub(1)].value;
    let p3 = points[(hi + 1).min(points.len() - 1)].value;
    let t = (x - p1.x) / (p2.x - p1.x).max(1e-6);
    let (v1, v2) = (p1.value, p2.value);
    let curve = v1 + 0.5 * t * (v2 - p0 + t * (2. * p0 - 5. * v1 + 4. * v2 - p3 + t * (3. * (v1 - v2) + p3 - p0)));

    let total = curve.max(0.);
    let scale = max_y.max(1.);
    let level = (total / scale).clamp(0., 1.);
    let slope = ((v2 - v1) / scale * 4.).clamp(-0.35, 0.5);
    let nearest = if t < 0.5 { p1 } else { p2 };
    Sample {
        total,
        spine_glow: (0.45 + level * 0.4 + slope.max(0.)).clamp(0.35, 1.),
        tail_glow: (0.55 + level * 0.45).clamp(0.5, 1.),
        rgb: nearest.rgb,
        nearest_label: nearest.label.clone(),
    }
}

/* ---------------------------------- the dots ---------------------------------- */

/// `plotGeom`: where the dots are in the chart, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plot {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

impl Plot {
    /// The bottom axis.
    fn base(&self) -> f32 {
        self.top + self.height + 8.
    }
}

/// The ends of the axes.
#[derive(Clone, Copy, Debug)]
struct Axes {
    x_min: f64,
    x_max: f64,
    max_y: f64,
}

impl Axes {
    fn span(&self) -> f64 {
        (self.x_max - self.x_min).max(1e-6)
    }

    /// How far along the x axis `x` is, from 0 to 1.
    fn along(&self, x: f64) -> f32 {
        ((x - self.x_min) / self.span()).clamp(0., 1.) as f32
    }
}

/// A dot of the halftone, in pixels from the top left of the chart.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    x: f32,
    y: f32,
    radius: f32,
    rgb: Rgb,
    alpha: f32,
}

/// The dots: a faint grid, larger and brighter under the curve.
fn halftone(curve: &Curve, plot: Plot, axes: Axes, spacing: f32, dark: bool) -> Vec<Spot> {
    let step = spacing.clamp(4., 16.);
    let (cols, rows) = ((plot.width / step).floor(), (plot.height / step).floor());
    let step_x = if cols > 0. { plot.width / cols } else { step };
    let step_y = if rows > 0. { plot.height / rows } else { step };
    let (grid_rgb, grid_alpha, grid_radius) = if dark {
        ([255; 3], 0.085, 0.72)
    } else {
        ([17, 17, 20], 0.14, 0.8)
    };
    let max_y = axes.max_y;
    let band = max_y * 0.045;
    let mut spots = Vec::with_capacity((cols as usize + 1) * (rows as usize + 1));
    for col in 0..=cols as usize {
        let sample = curve.sample(axes.x_min + col as f64 / cols.max(1.) as f64 * axes.span());
        let level = sample.total;
        for row in 0..=rows as usize {
            let mut spot = Spot {
                x: plot.left + col as f32 * step_x,
                y: plot.top + row as f32 * step_y,
                radius: grid_radius,
                rgb: grid_rgb,
                alpha: grid_alpha,
            };
            let value = (1. - row as f64 / rows.max(1.) as f64) * max_y;
            if level > max_y * 0.005 {
                let upper = 1. - smoothstep(level - band * 0.6, level + band, value);
                let lower = smoothstep(-band, band * 1.6, value);
                let height = (value / level.max(1e-6)).clamp(0., 1.);
                let intensity = upper
                    * lower
                    * (0.14 + 0.86 * sample.spine_glow)
                    * (0.32 + 0.68 * height.powf(0.75))
                    * (0.45 + 0.55 * sample.tail_glow);
                if intensity > 0.025 {
                    let lit = intensity.clamp(0., 1.);
                    let (radius, alpha) = if dark {
                        (0.75 + lit * 1.95, (0.14 + intensity * 0.86).clamp(0., 1.))
                    } else {
                        // The middle tones are lifted on white, so that the tails stay crisp.
                        let boosted = lit.powf(0.65);
                        (0.95 + boosted * 1.9, (0.28 + boosted * 0.72).clamp(0., 1.))
                    };
                    spot.radius = radius as f32;
                    spot.alpha = grid_alpha.max(alpha as f32);
                    spot.rgb = sample.rgb;
                }
            }
            spots.push(spot);
        }
    }
    spots
}

/// Draws `spots` into a BMP of `width` × `height` pixels, `scale` of them to a pixel of the chart. A dot covers a pixel
/// by how far the pixel's center is inside its edge, as Chrome's canvas smooths a circle.
fn draw_spots(spots: &[Spot], (width, height): (usize, usize), scale: f32) -> Vec<u8> {
    let mut bitmap = Vec::new();
    let pixels = canvas_2d::bmp(&mut bitmap, width, height);
    for spot in spots {
        let (x, y, r) = (spot.x * scale, spot.y * scale, spot.radius * scale);
        let reach = |center: f32, end: usize| {
            let from = (center - r - 1.).floor().max(0.) as usize;
            let to = (center + r + 1.).ceil().clamp(0., end as f32) as usize;
            from..to
        };
        for row in reach(y, height) {
            for col in reach(x, width) {
                let away = (col as f32 + 0.5 - x).hypot(row as f32 + 0.5 - y);
                let alpha = (r + 0.5 - away).clamp(0., 1.) * spot.alpha;
                if alpha <= 0. {
                    continue;
                }
                let at = (row * width + col) * 4;
                let pixel = &mut pixels[at..at + 4];
                // Over what is there already, in colors that are not multiplied by their alpha.
                let under = pixel[3] as f32 / 255. * (1. - alpha);
                let covered = alpha + under;
                let [red, green, blue] = spot.rgb;
                for (channel, color) in pixel.iter_mut().zip([blue, green, red]) {
                    *channel = ((color as f32 * alpha + *channel as f32 * under) / covered).round() as u8;
                }
                pixel[3] = (covered * 255.).round() as u8;
            }
        }
    }
    bitmap
}

/// The picture of the dots, kept while they stay the same.
#[derive(Default)]
struct Halftone {
    spots: Vec<Spot>,
    size: (usize, usize),
    scale: f32,
    image: Option<Arc<RenderImage>>,
}

impl Halftone {
    /// Draws `spots` if they are not the ones in the picture, and returns the picture that this leaves unused.
    fn update(&mut self, spots: Vec<Spot>, size: (usize, usize), scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
        if self.image.is_some() && self.spots == spots && self.size == size && self.scale == scale {
            return None;
        }
        let drawn = Self {
            image: canvas_2d::bmp_image(draw_spots(&spots, size, scale), cx),
            spots,
            size,
            scale,
        };
        std::mem::replace(self, drawn).image
    }
}

/* --------------------------------- the marker --------------------------------- */

/// Where the marker is, and what moves it.
struct Scrub {
    /// The range chosen with its button.
    range: Option<SharedString>,
    hover: Option<f64>,
    pinned: Option<f64>,
    dragging: bool,
    had_focus: bool,
    /// What `on_scrub` was last given (`None` before its first call).
    told: Option<Option<DotMatrixSample>>,
}

impl Scrub {
    /// `onPointerDown` at `x`: pins it, or lets it go when it is already pinned within `near`.
    fn press(&mut self, x: f64, near: f64) {
        self.dragging = true;
        self.hover = Some(x);
        self.pinned = match self.pinned {
            Some(pinned) if (pinned - x).abs() < near => None,
            _ => Some(x),
        };
    }

    /// `onPointerMove` at `x`.
    fn follow(&mut self, x: f64) {
        self.hover = Some(x);
        if self.dragging {
            self.pinned = Some(x);
        }
    }

    /// `onDoubleClick`, Escape, `onBlur` and a change of range.
    fn clear(&mut self) {
        self.hover = None;
        self.pinned = None;
    }
}

/// The ring of `focus-visible:ring-2 focus-visible:ring-inset` in the plot at `bounds`, cut to the rounded corners of
/// the card, whose top is the plot's when there is no header.
fn inset_ring(window: &mut Window, bounds: Bounds<Pixels>, radius: f32, header: bool, width: f32, color: Hsla) {
    let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let top = if header { 0. } else { radius };
    let card = canvas_2d::rounded_rect(x, y, w, h, [top, top, radius, radius]);
    for (left, up, wide, high) in [
        (x, y, w, width),
        (x, y + h - width, w, width),
        (x, y + width, width, h - width * 2.),
        (x + w - width, y + width, width, h - width * 2.),
    ] {
        let side = [
            (left, up),
            (left + wide, up),
            (left + wide, up + high),
            (left, up + high),
        ];
        canvas_2d::fill_clipped(window, &side, &[&card], color);
    }
}

/// What a `<button>` of the ranges does.
type Choose = Rc<dyn Fn(&mut Window, &mut App)>;

/// A button of the ranges.
fn range_button(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    label: SharedString,
    selected: bool,
    dark: bool,
    choose: Choose,
) -> impl IntoElement + use<> {
    let ink = |light: u32, night: u32| hex(if dark { night } else { light });
    let focus = keyed_focus(window, cx, key(&id, "focus"), true);
    let focus_visible = focus::is_focus_visible(&focus, window, cx);
    // `transition-colors`
    let on = motion::animate(
        window,
        cx,
        key(&id, "on"),
        if selected { 1. } else { 0. },
        Tween::TAILWIND,
    );
    let ground = if dark { chart::white(0.12) } else { hex(WHITE) };
    let strong = ink(NEUTRAL_900, NEUTRAL_50);
    let rest = motion::mix_css(ink(NEUTRAL_500, NEUTRAL_400), strong, on);
    let hovered = motion::mix_css(ink(NEUTRAL_900, NEUTRAL_100), strong, on);
    let Ring::Outside(width, color) = if dark {
        Ring::Outside(2., chart::white(0.4))
    } else {
        Ring::Outside(2., hex(NEUTRAL_400).opacity(0.7))
    };
    div()
        .id(id)
        .relative()
        .cursor_pointer()
        .rounded_full()
        .bg(motion::mix_css(gpui::transparent_black(), ground, on))
        .when(selected, |button| button.tw_shadow_xs())
        .px_2p5()
        .py_1()
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(label)
        .when(focus_visible, |button| {
            button.child(focus::outline(px(9999.), width, 0., color))
        })
        .track_focus(&focus)
        .on_click(move |_, window, cx| choose(window, cx))
        .hover_colors(HoverColors::default().text(rest, hovered))
}

impl RenderOnce for DotMatrixChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = match self.theme {
            DotMatrixTheme::Auto => theme.is_dark(),
            DotMatrixTheme::Light => false,
            DotMatrixTheme::Dark => true,
        };
        let ink = |light: u32, night: u32| hex(if dark { night } else { light });
        let id = self.id.clone();
        let focus = keyed_focus(window, cx, key(&id, "focus"), true);
        let state = window.use_keyed_state(key(&id, "scrub"), cx, |_, _| Scrub {
            range: self.default_range.clone(),
            hover: None,
            pinned: None,
            dragging: false,
            had_focus: false,
            told: None,
        });

        // The range chosen, or `defaultRange` or the first when there is none of that name.
        let ranges: Vec<SharedString> = match &self.data {
            Some(Data::Ranges(ranges)) => ranges.iter().map(|(range, _)| range.clone()).collect(),
            _ => Vec::new(),
        };
        let range = state.update(cx, |state, _| {
            // `onBlur`
            if chart::blurred(&mut state.had_focus, &focus, window) {
                state.clear();
            }
            let known = |range: &Option<SharedString>| range.as_ref().and_then(|r| ranges.iter().position(|k| k == r));
            let range = known(&state.range).or(known(&self.default_range)).unwrap_or(0);
            state.range = ranges.get(range).cloned();
            range
        });
        let has_ranges = matches!(self.data, Some(Data::Ranges(_)));
        let points = match self.data {
            None => None,
            Some(Data::Series(points)) => Some(points),
            Some(Data::Ranges(ranges)) => Some(
                ranges
                    .into_iter()
                    .nth(range)
                    .map(|(_, points)| points)
                    .unwrap_or_default(),
            ),
        };

        let dates = points
            .iter()
            .flatten()
            .any(|point| point.date.is_some_and(|date| date > 1e10));
        let format_x = self
            .format_x
            .unwrap_or_else(|| Rc::new(if dates { format_day } else { format_hour }));
        let ink_rgb = bytes(ink(0x111113, 0xf5f5f5));
        let accent = self.accent_color.map_or(ink_rgb, bytes);
        let series = points.map(|points| {
            let mut series: Vec<Placed> = points
                .into_iter()
                .enumerate()
                .map(|(index, point)| Placed {
                    x: point.date.or(point.x).unwrap_or(index as f64),
                    value: point.value,
                    rgb: point.color.map_or(accent, bytes),
                    label: point.label.filter(|label| !label.is_empty()),
                })
                .collect();
            series.sort_by(|a, b| a.x.total_cmp(&b.x));
            series
        });

        let (x_min, x_max) = match (self.domain, series.as_deref()) {
            (Some((min, max)), _) => (min, if max > min { max } else { min + 1. }),
            (None, Some([first, .., last])) => (first.x, last.x),
            _ => (self.start_hour, self.end_hour),
        };
        let max_y = match (self.max_value, series.as_deref()) {
            (Some(max), _) if max.is_finite() && max > 0. => max,
            (_, Some(series @ [_, ..])) => {
                let floor = self.threshold.flatten().unwrap_or(0.).max(10.);
                (series.iter().map(|point| point.value).fold(floor, f64::max) * 1.18).ceil()
            }
            _ => 185.,
        };
        let axes = Axes { x_min, x_max, max_y };
        let has_data = series.is_some();
        let first_value = series.as_deref().and_then(|series| match series {
            [first, _, ..] if first.value != 0. => Some(first.value),
            _ => None,
        });
        let threshold = self.threshold.unwrap_or(if has_data { None } else { Some(50.) });
        let rest_x = if has_data {
            x_max
        } else {
            self.marker_hour.min(x_max).max(x_min)
        };
        let curve = match series {
            Some(points) => Curve::Series {
                points,
                max_y,
                ink: ink_rgb,
            },
            None => {
                let mut events = self.events;
                events.sort_by(|a, b| a.x.total_cmp(&b.x));
                Curve::Events {
                    events,
                    half_life: self.half_life,
                    rise: self.rise_duration,
                    ink: ink_rgb,
                }
            }
        };

        let scrubbed = {
            let state = state.read(cx);
            state.hover.or(state.pinned)
        };
        let interactive = scrubbed.is_some();
        let active_x = scrubbed.unwrap_or(rest_x);
        let sample = curve.sample(active_x);
        let place = format_x(active_x);
        if let Some(on_scrub) = self.on_scrub {
            let now = interactive.then(|| DotMatrixSample {
                x: active_x,
                value: sample.total,
                formatted_x: place.clone().into(),
            });
            let changed = state.update(cx, |state, _| {
                let changed = state.told.as_ref() != Some(&now);
                state.told = Some(now.clone());
                changed
            });
            if changed {
                window.defer(cx, move |window, cx| on_scrub(now.as_ref(), window, cx));
            }
        }
        let label = match (&sample.nearest_label, interactive) {
            (Some(near), true) => format!("{place} · {near}"),
            (None, true) => place,
            _ if has_data => place,
            _ => self.marker_label.to_string(),
        };
        let value = match &self.format_value {
            Some(format) => format(sample.total),
            None if has_data => chart::compact_format(sample.total),
            None if self.unit.is_empty() => format!("{}", js_round(sample.total)),
            None => format!("{} {}", js_round(sample.total), self.unit),
        };

        let title = self.title.filter(|title| !title.is_empty());
        let has_header = title.is_some() || has_ranges;
        // `text-neutral-400` or `text-neutral-500`
        let quiet = ink(NEUTRAL_500, NEUTRAL_400);
        let header = has_header.then(|| {
            let delta = first_value.map(|first| (sample.total - first) / first.abs() * 100.);
            // `items-baseline`: 24px on a 32px line, and 11px on a 16.5px one.
            let [value_top, small_top] = baseline_margins([baseline(24., 32.), baseline(11., 16.5)]);
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .justify_between()
                .gap_3()
                .px_5()
                .pt_4()
                .child(
                    div()
                        .min_w_0()
                        .children(title.map(|title| {
                            div()
                                .text_size(px(11.))
                                .text_color(quiet)
                                .child(TrackedText::new(title.to_uppercase(), 0.08).wrap())
                        }))
                        .child(
                            div()
                                .mt_1()
                                .flex()
                                .items_start()
                                .gap_2p5()
                                .child(
                                    div()
                                        .mt(value_top)
                                        .tw_text_2xl()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tw_tabular_nums()
                                        .text_color(ink(NEUTRAL_900, NEUTRAL_50))
                                        // `tracking-tight`
                                        .child(text::tracked(&value, 24., -0.025)),
                                )
                                .children(delta.map(|delta| {
                                    let up = delta >= 0.;
                                    div()
                                        .mt(small_top)
                                        .text_size(px(11.))
                                        .tw_tabular_nums()
                                        .text_color(if up {
                                            ink(EMERALD_600, EMERALD_400)
                                        } else {
                                            ink(ROSE_600, ROSE_400)
                                        })
                                        .child(format!("{}{}%", if up { "+" } else { "-" }, one_decimal(delta.abs())))
                                }))
                                .when(interactive, |row| {
                                    row.child(
                                        text::tracked(&label.to_uppercase(), 11., 0.06)
                                            .mt(small_top)
                                            .text_color(quiet),
                                    )
                                }),
                        ),
                )
                .when(ranges.len() > 1, |header| {
                    header.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_0p5()
                            .rounded_full()
                            .p_0p5()
                            .bg(if dark { chart::white(0.06) } else { chart::black(0.045) })
                            .children(ranges.iter().enumerate().map(|(index, name)| {
                                let (state, name) = (state.clone(), name.clone());
                                let label = name.clone();
                                let choose = Rc::new(move |_: &mut Window, cx: &mut App| {
                                    state.update(cx, |state, cx| {
                                        state.range = Some(name.clone());
                                        state.clear();
                                        cx.notify();
                                    })
                                });
                                range_button(
                                    window,
                                    cx,
                                    key_at(&id, "range", index),
                                    label,
                                    index == range,
                                    dark,
                                    choose,
                                )
                            })),
                    )
                })
        });

        let measured = Measured::new(window, cx, key(&id, "size"));
        let width = measured.width(cx, 560.);
        let height = self.height;
        let plot = {
            let (left, right) = (20., if threshold.is_some() { 42. } else { 20. });
            let top = if has_header { 16. } else { 46. };
            let bottom = if self.show_x_labels { 30. } else { 22. };
            Plot {
                left,
                top,
                width: (width - left - right).max(100.),
                height: (height - top - bottom).max(100.),
            }
        };
        let marker_px = plot.left + axes.along(active_x) * plot.width;

        let ready = measured.is_measured(cx) && width > 0. && height > 0.;
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let ring = focus_visible.then(|| button_ring(&theme));
        let radius = f32::from(theme.rounded_2xl());
        let picture = window.use_keyed_state(key(&id, "dots"), cx, |_, _| Halftone::default());
        let drawing = ready.then(|| {
            let spots = halftone(&curve, plot, axes, self.dot_spacing, dark);
            let threshold = threshold
                .filter(|threshold| (0. ..=max_y).contains(threshold))
                .map(|threshold| {
                    let label = self
                        .threshold_label
                        .map_or(format!("{threshold}"), |label| label.to_string());
                    (plot.top + (1. - threshold / max_y) as f32 * plot.height, label)
                });
            let places: Vec<String> = (0..=4)
                .filter(|_| self.show_x_labels)
                .map(|t| format_x(x_min + t as f64 / 4. * axes.span()))
                .collect();
            let marker = (!has_header || interactive).then_some(marker_px);
            let shade = move |light: f32, night: f32| {
                if dark {
                    chart::white(night)
                } else {
                    hex(0x111114).alpha(light)
                }
            };
            let state = state.clone();
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox, window, cx| {
                    let origin = bounds.origin;
                    if let Some(Ring::Outside(width, color)) = ring {
                        inset_ring(window, bounds, radius, has_header, width, color);
                    }
                    paint_dots(window, cx, &picture, origin, (width, height), spots);
                    if let Some((y, label)) = &threshold {
                        let right = plot.left + plot.width;
                        chart::dashed_line(
                            window,
                            origin,
                            (plot.left, *y),
                            (right, *y),
                            1.,
                            &[2., 4.],
                            shade(0.28, 0.2),
                        );
                        let style = TextStyle::new(cx, 11., shade(0.65, 0.48));
                        let at = (right + 10., *y + CANVAS_MIDDLE * 11.);
                        chart::text(
                            window,
                            cx,
                            origin,
                            at,
                            label,
                            Anchor::Start,
                            Baseline::Alphabetic,
                            &style,
                        );
                    }

                    // The bottom axis and its 10 ticks, as one shape: they are translucent and cross.
                    let base = plot.base();
                    let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
                    let mut axis = Mesh::new();
                    axis.line(at(plot.left, base), at(plot.left + plot.width, base), 1., false);
                    for tick in 0..=9 {
                        let x = plot.left + tick as f32 / 9. * plot.width;
                        axis.line(at(x, base), at(x, base + 4.), 1., false);
                    }
                    axis.paint(window, shade(0.16, 0.1));
                    let style = TextStyle::new(cx, 10., shade(0.55, 0.38));
                    for (t, place) in places.iter().enumerate() {
                        let anchor = match t {
                            0 => Anchor::Start,
                            4 => Anchor::End,
                            _ => Anchor::Middle,
                        };
                        let at = (plot.left + t as f32 / 4. * plot.width, base + 7. + CANVAS_TOP * 10.);
                        chart::text(window, cx, origin, at, place, anchor, Baseline::Alphabetic, &style);
                    }

                    if let Some(x) = marker {
                        let top = if has_header { plot.top } else { 14. };
                        let color = shade(0.55, 0.55);
                        chart::rect(window, origin, x.round(), top, 1., base + 4. - top, 0., color);
                    }
                    follow_pointer(window, &hitbox, bounds, &state, plot, axes);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        });

        // The marker's label: right of it, or left of it near the right end.
        let beside = (!has_header && ready).then(|| {
            let flip = marker_px > width - 195.;
            let inset = if flip {
                (width - marker_px + 8.).max(12.)
            } else {
                marker_px + 8.
            };
            div()
                .absolute()
                .top_3()
                .map(|beside| {
                    if flip {
                        beside.right(px(inset)).items_end()
                    } else {
                        beside.left(px(inset))
                    }
                })
                .max_w(px((width - inset).max(0.)))
                .flex()
                .flex_col()
                .text_size(px(11.))
                .line_height(relative(1.35))
                .tw_tabular_nums()
                .child(
                    div()
                        .max_w_full()
                        .min_w_0()
                        .text_color(quiet)
                        .child(TrackedText::new(label.to_uppercase(), 0.06).truncate()),
                )
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ink(NEUTRAL_900, NEUTRAL_100))
                        .child(TrackedText::new(value.to_uppercase(), 0.06)),
                )
        });

        let key_state = state.clone();
        let key_focus = focus.clone();
        let (y1, y2) = if dark { (0.08, 0.4) } else { (0.04, 0.2) };
        div()
            .w_full()
            .line_height(relative(1.5))
            .rounded(theme.rounded_2xl())
            .bg(ink(WHITE, 0x09090b))
            .shadow(vec![
                shadow(0., 1., 2., 0., chart::black(y1)),
                shadow(0., 18., 36., -28., chart::black(y2)),
            ])
            .children(header)
            .child(
                div()
                    .id(key(&id, "plot"))
                    .relative()
                    .w_full()
                    .h(px(height))
                    .cursor(CursorStyle::Crosshair)
                    .track_focus(&focus)
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        chart::key_pressed(event, &key_focus, window, cx);
                        let keystroke = &event.keystroke;
                        let held = &keystroke.modifiers;
                        if held.control || held.alt || held.platform {
                            return;
                        }
                        let span = x_max - x_min;
                        let step = if held.shift { span * 0.05 } else { span * 0.015 };
                        let step = match keystroke.key.as_str() {
                            "right" | "up" => step,
                            "left" | "down" => -step,
                            "escape" => {
                                key_state.update(cx, |state, cx| {
                                    state.clear();
                                    cx.notify();
                                });
                                return;
                            }
                            _ => return,
                        };
                        cx.stop_propagation();
                        key_state.update(cx, |state, cx| {
                            state.pinned = Some((state.pinned.unwrap_or(rest_x) + step).min(x_max).max(x_min));
                            cx.notify();
                        });
                    })
                    .child(measured.probe())
                    .children(drawing)
                    .children(beside),
            )
    }
}

/// How far below its `y` canvas puts the baseline of a text in Geist, in ems, with `textBaseline = "middle"` and with
/// `"top"`: what Chrome's `measureText` gives.
const CANVAS_MIDDLE: f32 = 0.273;
const CANVAS_TOP: f32 = 0.773;

/// Paints `spots` from the picture `kept`, drawing it again if they changed.
fn paint_dots(
    window: &mut Window,
    cx: &mut App,
    kept: &Entity<Halftone>,
    origin: Point<Pixels>,
    (width, height): (f32, f32),
    spots: Vec<Spot>,
) {
    let scale = window.scale_factor();
    let pixels = ((width * scale) as usize, (height * scale) as usize);
    let (stale, image) = kept.update(cx, |kept, cx| {
        (kept.update(spots, pixels, scale, cx), kept.image.clone())
    });
    if let Some(stale) = stale {
        window.drop_image(stale).ok();
    }
    if let Some(image) = image {
        // The picture's own size: a pixel of it is a pixel of the screen.
        let area = Bounds::new(origin, size(px(pixels.0 as f32 / scale), px(pixels.1 as f32 / scale)));
        window.paint_image(area, area, Corners::default(), image, 0, false).ok();
    }
}

/// Moves the marker of `state` with the pointer over `hitbox`, and wherever it is while its button is held
/// (`setPointerCapture`).
fn follow_pointer(
    window: &mut Window,
    hitbox: &gpui::Hitbox,
    bounds: Bounds<Pixels>,
    state: &Entity<Scrub>,
    plot: Plot,
    axes: Axes,
) {
    // `xFromPointer`
    let x_at = move |position: Point<Pixels>| {
        let along = ((f32::from(position.x - bounds.origin.x) - plot.left) / plot.width).clamp(0., 1.);
        axes.x_min + along as f64 * (axes.x_max - axes.x_min)
    };
    let (down, down_hitbox) = (state.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left || !down_hitbox.is_hovered(window) {
            return;
        }
        // `e.preventDefault()`: a press does not take the focus.
        window.prevent_default();
        down.update(cx, |state, cx| {
            state.press(x_at(event.position), (axes.x_max - axes.x_min) * 0.015);
            cx.notify();
        });
    });
    let (moved, move_hitbox) = (state.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let over = move_hitbox.is_hovered(window);
        moved.update(cx, |state, cx| {
            if over || state.dragging {
                state.follow(x_at(event.position));
                cx.notify();
            } else if state.hover.take().is_some() {
                cx.notify();
            }
        });
    });
    let (up, up_hitbox) = (state.clone(), hitbox.clone());
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
            return;
        }
        let over = up_hitbox.is_hovered(window);
        up.update(cx, |state, cx| {
            if !std::mem::take(&mut state.dragging) {
                return;
            }
            if !over {
                state.hover = None;
            } else if event.click_count == 2 {
                state.clear();
            }
            cx.notify();
        });
    });
    let left = state.clone();
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        left.update(cx, |state, cx| {
            if !state.dragging && state.hover.take().is_some() {
                cx.notify();
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const INK: Rgb = [245; 3];

    fn coffees(x: f64) -> Sample {
        evaluate_events(x, &default_events(), 5.3, 0.85, INK)
    }

    #[test]
    fn events_add_up_as_on_easyui_site() {
        // What easyui.site reads at the resting marker, and with the pointer at 616 and 700 of the page.
        assert_eq!(js_round(coffees(23.).total), 67.);
        assert_eq!(coffees(23.).nearest_label, None);
        for (x, hour, label, total) in [
            (147., "12:14", "Midday espresso", 123.),
            (231., "16:05", "Afternoon brew", 77.),
        ] {
            let at = 5.5 + x / 578. * 26.5;
            let sample = coffees(at);
            assert_eq!(format_hour(at), hour);
            assert_eq!(sample.nearest_label.as_deref(), Some(label));
            assert_eq!(js_round(sample.total), total);
        }
        // Before the first event, there is nothing, in the theme's ink.
        assert_eq!((coffees(6.).total, coffees(6.).rgb), (0., INK));
        assert_eq!(coffees(8.).rgb, [0x25, 0x63, 0xeb]);
    }

    #[test]
    fn a_series_goes_through_its_points() {
        let points: Vec<Placed> = [4., 9., 2., 6.]
            .into_iter()
            .enumerate()
            .map(|(x, value)| Placed {
                x: x as f64,
                value,
                rgb: INK,
                label: Some(format!("{x}").into()),
            })
            .collect();
        for (x, value) in [(-1., 4.), (0., 4.), (1., 9.), (2., 2.), (3., 6.), (9., 6.)] {
            assert_eq!(evaluate_series(x, &points, 10., INK).total, value);
        }
        let near = |x: f64| evaluate_series(x, &points, 10., INK).nearest_label;
        assert_eq!(near(1.4).as_deref(), Some("1"));
        assert_eq!(near(1.6).as_deref(), Some("2"));
        assert_eq!(evaluate_series(1., &[], 10., INK).total, 0.);
        assert_eq!(evaluate_series(7., &points[..1], 10., INK).total, 4.);
    }

    #[test]
    fn hours_wrap_to_a_day() {
        assert_eq!(format_hour(32.), "08:00");
        assert_eq!(format_hour(23.999), "00:00");
        assert_eq!(format_hour(-0.5), "23:30");
        assert_eq!(
            format_day(chart::days_from_civil(2026, 10, 13) as f64 * DAY_MS),
            "Oct 13"
        );
    }

    #[test]
    fn dots_are_larger_under_the_curve() {
        let curve = Curve::Series {
            points: vec![Placed {
                x: 0.,
                value: 50.,
                rgb: [1, 2, 3],
                label: None,
            }],
            max_y: 100.,
            ink: INK,
        };
        let plot = Plot {
            left: 20.,
            top: 46.,
            width: 70.,
            height: 100.,
        };
        let axes = Axes {
            x_min: 0.,
            x_max: 1.,
            max_y: 100.,
        };
        let spots = halftone(&curve, plot, axes, 7., true);
        // 11 columns of 15 rows, from the top of each down.
        assert_eq!(spots.len(), 11 * 15);
        assert_eq!((spots[0].x, spots[0].y, spots[0].radius), (20., 46., 0.72));
        assert_eq!((spots[14].x, spots[14].y), (20., 146.));
        let lit = &spots[8];
        assert!(lit.radius > 1. && lit.rgb == [1, 2, 3], "{lit:?}");
    }

    #[test]
    fn a_dot_covers_its_own_area() {
        let spot = Spot {
            x: 5.25,
            y: 5.5,
            radius: 1.5,
            rgb: [10, 20, 30],
            alpha: 1.,
        };
        let bitmap = draw_spots(&[spot], (22, 22), 2.);
        let pixels = &bitmap[canvas_2d::BMP_HEADER..];
        let covered: f32 = pixels.chunks(4).map(|pixel| pixel[3] as f32 / 255.).sum();
        assert!((covered - std::f32::consts::PI * 9.).abs() < 1., "{covered}");
        // Blue, green, red and alpha of the pixel in the middle.
        let middle = (11 * 22 + 10) * 4;
        assert_eq!(pixels[middle..middle + 4], [30, 20, 10, 255]);
    }

    #[test]
    fn a_press_pins_the_marker_and_one_on_it_lets_it_go() {
        let mut scrub = Scrub {
            range: None,
            hover: None,
            pinned: None,
            dragging: false,
            had_focus: false,
            told: None,
        };
        scrub.follow(3.);
        assert_eq!((scrub.hover, scrub.pinned), (Some(3.), None));
        scrub.press(3., 0.4);
        assert_eq!(scrub.pinned, Some(3.));
        scrub.follow(5.);
        assert_eq!(scrub.pinned, Some(5.));
        scrub.dragging = false;
        scrub.press(5.3, 0.4);
        assert_eq!((scrub.hover, scrub.pinned), (Some(5.3), None));
        scrub.press(9., 0.4);
        scrub.clear();
        assert_eq!((scrub.hover, scrub.pinned), (None, None));
    }
}
