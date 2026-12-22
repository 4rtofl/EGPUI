// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Stacked Area Chart (<https://easyui.site/components/stacked-area-chart>): the parts of a balance stacked
//! over time, with a button for each range, chips that hide a part, a tooltip that follows the pointer, and pins above
//! the plot for what others did.
//!
//! # Differences from EasyUI
//!
//! - A pin's left edge is on its line, as on easyui.site: framer-motion's `transform` takes the place of the
//!   `translateX(-50%)` that would center it.
//! - `ring-1` of the card is left out: on easyui.site, the card's inline `box-shadow` takes its place.
//! - The tooltip and the popover have no `backdrop-blur-sm`. Their ground is 95% opaque.
//! - The scaled avatar of a pin takes the pointer in its 24px box, not in the larger one.
//! - The arrow keys with Ctrl, Alt or Cmd are left to what holds the chart. EasyUI moves the crosshair with them too.
//! - `areaClassName` is [`StackedAreaSeries::area_colors`], a color for each theme. `label` of a range and
//!   `seriesKeys` of a pin are left out: EasyUI does not read them.
//! - A change of theme is drawn at once, without the card's `transition-colors duration-200`.
//! - `sm:` is a window at least 640px wide.
//! - `prefers-reduced-motion` is not read.
//! - `role`, `aria-*`, `ariaLabel` and `className` are left out: EGPUI fills no accessibility tree.

use std::{collections::HashMap, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, Corners, CursorStyle, DispatchPhase, ElementId, Entity, FontWeight, Global, Hitbox,
    HitboxBehavior, HoverListenerMode, Hsla, ImageSource, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseExitEvent, MouseMoveEvent, ObjectFit, ParentElement, PathBuilder, Pixels, Point, RenderImage, RenderOnce,
    SharedString, Styled, Window, canvas, div, img, point, prelude::*, px, relative,
};

use crate::auth_card::is_sm;
use crate::canvas_2d::{self, Mesh};
use crate::chart::{self, Anchor, Baseline, P, Ring, TextStyle, button_ring, hex, key, key_at};
use crate::focus::{self, keyed_focus};
use crate::hover::{HoverColors, HoverColorsExt};
use crate::layout::{self, Measured, slot_probe, use_slots};
use crate::motion::{self, Easing, Spring, Tween};
use crate::pointer::Hover;
use crate::pressable;
use crate::tailwind::{
    EMERALD_400, EMERALD_600, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600,
    NEUTRAL_800, NEUTRAL_900, NEUTRAL_950, TailwindShadow, TailwindText, WHITE,
};
use crate::text::{self, TrackedText};
use crate::theme::{ActiveTheme, shadow};

/// The ground of the area of a [`StackedAreaSeries`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Area {
    /// The color of the series.
    Series,
    /// A color for the light theme and one for the dark theme.
    Themed(Hsla, Hsla),
}

/// A part of the stack of a [`StackedAreaChart`].
#[derive(Clone, Debug, PartialEq)]
pub struct StackedAreaSeries {
    key: SharedString,
    label: SharedString,
    color: Hsla,
    area: Area,
    fill_opacity: f32,
}

impl StackedAreaSeries {
    /// The part whose value each [`StackedAreaPoint`] has under `key`, named `label`, with dots and an area of `color`.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, color: impl Into<Hsla>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: color.into(),
            area: Area::Series,
            fill_opacity: 1.,
        }
    }

    /// The color of the area, in place of the series' own.
    pub fn area_color(self, color: impl Into<Hsla>) -> Self {
        let color = color.into();
        self.area_colors(color, color)
    }

    /// The color of the area in the light theme and in the dark theme.
    pub fn area_colors(mut self, light: impl Into<Hsla>, dark: impl Into<Hsla>) -> Self {
        self.area = Area::Themed(light.into(), dark.into());
        self
    }

    /// The opacity of the area (1 by default).
    pub fn fill_opacity(mut self, opacity: f32) -> Self {
        self.fill_opacity = opacity;
        self
    }
}

/// The values of the series at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct StackedAreaPoint {
    label: SharedString,
    values: Vec<(SharedString, f64)>,
}

impl StackedAreaPoint {
    /// The moment named `label` ("Thu 14:00"), with a value for the key of each series. A series without one is 0.
    pub fn new<K: Into<SharedString>>(
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = (K, f64)>,
    ) -> Self {
        Self {
            label: label.into(),
            values: values.into_iter().map(|(key, value)| (key.into(), value)).collect(),
        }
    }

    fn value(&self, key: &SharedString) -> f64 {
        self.values
            .iter()
            .rev()
            .find_map(|(k, value)| (k == key).then_some(*value))
            .unwrap_or(0.)
    }
}

/// A dot in the color of a series: under the avatar of a [`StackedAreaPin`], or on the axis below it.
#[derive(Clone, Debug, PartialEq)]
pub struct StackedAreaMarker {
    series: SharedString,
    hollow: bool,
    offset: f32,
}

impl StackedAreaMarker {
    /// A dot in the color of the series of `key`.
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self {
            series: key.into(),
            hollow: false,
            offset: 0.,
        }
    }

    /// A ring in place of the dot.
    pub fn hollow(mut self) -> Self {
        self.hollow = true;
        self
    }

    /// How far right of the pin's line it is on the axis, in px (0 by default). It does nothing under an avatar.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }
}

/// What someone did at a moment of the range: an avatar above the plot with a line down to the axis.
#[derive(Clone)]
pub struct StackedAreaPin {
    id: SharedString,
    position: f64,
    actor: SharedString,
    summary: SharedString,
    avatar: Option<ImageSource>,
    variant: i32,
    secondary: Option<i32>,
    offset: f32,
    axis_markers: Vec<StackedAreaMarker>,
    badges_below: Vec<StackedAreaMarker>,
}

impl StackedAreaPin {
    /// `actor` doing `summary` at `position`, an index of the points of the range that may be between two of them.
    pub fn new(
        id: impl Into<SharedString>,
        position: f64,
        actor: impl Into<SharedString>,
        summary: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            position,
            actor: actor.into(),
            summary: summary.into(),
            avatar: None,
            variant: 0,
            secondary: None,
            offset: 0.,
            axis_markers: Vec::new(),
            badges_below: Vec::new(),
        }
    }

    /// A picture for the avatar, drawn in gray, in place of a built-in one.
    pub fn avatar(mut self, source: impl Into<ImageSource>) -> Self {
        self.avatar = Some(source.into());
        self
    }

    /// Which of the 5 built-in avatars is drawn (0 by default).
    pub fn avatar_variant(mut self, variant: i32) -> Self {
        self.variant = variant;
        self
    }

    /// A second built-in avatar, half behind the first.
    pub fn secondary_avatar_variant(mut self, variant: i32) -> Self {
        self.secondary = Some(variant);
        self
    }

    /// How far right of its line the avatar is moved, in px, for pins close to each other (0 by default).
    pub fn badge_offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    /// The dots on the axis.
    pub fn axis_markers(mut self, markers: impl IntoIterator<Item = StackedAreaMarker>) -> Self {
        self.axis_markers = markers.into_iter().collect();
        self
    }

    /// The dots under the avatar.
    pub fn badges_below(mut self, badges: impl IntoIterator<Item = StackedAreaMarker>) -> Self {
        self.badges_below = badges.into_iter().collect();
        self
    }
}

/// What a [`StackedAreaChart`] shows for one of its ranges.
#[derive(Clone, Default)]
pub struct StackedAreaRange {
    points: Vec<StackedAreaPoint>,
    comparison_label: Option<SharedString>,
    delta_percent: Option<f64>,
    x_ticks: Vec<(usize, SharedString)>,
    events: Vec<StackedAreaPin>,
}

impl StackedAreaRange {
    /// A range of `points`, from the oldest to the newest.
    pub fn new(points: impl IntoIterator<Item = StackedAreaPoint>) -> Self {
        Self {
            points: points.into_iter().collect(),
            ..Self::default()
        }
    }

    /// What is written beside the change in percent (the name of the range by default).
    pub fn comparison_label(mut self, label: impl Into<SharedString>) -> Self {
        self.comparison_label = Some(label.into());
        self
    }

    /// The change in percent at rest with every series shown, in place of the one from the first point to the last.
    pub fn delta_percent(mut self, percent: f64) -> Self {
        self.delta_percent = Some(percent);
        self
    }

    /// The points marked on the x axis, by index, with their labels (up to 7 spread evenly by default).
    pub fn x_ticks<L: Into<SharedString>>(mut self, ticks: impl IntoIterator<Item = (usize, L)>) -> Self {
        self.x_ticks = ticks.into_iter().map(|(index, label)| (index, label.into())).collect();
        self
    }

    /// The pins above the plot.
    pub fn events(mut self, events: impl IntoIterator<Item = StackedAreaPin>) -> Self {
        self.events = events.into_iter().collect();
        self
    }
}

type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
type Format = Rc<dyn Fn(f64) -> String>;

/// The parts of a balance stacked over time.
///
/// ```no_run
/// use egpui::{StackedAreaChart, StackedAreaPoint, StackedAreaRange, StackedAreaSeries, tailwind};
/// # fn view() -> impl gpui::IntoElement {
/// StackedAreaChart::new("traffic")
///     .title("Requests")
///     .series([
///         StackedAreaSeries::new("api", "API", gpui::rgb(tailwind::SKY_500)),
///         StackedAreaSeries::new("web", "Web", gpui::rgb(tailwind::AMBER_500)),
///     ])
///     .ranges([(
///         "1h",
///         StackedAreaRange::new([
///             StackedAreaPoint::new("12:00", [("api", 120.), ("web", 80.)]),
///             StackedAreaPoint::new("12:30", [("api", 180.), ("web", 60.)]),
///             StackedAreaPoint::new("13:00", [("api", 150.), ("web", 90.)]),
///         ]),
///     )])
///     .format_value(|value| format!("{value:.0}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct StackedAreaChart {
    id: ElementId,
    title: SharedString,
    series: Vec<StackedAreaSeries>,
    legend_order: Option<Vec<SharedString>>,
    ranges: Vec<(SharedString, StackedAreaRange)>,
    default_range: SharedString,
    range: Option<SharedString>,
    on_range_change: Option<Handler<SharedString>>,
    smooth: bool,
    height: f32,
    show_following: Option<bool>,
    default_show_following: bool,
    on_show_following_change: Option<Handler<bool>>,
    following_label: SharedString,
    hidden_series: Option<Vec<SharedString>>,
    default_hidden_series: Vec<SharedString>,
    on_hidden_series_change: Option<Handler<[SharedString]>>,
    format_value: Option<Format>,
}

impl StackedAreaChart {
    /// The balance of [`StackedAreaChart::default_series`] over [`StackedAreaChart::default_ranges`], with "7d" chosen.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: "Balance".into(),
            series: Self::default_series(),
            legend_order: None,
            ranges: Self::default_ranges(),
            default_range: "7d".into(),
            range: None,
            on_range_change: None,
            smooth: false,
            height: 224.,
            show_following: None,
            default_show_following: true,
            on_show_following_change: None,
            following_label: "Show following".into(),
            hidden_series: None,
            default_hidden_series: Vec::new(),
            on_hidden_series_change: None,
            format_value: None,
        }
    }

    /// The title at the top left ("Balance" by default).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The series, from the bottom of the stack to its top.
    pub fn series(mut self, series: impl IntoIterator<Item = StackedAreaSeries>) -> Self {
        self.series = series.into_iter().collect();
        self
    }

    /// The keys of the series in the order of the chips and of the tooltip (that of the series by default). Those left
    /// out come last.
    pub fn legend_order<K: Into<SharedString>>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        self.legend_order = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// The ranges, by the name on their button.
    pub fn ranges<K: Into<SharedString>>(mut self, ranges: impl IntoIterator<Item = (K, StackedAreaRange)>) -> Self {
        self.ranges = ranges.into_iter().map(|(name, range)| (name.into(), range)).collect();
        self
    }

    /// The range shown first ("7d" by default, or the first one when there is none of that name).
    pub fn default_range(mut self, range: impl Into<SharedString>) -> Self {
        self.default_range = range.into();
        self
    }

    /// The range shown, held by the caller: change it in [`StackedAreaChart::on_range_change`].
    pub fn range(mut self, range: impl Into<SharedString>) -> Self {
        self.range = Some(range.into());
        self
    }

    /// Called with the range whose button is clicked.
    pub fn on_range_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_range_change = Some(Rc::new(handler));
        self
    }

    /// Curves through the points in place of straight lines (`false` by default).
    pub fn smooth(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        self
    }

    /// The height of the plot in px, without the header and the chips (224 by default).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Whether the pins are shown, held by the caller: change it in
    /// [`StackedAreaChart::on_show_following_change`].
    pub fn show_following(mut self, show: bool) -> Self {
        self.show_following = Some(show);
        self
    }

    /// Whether the pins are shown first (`true` by default).
    pub fn default_show_following(mut self, show: bool) -> Self {
        self.default_show_following = show;
        self
    }

    /// Called when the switch is clicked, with whether the pins are to be shown.
    pub fn on_show_following_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_show_following_change = Some(Rc::new(handler));
        self
    }

    /// The text beside the switch ("Show following" by default).
    pub fn following_label(mut self, label: impl Into<SharedString>) -> Self {
        self.following_label = label.into();
        self
    }

    /// The keys of the series left out of the stack, held by the caller: change them in
    /// [`StackedAreaChart::on_hidden_series_change`].
    pub fn hidden_series<K: Into<SharedString>>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        self.hidden_series = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// The keys of the series left out of the stack at first (none by default).
    pub fn default_hidden_series<K: Into<SharedString>>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        self.default_hidden_series = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Called when a chip is clicked, with the keys of the series to leave out.
    pub fn on_hidden_series_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_hidden_series_change = Some(Rc::new(handler));
        self
    }

    /// How the total at the top left is written (`$169,177.80` by default).
    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_value = Some(Rc::new(format));
        self
    }

    /// The five series of EasyUI's example: USDT, ADA, MATIC, ETH and AVAX.
    pub fn default_series() -> Vec<StackedAreaSeries> {
        vec![
            StackedAreaSeries::new("usdt", "USDT", hex(0xe84d1e)),
            StackedAreaSeries::new("ada", "ADA", hex(0x50d2b8)),
            StackedAreaSeries::new("matic", "MATIC", hex(0x3b9eff)).area_color(hex(0x7b93fa)),
            StackedAreaSeries::new("eth", "ETH", hex(0xeea03a)),
            StackedAreaSeries::new("avax", "AVAX", hex(0x8b7cf6)).area_colors(hex(0xdedbe8), hex(0x242428)),
        ]
    }

    /// The three ranges of EasyUI's example: "24h", "7d" and "30d".
    pub fn default_ranges() -> Vec<(SharedString, StackedAreaRange)> {
        let dot = |key: &'static str| StackedAreaMarker::new(key);
        let ring = |key: &'static str| StackedAreaMarker::new(key).hollow();
        let day = StackedAreaRange::new(points(&[
            ("00:00", [22100., 56200., 44900., 21800., 31400.]),
            ("03:00", [24800., 54100., 42200., 22400., 31900.]),
            ("06:00", [26200., 58600., 45800., 24100., 32600.]),
            ("09:00", [23900., 51800., 41200., 20900., 29400.]),
            ("12:00", [21400., 49600., 39400., 19800., 28100.]),
            ("15:00", [23200., 53400., 43900., 21400., 29800.]),
            ("18:00", [21800., 51200., 41800., 20500., 28900.]),
            ("21:00", [19600., 49400., 43100., 19800., 27400.]),
            ("Now", [19400., 55900., 52100., 18977.8, 22800.]),
        ]))
        .comparison_label("24h")
        .delta_percent(-4.12)
        .x_ticks([(0, "00:00"), (2, "06:00"), (4, "12:00"), (6, "18:00"), (8, "Now")])
        .events([
            StackedAreaPin::new("24h-1", 2.3, "@mira.eth", "Trimmed ETH & moved into ADA")
                .avatar_variant(1)
                .badges_below([dot("eth"), ring("ada")])
                .axis_markers([dot("ada")]),
            StackedAreaPin::new("24h-2", 5.8, "@kaito", "Rotated USDT into MATIC staking")
                .avatar_variant(4)
                .badges_below([dot("avax"), ring("matic")])
                .axis_markers([ring("matic")]),
        ]);
        let week = StackedAreaRange::new(points(&[
            ("Mon 00:00", [1800., 2800., 8200., 21400., 2600.]),
            ("Mon 08:00", [1600., 2500., 7400., 17800., 2400.]),
            ("Mon 16:00", [7600., 22400., 16200., 8800., 3200.]),
            ("Tue 00:00", [7200., 19800., 13400., 7600., 3100.]),
            ("Tue 08:00", [6400., 15200., 12800., 7200., 3100.]),
            ("Tue 16:00", [8400., 26800., 16400., 9600., 4200.]),
            ("Wed 00:00", [5800., 12600., 10800., 8200., 3400.]),
            ("Wed 06:00", [6900., 22400., 13600., 8800., 4100.]),
            ("Wed 12:00", [22800., 42400., 21800., 14600., 6200.]),
            ("Wed 18:00", [25800., 46400., 22600., 16200., 6800.]),
            ("Thu 00:00", [36800., 78200., 56200., 26400., 18400.]),
            ("Thu 08:00", [52400., 98400., 61800., 31200., 26800.]),
            ("Thu 14:00", [64200., 108600., 78200., 39600., 29400.]),
            ("Thu 20:00", [65400., 104200., 72400., 42400., 27200.]),
            ("Fri 02:00", [63200., 101800., 74200., 43800., 27800.]),
            ("Fri 08:00", [58200., 96200., 62400., 36800., 23400.]),
            ("Fri 12:00", [34800., 76400., 49200., 22800., 16200.]),
            ("Fri 16:00", [31800., 72600., 45600., 21400., 14800.]),
            ("Fri 20:00", [18400., 66800., 41800., 17800., 13400.]),
            ("Sat 04:00", [16200., 63400., 41200., 16800., 12800.]),
            ("Sat 12:00", [22800., 71200., 43200., 19800., 14200.]),
            ("Sat 18:00", [20200., 72400., 44600., 20200., 14400.]),
            ("Sun 00:00", [33200., 76400., 49800., 22400., 16800.]),
            ("Sun 08:00", [26800., 71200., 48600., 20400., 14600.]),
            ("Sun 16:00", [19400., 55900., 52100., 18977.8, 22800.]),
        ]))
        .comparison_label("24h")
        .delta_percent(-18.28)
        .x_ticks([
            (0, "Mon"),
            (4, "Tue"),
            (8, "Wed"),
            (12, "Thu"),
            (16, "Fri"),
            (20, "Sat"),
            (24, "Sun"),
        ])
        .events([
            StackedAreaPin::new("7d-1", 3.3, "@alex.sol", "Accumulated ETH dip alongside @devon")
                .avatar_variant(0)
                .secondary_avatar_variant(2)
                .badges_below([dot("eth"), ring("ada")])
                .axis_markers([ring("eth").offset(26.)]),
            StackedAreaPin::new("7d-2", 7.4, "@node_runner", "Added ETH position on breakout")
                .avatar_variant(1)
                .badges_below([dot("eth")]),
            StackedAreaPin::new("7d-3", 8.7, "@soren", "Deployed stablecoin reserves")
                .avatar_variant(2)
                .badges_below([ring("usdt")]),
            StackedAreaPin::new("7d-4", 11.3, "@hana.zk", "Scaled into ADA & ETH momentum")
                .avatar_variant(3)
                .badges_below([dot("eth"), ring("ada")])
                .axis_markers([
                    dot("eth").offset(-6.),
                    ring("matic").offset(2.),
                    ring("matic").offset(10.),
                    dot("matic").offset(28.),
                ]),
            StackedAreaPin::new("7d-5", 14.5, "@vault_alpha", "Rebalanced AVAX + ADA yield")
                .avatar_variant(4)
                .badges_below([dot("avax"), ring("ada"), ring("eth")])
                .axis_markers([dot("ada").offset(20.), dot("ada").offset(32.)]),
        ]);
        let month = StackedAreaRange::new(points(&[
            ("Nov 18", [11400., 29400., 22400., 14600., 11800.]),
            ("Nov 22", [13200., 34200., 26100., 16400., 13600.]),
            ("Nov 26", [18600., 39800., 29400., 18900., 15200.]),
            ("Nov 30", [16400., 36200., 28100., 17400., 14100.]),
            ("Dec 04", [24800., 48200., 38400., 22600., 17800.]),
            ("Dec 08", [31200., 61400., 46800., 26200., 19800.]),
            ("Dec 12", [26400., 62800., 49400., 24100., 21200.]),
            ("Dec 16", [19400., 55900., 52100., 18977.8, 22800.]),
        ]))
        .comparison_label("30d")
        .delta_percent(34.8)
        .x_ticks([
            (0, "Nov 18"),
            (2, "Nov 26"),
            (4, "Dec 04"),
            (6, "Dec 12"),
            (7, "Dec 16"),
        ])
        .events([
            StackedAreaPin::new("30d-1", 2.2, "@alex.sol", "Opened weekly ETH ladder")
                .avatar_variant(0)
                .badges_below([dot("eth")])
                .axis_markers([dot("eth")]),
            StackedAreaPin::new("30d-2", 4.9, "@hana.zk", "Increased ADA + MATIC allocation")
                .avatar_variant(3)
                .badges_below([dot("ada"), ring("matic")])
                .axis_markers([dot("ada")]),
        ]);
        vec![("24h".into(), day), ("7d".into(), week), ("30d".into(), month)]
    }
}

/// `buildPoint`
fn points(rows: &[(&'static str, [f64; 5])]) -> Vec<StackedAreaPoint> {
    rows.iter()
        .map(|&(label, [usdt, ada, matic, eth, avax])| {
            let values = [
                ("usdt", usdt),
                ("ada", ada),
                ("matic", matic),
                ("eth", eth),
                ("avax", avax),
            ];
            StackedAreaPoint::new(label, values)
        })
        .collect()
}

/// `DEFAULT_LEGEND_ORDER`
const DEFAULT_LEGEND_ORDER: [&str; 5] = ["eth", "avax", "ada", "matic", "usdt"];

/// The series in the order of the chips.
fn legend(series: &[StackedAreaSeries], order: Option<&[SharedString]>) -> Vec<StackedAreaSeries> {
    let default_order;
    let order = match order {
        Some(order) => order,
        None if series == StackedAreaChart::default_series() => {
            default_order = DEFAULT_LEGEND_ORDER.map(SharedString::from);
            &default_order
        }
        None => &[],
    };
    let mut legend: Vec<StackedAreaSeries> = order.iter().filter_map(|key| find(series, key)).cloned().collect();
    for item in series {
        if find(&legend, &item.key).is_none() {
            legend.push(item.clone());
        }
    }
    legend
}

/// The series of `key`: the last one, as in a JavaScript `Map`.
fn find<'a>(series: &'a [StackedAreaSeries], key: &SharedString) -> Option<&'a StackedAreaSeries> {
    series.iter().rev().find(|series| series.key == *key)
}

/// `(\d.\d\d)` as JavaScript's `toFixed(2)` writes it: from the exact value of the number, a tie (an odd number of
/// eighths) away from zero, where Rust rounds it to even.
fn two_decimals(value: f64) -> String {
    let size = value.abs();
    let eighths = size.fract() * 8.;
    let tie = eighths.fract() == 0. && eighths % 2. == 1.;
    let sign = if value < 0. { "-" } else { "" };
    format!("{sign}{:.2}", if tie { size + 0.001 } else { size })
}

/// `splitCurrencyPrefix`: the sign and the currency a formatted number starts with, and the rest of it.
fn split_currency(formatted: &str) -> (&str, &str) {
    let after_sign = formatted.strip_prefix(['+', '-']).unwrap_or(formatted);
    match after_sign.strip_prefix(['$', '€', '£', '¥']) {
        Some(rest) => formatted.split_at(formatted.len() - rest.len()),
        None => ("", formatted),
    }
}

/// `padL` and `padR`
const PAD_X: f32 = 10.;
/// `padB`
const PAD_BOTTOM: f32 = 34.;

/// Where the parts of the plot are, in px from its top left.
#[derive(Clone, Copy, Debug)]
struct Plot {
    width: f32,
    /// `pinBandTop`: how high the highest total may be.
    top: f32,
    /// `baselineY`
    base: f32,
    /// How many points the range has.
    count: usize,
}

impl Plot {
    fn new(width: f32, height: f32, pins: bool, count: usize) -> Self {
        Self {
            width: (width - PAD_X * 2.).max(80.),
            top: if pins { 46. } else { 10. },
            base: height - PAD_BOTTOM,
            count,
        }
    }

    /// The index of the last point.
    fn last(&self) -> usize {
        self.count.saturating_sub(1)
    }

    /// `xForIndex`
    fn x(&self, index: f64) -> f32 {
        if self.count <= 1 {
            PAD_X + self.width / 2.
        } else {
            PAD_X + (index / self.last() as f64) as f32 * self.width
        }
    }

    /// Where the line of a pin at `position` is.
    fn pin_x(&self, position: f64) -> f32 {
        self.x(position.max(0.).min(self.last() as f64))
    }

    /// `scrubFromClientX`: the point nearest to `x`.
    fn index_at(&self, x: f32) -> usize {
        let along = ((x - PAD_X) / self.width.max(1.)).clamp(0., 1.);
        chart::js_round((along * self.last() as f32) as f64) as usize
    }

    /// `areaBottomY`: the bottom of the stack.
    fn bottom(&self) -> f32 {
        self.base - 12.
    }

    /// `stackedPaths`: the area of each row of `values`, stacked on the rows before it.
    fn bands(&self, values: &[Vec<f64>], totals: &[f64], smooth: bool) -> Vec<Band> {
        let bottom = self.bottom();
        let high = (bottom - self.top).max(24.);
        let max = totals.iter().copied().fold(1., f64::max) * 1.14;
        let mut stacked = vec![0.; self.count];
        let mut line = |values: Option<&Vec<f64>>| -> Vec<P> {
            (0..self.count)
                .map(|index| {
                    stacked[index] += values.map_or(0., |values| values[index].max(0.));
                    (self.x(index as f64), bottom - (stacked[index] / max) as f32 * high)
                })
                .collect()
        };
        let mut below = through(line(None), smooth);
        values
            .iter()
            .map(|values| {
                let above = through(line(Some(values)), smooth);
                let below = std::mem::replace(&mut below, above.clone());
                Band { above, below }
            })
            .collect()
    }
}

/// The area of a series: the lines above and below it, from left to right.
#[derive(Clone, Debug)]
struct Band {
    above: Vec<P>,
    below: Vec<P>,
}

impl Band {
    /// The outline of the area, reaching `under` px under the line below it, but not under `bottom`.
    fn outline(&self, under: f32, bottom: f32) -> Vec<P> {
        let below = self.below.iter().rev();
        let below = below.map(|&(x, y)| (x, (y + under).min(bottom).max(y)));
        self.above.iter().copied().chain(below).collect()
    }
}

/// The line through `points`: straight between them, or `catmullRomSegment`.
fn through(points: Vec<P>, smooth: bool) -> Vec<P> {
    match points.first() {
        Some(&first) if smooth => chart::flatten(first, &chart::catmull_rom(&points)),
        _ => points,
    }
}

/// `resolvedTicks`: the points marked on the x axis.
fn ticks(range: &StackedAreaRange, width: f32) -> Vec<(usize, SharedString)> {
    let last = match range.points.len() {
        0 => return Vec::new(),
        count => count - 1,
    };
    if !range.x_ticks.is_empty() {
        return range
            .x_ticks
            .iter()
            .map(|(index, label)| ((*index).min(last), label.clone()))
            .collect();
    }
    let count = if width < 380. { 4 } else { 7 }.min(last + 1);
    (0..count)
        .map(|tick| {
            let along = tick as f64 / (count - 1).max(1) as f64;
            let index = chart::js_round(along * last as f64) as usize;
            (index, range.points[index].label.clone())
        })
        .collect()
}

/// What the chart keeps between frames.
struct State {
    /// `internalRange`
    range: SharedString,
    /// `internalShowFollowing`
    following: bool,
    /// `internalHidden`
    hidden: Vec<SharedString>,
    /// `hoverIdx`: the point the crosshair is on.
    hover: Option<usize>,
    /// Whether the pointer was over the plot when it last moved.
    over: bool,
    /// `activeEventId`: the pin whose popover is open.
    active: Option<SharedString>,
    /// The pin the pointer is over.
    hovered_pin: Option<SharedString>,
    /// The pin that had the focus on the last frame.
    focused_pin: Option<SharedString>,
    /// Whether the plot had the focus on the last frame.
    had_focus: bool,
    /// The pins drawn on the last frame, with where they were: those of another range fade out there.
    pins: Vec<(StackedAreaPin, f32)>,
    /// What the popover and the tooltip last showed, for their way out.
    popover: Option<Popover>,
    tooltip: Option<Tooltip>,
}

impl State {
    /// `onMouseEnter` and `onMouseLeave` of the pin `id`.
    fn hover_pin(&mut self, id: &SharedString, over: bool) {
        if over {
            self.hovered_pin = Some(id.clone());
            self.active = Some(id.clone());
        } else {
            self.hovered_pin.take_if(|hovered| hovered == id);
            self.active.take_if(|active| active == id);
        }
    }

    /// `onFocus` and `onBlur` of the pins, from the one that has the focus now.
    fn focus_pin(&mut self, now: Option<SharedString>) {
        if self.focused_pin == now {
            return;
        }
        if let Some(before) = std::mem::replace(&mut self.focused_pin, now.clone()) {
            self.active.take_if(|active| *active == before);
        }
        if now.is_some() {
            self.active = now;
        }
    }

    /// `onClick` of the pin `id`.
    fn click_pin(&mut self, id: &SharedString) {
        self.active = (self.active.as_ref() != Some(id)).then(|| id.clone());
    }

    /// Moves the crosshair to the point `index` under the pointer, or takes it away when the pointer leaves the plot.
    /// Whether anything changed.
    fn follow(&mut self, index: Option<usize>) -> bool {
        let was_over = std::mem::replace(&mut self.over, index.is_some());
        if index.is_none() && !was_over {
            return false;
        }
        std::mem::replace(&mut self.hover, index) != index
    }
}

/// The popover of a pin.
#[derive(Clone)]
struct Popover {
    left: f32,
    actor: SharedString,
    summary: SharedString,
}

/// The values at the crosshair.
#[derive(Clone)]
struct Tooltip {
    left: f32,
    label: SharedString,
    total: f64,
    rows: Vec<(StackedAreaSeries, f64)>,
}

/// framer-motion's tween for a transition that gives only a `duration`.
const fn fade(duration: f32) -> Tween {
    Tween::new(duration, Easing::EASE_OUT)
}

/// The colors of the two themes.
#[derive(Clone, Copy)]
struct Ink {
    dark: bool,
}

impl Ink {
    fn of(self, light: impl Into<Hsla>, dark: impl Into<Hsla>) -> Hsla {
        if self.dark { dark.into() } else { light.into() }
    }

    fn hex(self, light: u32, dark: u32) -> Hsla {
        hex(if self.dark { dark } else { light })
    }
}

/// The pictures of `MonochromeAvatar`, by their variant and size in pixels: the same for every chart.
#[derive(Default)]
struct Avatars(HashMap<(i32, u32), Arc<RenderImage>>);

impl Global for Avatars {}

/// The picture of the built-in avatar `variant`, `side` pixels wide and high.
fn avatar_picture(variant: i32, side: u32, cx: &mut App) -> Option<Arc<RenderImage>> {
    let variant = variant.rem_euclid(AVATARS.len() as i32);
    if let Some(picture) = cx.default_global::<Avatars>().0.get(&(variant, side)) {
        return Some(picture.clone());
    }
    let shapes = AVATARS[variant as usize];
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" viewBox="0 0 24 24">{shapes}</svg>"#
    );
    let picture = canvas_2d::svg_image(&svg, cx)?;
    cx.default_global::<Avatars>()
        .0
        .insert((variant, side), picture.clone());
    Some(picture)
}

const AVATARS: [&str; 5] = [
    r##"<rect width="24" height="24" fill="#323338"/><circle cx="12" cy="11" r="6" fill="#D4D4D8"/><rect x="6" y="4" width="12" height="5" rx="2" fill="#18181B"/><rect x="8.5" y="10" width="2.2" height="2.2" rx="0.5" fill="#18181B"/><rect x="13.3" y="10" width="2.2" height="2.2" rx="0.5" fill="#18181B"/><path d="M9.5 14.5h5" stroke="#18181B" stroke-width="1.4" stroke-linecap="round"/><path d="M5 24c1-4 4-5.5 7-5.5s6 1.5 7 5.5" fill="#52525B"/>"##,
    r##"<rect width="24" height="24" fill="#27272B"/><rect x="6" y="5" width="12" height="12" rx="4" fill="#E4E4E7"/><circle cx="9.8" cy="10.8" r="1.4" fill="#18181B"/><circle cx="14.2" cy="10.8" r="1.4" fill="#18181B"/><rect x="9.5" y="13.8" width="5" height="1.4" rx="0.7" fill="#18181B"/><path d="M4.5 24c1.2-3.5 4.2-5 7.5-5s6.3 1.5 7.5 5" fill="#71717A"/>"##,
    r##"<rect width="24" height="24" fill="#3F3F46"/><path d="M6 12a6 6 0 0 1 12 0v5H6z" fill="#18181B"/><circle cx="12" cy="12" r="4.8" fill="#E4E4E7"/><rect x="8.8" y="11" width="2.4" height="1.6" rx="0.4" fill="#18181B"/><rect x="12.8" y="11" width="2.4" height="1.6" rx="0.4" fill="#18181B"/><path d="M5 24c1-3.6 3.8-5 7-5s6 1.4 7 5" fill="#27272A"/>"##,
    r##"<rect width="24" height="24" fill="#46464D"/><circle cx="12" cy="12" r="6.2" fill="#F4F4F5"/><path d="M7.5 9c1.5-2.5 7.5-2.5 9 0" fill="#27272A"/><rect x="9" y="10.2" width="2" height="1.8" rx="0.9" fill="#18181B"/><rect x="13" y="10.2" width="2" height="1.8" rx="0.9" fill="#18181B"/><path d="M9.5 14a3.2 3.2 0 0 0 5 0" stroke="#18181B" stroke-width="1.4" fill="none" stroke-linecap="round"/><path d="M5 24c1-3.5 3.6-4.8 7-4.8s6 1.3 7 4.8" fill="#A1A1AA"/>"##,
    r##"<rect width="24" height="24" fill="#2E2E33"/><circle cx="12" cy="11.5" r="5.8" fill="#D4D4D8"/><path d="M6.5 9.5c2-3.5 9-3.5 11 0v1.5h-11z" fill="#18181B"/><rect x="8" y="10.2" width="3.5" height="2.2" rx="0.5" fill="#18181B"/><rect x="12.5" y="10.2" width="3.5" height="2.2" rx="0.5" fill="#18181B"/><rect x="11" y="10.8" width="2" height="0.8" fill="#18181B"/><path d="M4.5 24c1.2-3.8 4-5.2 7.5-5.2s6.3 1.4 7.5 5.2" fill="#52525B"/>"##,
];

/// The side of an avatar, and its corners.
const AVATAR: f32 = 24.;
const AVATAR_RADIUS: f32 = 6.;

/// `MonochromeAvatar` over its parent, with corners of `radius`.
fn monochrome_avatar(variant: i32, radius: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            let side = (f32::from(bounds.size.width) * window.scale_factor()).round().max(1.);
            if let Some(picture) = avatar_picture(variant, side as u32, cx) {
                let corners = Corners::all(px(radius));
                window.paint_image(bounds, bounds, corners, picture, 0, false).ok();
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The faded avatar half behind that of a pin (`secondaryAvatarVariant`), at the left of the pin.
fn secondary_avatar(variant: i32, (left, top, shown): (f32, f32, f32), ink: Ink) -> impl IntoElement {
    div()
        .absolute()
        .top(px(top))
        .left(px(left - 12.))
        .size(px(AVATAR))
        .opacity(0.6 * shown)
        .child(monochrome_avatar(variant, AVATAR_RADIUS))
        .child(focus::outline(
            px(AVATAR_RADIUS),
            1.,
            0.,
            ink.of(chart::black(0.15), chart::white(0.15)),
        ))
}

/// The avatar of a pin with the dots under it, at `left`; `here` while the pin belongs to the range shown.
#[allow(clippy::too_many_arguments)]
fn pin(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    pin: &StackedAreaPin,
    (left, top, shown): (f32, f32, f32),
    here: bool,
    series: &[StackedAreaSeries],
    state: &Entity<State>,
    ink: Ink,
) -> AnyElement {
    let (open, hovered) = {
        let state = state.read(cx);
        let is = |id: &Option<SharedString>| here && id.as_ref() == Some(&pin.id);
        (is(&state.active), is(&state.hovered_pin))
    };
    let focus = keyed_focus(window, cx, key(&id, "focus"), here);
    // `transition-transform duration-150`, which moves `scale-110` and `hover:scale-105`.
    let scale = match (open, hovered) {
        (true, _) => 1.1,
        (false, true) => 1.05,
        (false, false) => 1.,
    };
    let scale = motion::animate(window, cx, key(&id, "scale"), scale, Tween::TAILWIND);
    let (width, color) = if focus::is_focus_visible(&focus, window, cx) {
        (2., ink.of(hex(NEUTRAL_400), chart::white(0.6)))
    } else if open {
        (1., ink.of(chart::black(0.3), chart::white(0.4)))
    } else {
        (1., ink.of(chart::black(0.15), chart::white(0.15)))
    };
    let radius = AVATAR_RADIUS * scale;
    let face = match &pin.avatar {
        Some(source) => img(source.clone())
            .size_full()
            .rounded(px(radius))
            .object_fit(ObjectFit::Cover)
            .grayscale(true)
            .into_any_element(),
        None => monochrome_avatar(pin.variant, radius).into_any_element(),
    };
    let button = div()
        .id(id)
        .relative()
        .flex_none()
        .size(px(AVATAR))
        .child(
            pressable::scaled(scale)
                .child(face)
                .child(focus::outline(px(radius), width * scale, 0., color)),
        )
        .when(here, |button| {
            let (over, click) = (state.clone(), state.clone());
            let (over_id, click_id) = (pin.id.clone(), pin.id.clone());
            button
                .cursor_pointer()
                .track_focus(&focus)
                // `e.preventDefault()`: a press does not take the focus.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |hovered, _, cx| {
                    over.update(cx, |state, cx| {
                        state.hover_pin(&over_id, *hovered);
                        cx.notify();
                    })
                })
                .on_click(move |_, _, cx| {
                    click.update(cx, |state, cx| {
                        state.click_pin(&click_id);
                        cx.notify();
                    })
                })
        });
    let badges = pin
        .badges_below
        .iter()
        .filter_map(|badge| Some((find(series, &badge.series)?.color, badge.hollow)))
        .map(|(color, hollow)| {
            let dot = div().size(px(5.)).rounded_full();
            if hollow {
                // `1.4px`, which a browser rounds down to a whole number of the screen's pixels.
                dot.border(px((1.4 * window.scale_factor()).floor() / window.scale_factor()))
                    .border_color(color)
            } else {
                dot.bg(color)
            }
        });
    let badges: Vec<_> = badges.collect();
    div()
        .absolute()
        .top(px(top))
        .left(px(left))
        .flex()
        .flex_col()
        .items_center()
        .opacity(shown)
        // The plot under it does not see the pointer.
        .when(here, |pin| pin.block_mouse_except_scroll())
        .child(button)
        .when(!pin.badges_below.is_empty(), |pin| {
            pin.child(
                div()
                    .mt_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(3.))
                    .children(badges),
            )
        })
        .into_any_element()
}

/// The box that the popover and the tooltip share.
fn floating(left: f32, top: f32, width: f32, shown: f32, ink: Ink, radius: Pixels) -> gpui::Div {
    div()
        .absolute()
        .top(px(top))
        .left(px(left))
        .w(px(width))
        .rounded(radius)
        .border_1()
        .border_color(ink.of(hex(NEUTRAL_200), chart::white(0.1)))
        .bg(ink.hex(WHITE, 0x18181b).opacity(0.95))
        .tw_shadow_sm()
        .tw_text_xs()
        .opacity(shown)
}

/// `Pin Inspection Popover`
fn popover(popover: Popover, shown: f32, y: f32, ink: Ink, radius: Pixels) -> impl IntoElement {
    floating(popover.left, 32. + y, 192., shown, ink, radius)
        .px_2p5()
        .py_2()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink.hex(NEUTRAL_900, NEUTRAL_100))
                .child(popover.actor),
        )
        .child(
            div()
                .mt_0p5()
                .text_size(px(11.))
                .line_height(relative(1.375))
                .text_color(ink.hex(NEUTRAL_500, NEUTRAL_400))
                .child(popover.summary),
        )
}

/// `Interactive Scrub Breakdown Tooltip`
fn tooltip(tooltip: Tooltip, shown: f32, ink: Ink, radius: Pixels) -> impl IntoElement {
    let small = || div().text_size(px(11.)).line_height(relative(4. / 3.));
    floating(tooltip.left, 40., 176., shown, ink, radius)
        .p_2p5()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(ink.of(hex(NEUTRAL_100), chart::white(0.08)))
                .pb_1p5()
                .child(
                    small()
                        .text_color(ink.hex(NEUTRAL_500, NEUTRAL_400))
                        .child(tooltip.label),
                )
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .tw_tabular_nums()
                        .text_color(ink.hex(NEUTRAL_950, WHITE))
                        .child(chart::usd(tooltip.total, 0, 0)),
                ),
        )
        .child(
            div()
                .mt_1p5()
                .flex()
                .flex_col()
                .gap_1()
                .children(tooltip.rows.into_iter().map(|(series, value)| {
                    small()
                        // The line's height, which GPUI's text rounds to the screen's pixels.
                        .h(px(44. / 3.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .text_color(ink.hex(NEUTRAL_600, NEUTRAL_300))
                                .child(div().flex_none().size(px(6.)).rounded_full().bg(series.color))
                                .child(series.label),
                        )
                        .child(
                            div()
                                .tw_tabular_nums()
                                .text_color(ink.hex(NEUTRAL_900, NEUTRAL_100))
                                .child(chart::usd(value, 0, 0)),
                        )
                })),
        )
}

/// The lines of the plus of a hidden series' chip and of the cross of a shown one's, in a box of 12 by 12.
const PLUS: [(P, P); 2] = [((6., 2.5), (6., 9.5)), ((2.5, 6.), (9.5, 6.))];
const CROSS: [(P, P); 2] = [((3.25, 3.25), (8.75, 8.75)), ((8.75, 3.25), (3.25, 8.75))];

/// The `<svg>` of a chip, 10px wide: `lines` with round ends, `width` wide. They are one shape, as `color` is
/// translucent and they cross.
fn mark(lines: [(P, P); 2], width: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let scale = f32::from(bounds.size.width) / 12.;
            let at = |(x, y): P| bounds.origin + point(px(x * scale), px(y * scale));
            let mut mark = Mesh::new();
            for (from, to) in lines {
                mark.line(at(from), at(to), width * scale, true);
            }
            mark.paint(window, color);
        },
    )
    .flex_none()
    .size(px(10.))
}

/// What a click on a chip or on the switch does.
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// The chip that hides and shows `series`.
fn chip(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    series: &StackedAreaSeries,
    hidden: bool,
    toggle: Toggle,
) -> impl IntoElement + use<> {
    let theme = cx.theme().clone();
    let ink = Ink { dark: theme.is_dark() };
    let focus = keyed_focus(window, cx, key(&id, "focus"), true);
    let focus_visible = focus::is_focus_visible(&focus, window, cx);
    // `transition-colors`, and `transition-opacity` of the dot
    let on = if hidden { 0. } else { 1. };
    let on = motion::animate(window, cx, key(&id, "on"), on, Tween::TAILWIND);
    let hover = Hover::colors(window, cx, key(&id, "colors"));
    let mix = |hidden: [Hsla; 2], shown: [Hsla; 2]| {
        hover.mix(
            motion::mix_css(hidden[0], shown[0], on),
            motion::mix_css(hidden[1], shown[1], on),
        )
    };
    let border = mix(
        [
            ink.of(hex(NEUTRAL_200).opacity(0.7), chart::white(0.06)),
            ink.of(hex(NEUTRAL_300), chart::white(0.14)),
        ],
        [
            ink.of(hex(NEUTRAL_200), chart::white(0.08)),
            ink.of(hex(NEUTRAL_300), chart::white(0.16)),
        ],
    );
    let color = mix(
        [ink.hex(NEUTRAL_400, NEUTRAL_600), ink.hex(NEUTRAL_600, NEUTRAL_400)],
        [ink.hex(NEUTRAL_800, NEUTRAL_200); 2],
    );
    let ground = ink.of(hex(NEUTRAL_100).opacity(0.8), chart::white(0.04));
    let icon = if hidden {
        mark(PLUS, 1.4, color.opacity(0.7))
    } else {
        mark(CROSS, 1.35, color.opacity(0.45))
    };
    let radius = theme.rounded_md();
    let Ring::Outside(width, ring) = button_ring(&theme);
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap_1p5()
        .rounded(radius)
        .border_1()
        .border_color(border)
        .bg(motion::mix_css(gpui::transparent_black(), ground, on))
        .px_2()
        .py_1()
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .cursor_pointer()
        .child(
            div()
                .flex_none()
                .size(px(6.))
                .rounded_full()
                .bg(series.color)
                .opacity(motion::lerp(0.35, 1., on)),
        )
        .child(TrackedText::new(series.label.clone(), -0.025))
        .child(icon)
        .when(focus_visible, |chip| {
            chip.child(focus::outline_with_border(radius, 1., width, 0., ring))
        })
        .track_focus(&focus)
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(hover.listener())
        .on_click(move |_, window, cx| toggle(window, cx))
}

/// The buttons of the ranges, with a pill that slides to the chosen one.
fn range_buttons(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    names: &[SharedString],
    selected: usize,
    choose: Handler<SharedString>,
) -> impl IntoElement + use<> {
    let theme = cx.theme().clone();
    let ink = Ink { dark: theme.is_dark() };
    let radius = theme.rounded_md();
    let Ring::Outside(width, ring) = button_ring(&theme);
    let pill = || {
        div()
            .absolute()
            .rounded(radius)
            .bg(ink.of(hex(NEUTRAL_100), chart::white(0.08)))
            .child(focus::outline(
                radius,
                1.,
                0.,
                ink.of(chart::black(0.06), chart::white(0.08)),
            ))
    };
    // `layoutId`
    let slots = use_slots(window, cx, key(id, "slots"));
    let place = slots.read(cx).relative(selected + 1, 0);
    let place =
        place.map(|place| layout::animate_bounds(window, cx, &key(id, "pill"), place, Spring::new(380., 30., 0.5)));
    let buttons: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let id = key_at(id, "option", index);
            let on = index == selected;
            let focus = keyed_focus(window, cx, key(&id, "focus"), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            // `transition-colors`
            let t = motion::animate(window, cx, key(&id, "on"), if on { 1. } else { 0. }, Tween::TAILWIND);
            let strong = ink.hex(NEUTRAL_950, WHITE);
            let rest = motion::mix_css(hex(NEUTRAL_500), strong, t);
            let hovered = motion::mix_css(ink.hex(NEUTRAL_800, NEUTRAL_200), strong, t);
            let (choose, chosen) = (choose.clone(), name.clone());
            div()
                .id(id)
                .relative()
                .cursor_pointer()
                .rounded(radius)
                .px_2p5()
                .py_1()
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .child(slot_probe(&slots, index + 1))
                .when(on && place.is_none(), |button| button.child(pill().inset_0()))
                .child(div().relative().child(name.clone()))
                .when(focus_visible, |button| {
                    button.child(focus::outline(radius, width, 0., ring))
                })
                .track_focus(&focus)
                .on_click(move |_, window, cx| choose(&chosen, window, cx))
                .hover_colors(HoverColors::default().text(rest, hovered))
        })
        .collect();
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap_0p5()
        .p_0p5()
        .child(slot_probe(&slots, 0))
        .children(place.map(|place| {
            pill()
                .left(place.left())
                .top(place.top())
                .w(place.size.width)
                .h(place.size.height)
        }))
        .children(buttons)
}

/// The switch that shows the pins, with its label.
fn following_switch(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    label: SharedString,
    on: bool,
    toggle: Toggle,
) -> gpui::Div {
    let theme = cx.theme().clone();
    let ink = Ink { dark: theme.is_dark() };
    let focus = keyed_focus(window, cx, key(id, "focus"), true);
    let focus_visible = focus::is_focus_visible(&focus, window, cx);
    let Ring::Outside(width, ring) = button_ring(&theme);
    let track = if on {
        ink.hex(NEUTRAL_900, WHITE)
    } else {
        ink.of(hex(NEUTRAL_200), chart::white(0.16))
    };
    let track = motion::transition_color(window, cx, key(id, "track"), track, Tween::tailwind(0.2));
    let x = if on { 14. } else { 0. };
    let x = motion::animate(window, cx, key(id, "x"), x, Spring::new(420., 30., 0.5));
    let knob = if on {
        ink.hex(WHITE, 0x111113)
    } else {
        ink.hex(WHITE, NEUTRAL_300)
    };
    let (label_toggle, label_focus) = (toggle.clone(), focus.clone());
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2p5()
        .child(
            div()
                .id(key(id, "label"))
                .cursor_pointer()
                .tw_text_xs()
                .text_color(ink.hex(NEUTRAL_500, NEUTRAL_400))
                .child(label)
                // A click on a `<label>` focuses its control and clicks it.
                .on_click(move |_, window, cx| {
                    window.focus(&label_focus, cx);
                    label_toggle(window, cx);
                }),
        )
        .child(
            div()
                .id(id.clone())
                .relative()
                .flex_none()
                .w(px(32.))
                .h(px(18.))
                .rounded_full()
                .bg(track)
                .cursor_pointer()
                .child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left(px(2. + x))
                        .size(px(14.))
                        .rounded_full()
                        .bg(knob)
                        .tw_shadow_xs(),
                )
                .when(focus_visible, |switch| {
                    switch.child(focus::outline(px(9999.), width, 0., ring))
                })
                .track_focus(&focus)
                .on_click(move |_, window, cx| toggle(window, cx)),
        )
}

/// What the `<svg>` draws.
struct Drawing {
    plot: Plot,
    /// The lines of the pins, and whether each is of the open one.
    lines: Vec<(f32, bool)>,
    bands: Vec<(Band, Hsla)>,
    crosshair: Option<f32>,
    ticks: Vec<(usize, SharedString)>,
    /// The dots on the axis: where, in what color, and whether they are hollow.
    markers: Vec<(f32, Hsla, bool)>,
    ink: Ink,
}

impl Drawing {
    fn paint(&self, window: &mut Window, cx: &mut App, origin: Point<Pixels>) {
        let Self { plot, ink, .. } = *self;
        let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
        let line = |window: &mut Window, from: P, to: P, width: f32, color: Hsla| {
            let mut line = Mesh::new();
            line.line(at(from.0, from.1), at(to.0, to.1), width, false);
            line.paint(window, color);
        };
        for &(x, open) in &self.lines {
            let (width, color) = if open {
                (1.25, ink.of(hex(NEUTRAL_400), chart::white(0.35)))
            } else {
                (1., ink.of(hex(NEUTRAL_200), chart::white(0.08)))
            };
            line(window, (x, 36.), (x, plot.base), width, color);
        }
        // Two areas each cover a part of the pixels on the line between them, and the ground would show through there.
        // Chrome's does not: each area goes under the one below it, which is painted over it.
        if self.bands.iter().all(|(_, color)| color.a >= 1.) {
            for (band, color) in self.bands.iter().rev() {
                fill(window, origin, &band.outline(1., plot.bottom()), *color);
            }
        } else {
            for (band, color) in &self.bands {
                fill(window, origin, &band.outline(0., plot.bottom()), *color);
            }
        }
        if let Some(x) = self.crosshair {
            let color = ink.of(hex(NEUTRAL_400), chart::white(0.4));
            chart::dashed_line(window, origin, (x, plot.top), (x, plot.base), 1., &[2., 3.], color);
        }

        let axis = ink.of(hex(NEUTRAL_200), chart::white(0.12));
        line(window, (PAD_X, plot.base), (PAD_X + plot.width, plot.base), 1., axis);
        let style = TextStyle::new(cx, 11., ink.hex(NEUTRAL_400, NEUTRAL_500)).tabular();
        let last = self.ticks.len().saturating_sub(1);
        for (tick, (index, label)) in self.ticks.iter().enumerate() {
            let x = plot.x(*index as f64);
            let long = if tick == 0 || tick == last { 3.5 } else { 2. };
            line(window, (x, plot.base - long), (x, plot.base + long), 1., axis);
            let anchor = match tick {
                0 => Anchor::Start,
                _ if tick == last => Anchor::End,
                _ => Anchor::Middle,
            };
            let place = (x, plot.base + 18.);
            chart::text(window, cx, origin, place, label, anchor, Baseline::Alphabetic, &style);
        }
        for &(x, color, hollow) in &self.markers {
            let center = (x, plot.base);
            if hollow {
                let ground = ink.hex(WHITE, 0x111113);
                chart::circle(window, origin, center, 3., ground, Some((1.5, color)));
            } else {
                chart::circle(window, origin, center, 3.5, color, None);
            }
        }
    }
}

/// Fills `outline` by SVG's `nonzero` rule: the curves of a smooth band may cross where it is thin.
fn fill(window: &mut Window, origin: Point<Pixels>, outline: &[P], color: Hsla) {
    if outline.len() < 3 {
        return;
    }
    let points: Vec<Point<Pixels>> = outline
        .iter()
        .map(|&(x, y)| point(origin.x + px(x), origin.y + px(y)))
        .collect();
    let mut path = PathBuilder::fill().with_style(gpui::PathStyle::Fill(gpui::FillOptions {
        fill_rule: gpui::FillRule::NonZero,
    }));
    path.add_polygon(&points, true);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// Moves the crosshair of `state` with the pointer over `hitbox`.
fn follow_pointer(window: &mut Window, hitbox: &Hitbox, bounds: Bounds<Pixels>, state: &Entity<State>, plot: Plot) {
    let index_at =
        move |position: Point<Pixels>| (plot.count > 0).then(|| plot.index_at(f32::from(position.x - bounds.origin.x)));
    let follow = |state: &Entity<State>| {
        let state = state.clone();
        move |index: Option<usize>, cx: &mut App| {
            state.update(cx, |state, cx| {
                if state.follow(index) {
                    cx.notify();
                }
            })
        }
    };
    let (down, down_hitbox) = (follow(state), hitbox.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left || !down_hitbox.is_hovered(window) {
            return;
        }
        // `e.preventDefault()`: a press does not take the focus.
        window.prevent_default();
        down(index_at(event.position), cx);
    });
    let (moved, move_hitbox) = (follow(state), hitbox.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble {
            let over = move_hitbox.is_hovered(window);
            moved(over.then(|| index_at(event.position)).flatten(), cx);
        }
    });
    let left = follow(state);
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble {
            left(None, cx);
        }
    });
}

impl RenderOnce for StackedAreaChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let ink = Ink { dark: theme.is_dark() };
        let wide = is_sm(window);
        let id = self.id.clone();
        let focus = keyed_focus(window, cx, key(&id, "focus"), true);
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            range: self.default_range.clone(),
            following: self.default_show_following,
            hidden: self.default_hidden_series.clone(),
            hover: None,
            over: false,
            active: None,
            hovered_pin: None,
            focused_pin: None,
            had_focus: false,
            pins: Vec::new(),
            popover: None,
            tooltip: None,
        });

        // The range asked for, or the one last chosen, or `defaultRange`, or the first.
        let names: Vec<SharedString> = self.ranges.iter().map(|(name, _)| name.clone()).collect();
        let selected = state.update(cx, |state, _| {
            let known = |name: &SharedString| names.iter().position(|known| known == name);
            let own = known(&state.range).or_else(|| known(&self.default_range)).unwrap_or(0);
            if let Some(name) = names.get(own) {
                state.range = name.clone();
            }
            self.range.as_ref().and_then(known).unwrap_or(own)
        });
        let range_name = names.get(selected).cloned().unwrap_or_default();
        let range = self
            .ranges
            .into_iter()
            .nth(selected)
            .map(|(_, range)| range)
            .unwrap_or_default();
        let series = self.series;
        let legend = legend(&series, self.legend_order.as_deref());
        let following = self.show_following.unwrap_or(state.read(cx).following);
        let hidden = self
            .hidden_series
            .clone()
            .unwrap_or_else(|| state.read(cx).hidden.clone());

        // `onFocus` and `onBlur` of the pins, and `onBlur` of the plot.
        let pins_id = key(&id, "pin");
        let pin_id = |pin: &StackedAreaPin| key(&pins_id, pin.id.clone());
        let focused = range.events.iter().filter(|_| following).find(|pin| {
            let focus = keyed_focus(window, cx, key(&pin_id(pin), "focus"), true);
            focus.is_focused(window)
        });
        let focused = focused.map(|pin| pin.id.clone());
        let (hover, active) = state.update(cx, |state, _| {
            // A pin that goes from under the pointer does not say that the pointer left it.
            let shown = |id: &SharedString| following && range.events.iter().any(|pin| pin.id == *id);
            state.hovered_pin.take_if(|hovered| !shown(hovered));
            state.focus_pin(focused);
            if chart::blurred(&mut state.had_focus, &focus, window) {
                state.hover = None;
            }
            (state.hover, state.active.clone())
        });

        let shown: Vec<&StackedAreaSeries> = series.iter().filter(|s| !hidden.contains(&s.key)).collect();
        let values: Vec<Vec<f64>> = shown
            .iter()
            .map(|series| range.points.iter().map(|point| point.value(&series.key)).collect())
            .collect();
        let totals: Vec<f64> = (0..range.points.len())
            .map(|index| values.iter().map(|values| values[index].max(0.)).sum())
            .collect();
        let last = totals.len().saturating_sub(1);
        let index = hover.map_or(last, |hover| hover.min(last));
        let first_total = totals.first().copied().unwrap_or(0.);
        let total = totals.get(index).copied().unwrap_or(0.);
        let delta = match range.delta_percent {
            Some(percent) if hover.is_none() && hidden.is_empty() => percent,
            _ if first_total > 0. => (total - first_total) / first_total * 100.,
            _ => 0.,
        };
        let comparison = match (hover, range.points.get(index)) {
            (Some(_), Some(point)) => point.label.clone(),
            _ => range.comparison_label.clone().unwrap_or(range_name),
        };
        let headline = match &self.format_value {
            Some(format) => format(total),
            None => chart::usd(total, 2, 2),
        };
        let (symbol, rest) = split_currency(&headline);

        let summary = {
            let (size, line) = if wide { (28., 35.) } else { (24., 30.) };
            div()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(ink.hex(NEUTRAL_500, NEUTRAL_400))
                        .child(self.title.clone()),
                )
                .child(
                    div()
                        .mt_1()
                        .flex()
                        .text_size(px(size))
                        .line_height(px(line))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tw_tabular_nums()
                        .text_color(ink.hex(NEUTRAL_950, WHITE))
                        // `tracking-tight`
                        .when(!symbol.is_empty(), |value| {
                            value.child(
                                text::tracked(symbol, size, -0.025)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(ink.hex(NEUTRAL_400, NEUTRAL_500)),
                            )
                        })
                        .child(text::tracked(rest, size, -0.025)),
                )
                .child(
                    div()
                        .mt_1()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .tw_text_xs()
                        .tw_tabular_nums()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if delta >= 0. {
                                    ink.hex(EMERALD_600, EMERALD_400)
                                } else {
                                    ink.hex(0xdc4e41, 0xdf5a4d)
                                })
                                .child(format!("{}{}%", if delta > 0. { "+" } else { "" }, two_decimals(delta))),
                        )
                        .child(div().text_color(ink.hex(NEUTRAL_400, NEUTRAL_600)).child("·"))
                        .child(div().text_color(hex(NEUTRAL_500)).child(comparison)),
                )
        };
        let choose = {
            let state = state.clone();
            let (held, on_change) = (self.range.is_some(), self.on_range_change);
            Rc::new(move |name: &SharedString, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.hover = None;
                    state.active = None;
                    if !held {
                        state.range = name.clone();
                    }
                    cx.notify();
                });
                if let Some(on_change) = &on_change {
                    on_change(name, window, cx);
                }
            })
        };
        let buttons =
            (!names.is_empty()).then(|| range_buttons(window, cx, &key(&id, "ranges"), &names, selected, choose));

        let measured = Measured::new(window, cx, key(&id, "size"));
        let width = measured.width(cx, 580.).round();
        let height = self.height;
        let plot = Plot::new(width, height, following && !range.events.is_empty(), range.points.len());
        let ready = measured.is_measured(cx) && width > 0.;
        let crosshair = hover.map(|_| plot.x(index as f64));

        // `AnimatePresence`: the pins of the last frame that are gone fade out where they were, under the others.
        let events: &[StackedAreaPin] = if following { &range.events } else { &[] };
        let mut pins: Vec<(StackedAreaPin, f32, bool)> = state
            .read(cx)
            .pins
            .iter()
            .filter(|(pin, _)| !events.iter().any(|event| event.id == pin.id))
            .map(|(pin, left)| (pin.clone(), *left, false))
            .collect();
        pins.extend(events.iter().filter(|_| ready).map(|pin| {
            let left = (plot.pin_x(pin.position) + pin.offset).max(16.).min(width - 16.);
            (pin.clone(), left, true)
        }));
        let mut kept = Vec::new();
        let (mut behind, mut avatars) = (Vec::new(), Vec::new());
        for (event, left, here) in pins {
            let id = pin_id(&event);
            let Some(t) = motion::presence(window, cx, key(&id, "shown"), here, fade(0.16)) else {
                continue;
            };
            let place = (left, motion::lerp(-4., 0., t), t);
            if let Some(variant) = event.secondary {
                behind.push(secondary_avatar(variant, place, ink));
            }
            avatars.push(pin(window, cx, id, &event, place, here, &series, &state, ink));
            kept.push((event, left));
        }

        let radius = theme.rounded_xl();
        let open = events.iter().find(|pin| active.as_ref() == Some(&pin.id));
        let open = open.map(|pin| Popover {
            left: (plot.pin_x(pin.position) - 96.).max(8.).min((width - 200.).max(8.)),
            actor: pin.actor.clone(),
            summary: pin.summary.clone(),
        });
        let popover_shown = motion::presence(window, cx, key(&id, "popover"), open.is_some(), fade(0.14));
        let tip = crosshair.zip(range.points.get(index)).map(|(x, point)| Tooltip {
            left: if x > width - 196. { (x - 188.).max(8.) } else { x + 12. },
            label: point.label.clone(),
            total,
            rows: legend
                .iter()
                .filter(|series| !hidden.contains(&series.key))
                .map(|series| (series.clone(), point.value(&series.key)))
                .collect(),
        });
        let tooltip_shown = motion::presence(window, cx, key(&id, "tooltip"), tip.is_some(), fade(0.12));
        let (open, tip) = state.update(cx, |state, _| {
            state.pins = kept;
            if open.is_some() {
                state.popover = open;
            }
            if tip.is_some() {
                state.tooltip = tip;
            }
            (state.popover.clone(), state.tooltip.clone())
        });
        let popover = popover_shown.zip(open).map(|(t, open)| {
            // `y` moves on the way in only.
            let y = motion::animate_from(window, cx, key(&id, "popover-y"), 4., 0., fade(0.14));
            popover(open, t, y, ink, radius)
        });
        let tooltip = tooltip_shown.zip(tip).map(|(t, tip)| tooltip(tip, t, ink, radius));

        let drawing = ready.then(|| {
            let drawing = Drawing {
                plot,
                lines: events
                    .iter()
                    .map(|pin| (plot.pin_x(pin.position), active.as_ref() == Some(&pin.id)))
                    .collect(),
                bands: plot
                    .bands(&values, &totals, self.smooth)
                    .into_iter()
                    .zip(&shown)
                    .map(|(band, series)| {
                        let color = match series.area {
                            Area::Series => series.color,
                            Area::Themed(light, dark) => ink.of(light, dark),
                        };
                        (band, color.opacity(series.fill_opacity))
                    })
                    .collect(),
                crosshair,
                ticks: ticks(&range, width),
                markers: events
                    .iter()
                    .flat_map(|pin| pin.axis_markers.iter().map(|marker| (pin.position, marker)))
                    .filter(|(_, marker)| !hidden.contains(&marker.series))
                    .filter_map(|(position, marker)| {
                        let x = plot.pin_x(position) + marker.offset;
                        let x = x.max(PAD_X + 4.).min(PAD_X + plot.width - 4.);
                        Some((x, find(&series, &marker.series)?.color, marker.hollow))
                    })
                    .collect(),
                ink,
            };
            let state = state.clone();
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox, window, cx| {
                    drawing.paint(window, cx, bounds.origin);
                    follow_pointer(window, &hitbox, bounds, &state, plot);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        });
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let Ring::Outside(ring_width, ring) = button_ring(&theme);
        let (keys, key_focus) = (state.clone(), focus.clone());
        let stage = div()
            .relative()
            .mt_2()
            .w_full()
            .h(px(height))
            .child(measured.probe())
            .child(
                div()
                    .id(key(&id, "plot"))
                    .absolute()
                    .inset_0()
                    .cursor(CursorStyle::Crosshair)
                    .track_focus(&focus)
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        chart::key_pressed(event, &key_focus, window, cx);
                        let keystroke = &event.keystroke;
                        let held = &keystroke.modifiers;
                        if held.control || held.alt || held.platform || plot.count == 0 {
                            return;
                        }
                        let last = plot.last();
                        keys.update(cx, |state, cx| {
                            let from = state.hover.unwrap_or(last).min(last);
                            match keystroke.key.as_str() {
                                "right" => state.hover = Some((from + 1).min(last)),
                                "left" => state.hover = Some(from.saturating_sub(1)),
                                "escape" => {
                                    state.hover = None;
                                    state.active = None;
                                }
                                _ => return,
                            }
                            cx.notify();
                        });
                        if matches!(keystroke.key.as_str(), "right" | "left") {
                            cx.stop_propagation();
                        }
                    })
                    // `focus-visible:ring-2 focus-visible:ring-inset`, which the `<svg>` draws over.
                    .when(focus_visible, |plot| {
                        plot.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(theme.rounded_lg())
                                .border(px(ring_width))
                                .border_color(ring),
                        )
                    })
                    .children(drawing),
            )
            .children(behind)
            .children(avatars)
            .children(popover)
            .children(tooltip);

        let on_hidden = self.on_hidden_series_change;
        let held = self.hidden_series.is_some();
        let chips: Vec<_> = legend
            .iter()
            .map(|series| {
                let off = hidden.contains(&series.key);
                let mut next = hidden.clone();
                if off {
                    next.retain(|key| *key != series.key);
                } else {
                    next.push(series.key.clone());
                }
                let (state, on_hidden) = (state.clone(), on_hidden.clone());
                let id = key(&key(&id, "chip"), series.key.clone());
                let toggle = Rc::new(move |window: &mut Window, cx: &mut App| {
                    if !held {
                        state.update(cx, |state, cx| {
                            state.hidden.clone_from(&next);
                            cx.notify();
                        });
                    }
                    if let Some(on_hidden) = &on_hidden {
                        on_hidden(&next, window, cx);
                    }
                });
                chip(window, cx, id, series, off, toggle)
            })
            .collect();
        let toggle = {
            let (held, on_change) = (self.show_following.is_some(), self.on_show_following_change);
            Rc::new(move |window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.active = None;
                    if !held {
                        state.following = !following;
                    }
                    cx.notify();
                });
                if let Some(on_change) = &on_change {
                    on_change(&!following, window, cx);
                }
            })
        };
        let switch = following_switch(
            window,
            cx,
            &key(&id, "following"),
            self.following_label,
            following,
            toggle,
        );

        div()
            .w_full()
            .rounded(theme.rounded_2xl())
            .bg(ink.hex(WHITE, 0x111113))
            .shadow(vec![
                shadow(0., 1., 2., 0., chart::black(0.05)),
                shadow(0., 18., 40., -28., chart::black(0.28)),
            ])
            .p(px(if wide { 24. } else { 20. }))
            .line_height(relative(1.5))
            .text_color(ink.hex(NEUTRAL_900, NEUTRAL_100))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .child(summary)
                    .children(buttons),
            )
            .child(stage)
            .child(
                div()
                    .mt_3()
                    .flex()
                    .gap_3()
                    .map(|footer| {
                        if wide {
                            footer.items_center().justify_between()
                        } else {
                            footer.flex_col()
                        }
                    })
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .min_w_0()
                            .items_center()
                            .gap_1p5()
                            .children(chips),
                    )
                    .child(if wide { switch } else { switch.self_start() }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn week() -> StackedAreaRange {
        StackedAreaChart::default_ranges().remove(1).1
    }

    /// The values of the default series over `range`, and their totals.
    fn stack(range: &StackedAreaRange) -> (Vec<Vec<f64>>, Vec<f64>) {
        let values: Vec<Vec<f64>> = StackedAreaChart::default_series()
            .iter()
            .map(|series| range.points.iter().map(|point| point.value(&series.key)).collect())
            .collect();
        let totals = (0..range.points.len())
            .map(|index| values.iter().map(|values| values[index]).sum())
            .collect();
        (values, totals)
    }

    #[test]
    fn pins_are_where_easyui_puts_them() {
        // `style.left` of the pins on easyui.site, in a plot 592px wide.
        let range = week();
        let plot = Plot::new(592., 224., true, range.points.len());
        for (pin, left) in range.events.iter().zip([88.65, 186.367, 217.35, 279.317, 355.583]) {
            assert!((plot.pin_x(pin.position) - left).abs() < 1e-2, "{}", pin.id);
        }
        // A position past the last point is on the last point.
        assert_eq!(plot.pin_x(99.), 582.);
    }

    #[test]
    fn the_pointer_takes_the_nearest_point() {
        let plot = Plot::new(592., 224., true, 25);
        let step = 572. / 24.;
        assert_eq!(plot.index_at(-50.), 0);
        assert_eq!(plot.index_at(10. + step * 0.4), 0);
        assert_eq!(plot.index_at(10. + step * 0.6), 1);
        assert_eq!(plot.index_at(700.), 24);
    }

    #[test]
    fn each_band_lies_on_the_one_below() {
        let range = week();
        let (values, totals) = stack(&range);
        let plot = Plot::new(592., 224., true, range.points.len());
        let bands = plot.bands(&values, &totals, false);
        assert_eq!(bands.len(), 5);
        for pair in bands.windows(2) {
            assert_eq!(pair[0].above, pair[1].below);
        }
        // The highest total, of Thursday at 14:00, is 1/1.14 of the way from the bottom (178) up to the pins (46).
        let top = bands[4].above.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        assert!((top - (178. - 132. / 1.14)).abs() < 1e-3);
        assert!(bands[0].below.iter().all(|p| p.1 == 178.));
    }

    #[test]
    fn an_area_goes_under_the_one_below_it_but_not_out_of_the_stack() {
        let band = Band {
            above: vec![(0., 10.), (10., 12.)],
            below: vec![(0., 20.), (10., 29.5)],
        };
        assert_eq!(band.outline(0., 30.), [(0., 10.), (10., 12.), (10., 29.5), (0., 20.)]);
        assert_eq!(band.outline(1., 30.), [(0., 10.), (10., 12.), (10., 30.), (0., 21.)]);
    }

    #[test]
    fn a_smooth_band_goes_through_its_points() {
        let range = week();
        let (values, totals) = stack(&range);
        let plot = Plot::new(592., 224., true, range.points.len());
        let straight = plot.bands(&values, &totals, false);
        let smooth = plot.bands(&values, &totals, true);
        for (straight, smooth) in straight.iter().zip(&smooth) {
            for p in &straight.above {
                assert!(smooth.above.iter().any(|s| chart::dist(*s, *p) < 1e-2), "{p:?}");
            }
        }
    }

    #[test]
    fn ticks_spread_over_a_range_without_its_own() {
        let mut range = week();
        range.x_ticks.clear();
        let indices = |width| ticks(&range, width).iter().map(|(index, _)| *index).collect::<Vec<_>>();
        assert_eq!(indices(592.), [0, 4, 8, 12, 16, 20, 24]);
        assert_eq!(indices(300.), [0, 8, 16, 24]);
        assert!(ticks(&StackedAreaRange::default(), 592.).is_empty());
    }

    #[test]
    fn the_legend_has_every_series_once() {
        let keys = |legend: Vec<StackedAreaSeries>| -> Vec<String> {
            legend.iter().map(|series| series.key.to_string()).collect()
        };
        let series = StackedAreaChart::default_series();
        assert_eq!(keys(legend(&series, None)), DEFAULT_LEGEND_ORDER);
        assert_eq!(keys(legend(&series[..2], None)), ["usdt", "ada"]);
        let order = ["eth".into(), "none".into()];
        assert_eq!(
            keys(legend(&series, Some(&order))),
            ["eth", "usdt", "ada", "matic", "avax"]
        );
    }

    #[test]
    fn numbers_read_as_easyui_writes_them() {
        // `toFixed(2)` in JavaScript.
        for (value, text) in [
            (-18.28, "-18.28"),
            (34.8, "34.80"),
            (0.125, "0.13"),
            (-0.375, "-0.38"),
            (1.005, "1.00"),
            (0.25, "0.25"),
        ] {
            assert_eq!(two_decimals(value), text);
        }
        assert_eq!(split_currency("$169,177.80"), ("$", "169,177.80"));
        assert_eq!(split_currency("-€3"), ("-€", "3"));
        assert_eq!(split_currency("-12 ms"), ("", "-12 ms"));
    }

    #[test]
    fn a_pin_opens_under_the_pointer_and_with_the_focus() {
        let mut state = State {
            range: "7d".into(),
            following: true,
            hidden: Vec::new(),
            hover: None,
            over: false,
            active: None,
            hovered_pin: None,
            focused_pin: None,
            had_focus: false,
            pins: Vec::new(),
            popover: None,
            tooltip: None,
        };
        let (a, b): (SharedString, SharedString) = ("a".into(), "b".into());
        state.hover_pin(&a, true);
        assert_eq!(state.active, Some(a.clone()));
        // A click closes it while the pointer stays, and the next one opens it.
        state.click_pin(&a);
        assert_eq!(state.active, None);
        state.click_pin(&a);
        assert_eq!(state.active, Some(a.clone()));
        // The pointer leaves one pin after it enters the next.
        state.hover_pin(&b, true);
        state.hover_pin(&a, false);
        assert_eq!(state.active, Some(b.clone()));
        state.hover_pin(&b, false);
        assert_eq!(state.active, None);
        state.focus_pin(Some(a.clone()));
        assert_eq!(state.active, Some(a.clone()));
        state.focus_pin(Some(b.clone()));
        assert_eq!(state.active, Some(b));
        state.focus_pin(None);
        assert_eq!(state.active, None);
    }

    #[test]
    fn the_crosshair_of_the_keys_stays_until_the_pointer_leaves_the_plot() {
        let mut plot = State {
            range: "7d".into(),
            following: true,
            hidden: Vec::new(),
            hover: Some(3),
            over: false,
            active: None,
            hovered_pin: None,
            focused_pin: None,
            had_focus: true,
            pins: Vec::new(),
            popover: None,
            tooltip: None,
        };
        assert!(!plot.follow(None));
        assert_eq!(plot.hover, Some(3));
        assert!(plot.follow(Some(5)));
        assert!(plot.follow(None));
        assert_eq!(plot.hover, None);
    }
}
