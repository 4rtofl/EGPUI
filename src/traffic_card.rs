// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Traffic Card (<https://easyui.site/components/traffic-card>).
//!
//! # Differences from EasyUI
//!
//! - The SVG capsules are drawn on GPUI's `canvas`. Their entrance (`scaleY` from 0.9 at the bottom, and a fade) is
//!   computed from the time the range was first shown, as React mounts the columns again for each range.
//! - The number's `tracking-[-0.04em]`: GPUI has no letter spacing, so it is drawn by `text::TrackedText`, which paints
//!   each glyph after the spacing of the characters before it. The unit is put on the number's baseline with a top
//!   margin: GPUI's text gives taffy no baseline. The title's `tracking-[-0.01em]` is drawn by `text::TrackedText` too,
//!   cut with "…" at its box's width. The tooltip's `backdrop-blur` is left out.
//! - `aria-label`, the live region, the table for screen readers and `className` are left out: EGPUI fills no
//!   accessibility tree.
//! - The card is drawn from its second frame, once the chart's width is known: React measures it before the first
//!   paint.
//! - The caller can add a legend below the axis and a ring around the card, change the background and the
//!   size of the headline number, and set the words shown for fewer than two points.
//! - `prefers-reduced-motion` is not read: pass it on with [`TrafficCard::reduce_motion`].

use std::rc::Rc;

use gpui::{
    App, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, ParentElement, RenderOnce, SharedString,
    Styled, Window, canvas, div, prelude::*, px, relative,
};

use crate::chart::{self, EASE_OUT, PillStyle, PillSwitch, card_ground, card_shadow, key, muted, ring, strong};
use crate::focus;
use crate::layout::Measured;
use crate::motion::{self, Spring, Tween};
use crate::tailwind::{NEUTRAL_50, NEUTRAL_300, NEUTRAL_700, NEUTRAL_900, WHITE};
use crate::tailwind::{TailwindShadow, TailwindText};
use crate::text;
use crate::theme::{ActiveTheme, Theme, shadow};
use crate::truncate::TruncatedText;

/// `TRAFFIC_COLORS`: the channel colors, in order.
pub const TRAFFIC_COLORS: [u32; 5] = [0xf26f6f, 0xa78bfa, 0x5b9dff, 0x9bc8fd, 0xf2c66d];

const TOOLTIP_W: f32 = 150.;
const HOVER_SPRING: Spring = Spring::new(380., 34., 1.);

/// A traffic channel of a [`TrafficCard`]: the key of its visits in each [`TrafficPoint`], its name and its color.
#[derive(Clone, Debug)]
pub struct TrafficChannel {
    id: SharedString,
    label: SharedString,
    color: Option<Hsla>,
}

impl TrafficChannel {
    /// The channel `id`, named `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color: None,
        }
    }

    /// Its color (by default the next of [`TRAFFIC_COLORS`]).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    fn color_at(&self, index: usize) -> Hsla {
        self.color
            .unwrap_or_else(|| chart::hex(TRAFFIC_COLORS[index % TRAFFIC_COLORS.len()]))
    }
}

/// A column of a [`TrafficCard`]: its axis label and the visits of each channel.
#[derive(Clone, Debug)]
pub struct TrafficPoint {
    label: SharedString,
    values: Vec<(SharedString, f64)>,
}

impl TrafficPoint {
    /// The interval `label` (`Oct 04`), with no visits yet.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            values: Vec::new(),
        }
    }

    /// The visits of the channel `id`.
    pub fn value(mut self, id: impl Into<SharedString>, visits: f64) -> Self {
        self.values.push((id.into(), visits));
        self
    }

    fn get(&self, id: &str) -> f64 {
        self.values
            .iter()
            .find(|(k, _)| k.as_ref() == id)
            .map_or(0., |(_, v)| if v.is_finite() { v.max(0.) } else { 0. })
    }
}

/// A range of a [`TrafficCard`] (`Day`, `Week`): its columns, oldest first.
#[derive(Clone, Debug)]
pub struct TrafficRange {
    id: SharedString,
    label: SharedString,
    caption: Option<SharedString>,
    total: Option<f64>,
    points: Vec<TrafficPoint>,
}

impl TrafficRange {
    /// The range `id`, named `label` on the switch.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, points: Vec<TrafficPoint>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            caption: None,
            total: None,
            points,
        }
    }

    /// The line under the title (`Last 20 days`).
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// The headline number (by default the sum of all the columns).
    pub fn total(mut self, total: f64) -> Self {
        self.total = Some(total);
        self
    }
}

type Format = Rc<dyn Fn(f64) -> String>;
type RangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A compact traffic block: a big visit count, a range switch, and stacked columns where every channel is its own
/// rounded capsule. Hovering a column shows its channels.
///
/// ```no_run
/// use egpui::{TrafficCard, TrafficChannel, TrafficPoint, TrafficRange};
/// # fn view() -> impl gpui::IntoElement {
/// let points = vec![
///     TrafficPoint::new("Nov 16").value("direct", 210.).value("search", 340.),
///     TrafficPoint::new("Nov 17").value("direct", 190.).value("search", 360.),
/// ];
/// TrafficCard::new("traffic")
///     .channels(vec![TrafficChannel::new("direct", "Direct"), TrafficChannel::new("search", "Search")])
///     .ranges(vec![TrafficRange::new("day", "Day", points)])
/// # }
/// ```
#[derive(IntoElement)]
pub struct TrafficCard {
    id: ElementId,
    ranges: Vec<TrafficRange>,
    channels: Vec<TrafficChannel>,
    default_range: Option<SharedString>,
    on_range_change: Option<RangeHandler>,
    title: SharedString,
    unit: SharedString,
    format: Format,
    height: f32,
    value_size: f32,
    background: Option<Hsla>,
    ring: Option<Hsla>,
    empty_label: SharedString,
    show_legend: bool,
    animated: bool,
    reduce_motion: bool,
}

impl TrafficCard {
    /// A card titled `Traffic`, with no data yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            ranges: Vec::new(),
            channels: Vec::new(),
            default_range: None,
            on_range_change: None,
            title: "Traffic".into(),
            unit: "visits".into(),
            format: Rc::new(|n| chart::full_format(chart::js_round(n))),
            height: 132.,
            value_size: 40.,
            background: None,
            ring: None,
            empty_label: "Not enough data".into(),
            show_legend: false,
            animated: true,
            reduce_motion: false,
        }
    }

    /// The ranges on the switch.
    pub fn ranges(mut self, ranges: Vec<TrafficRange>) -> Self {
        self.ranges = ranges;
        self
    }

    /// The channels, from the bottom of each column.
    pub fn channels(mut self, channels: Vec<TrafficChannel>) -> Self {
        self.channels = channels;
        self
    }

    /// The range shown first (by default the first one).
    pub fn default_range(mut self, id: impl Into<SharedString>) -> Self {
        self.default_range = Some(id.into());
        self
    }

    /// Runs `handler` with the id of the range chosen on the switch.
    pub fn on_range_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_range_change = Some(Rc::new(handler));
        self
    }

    /// The title (`Traffic` by default).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The noun after the headline number (`visits` by default).
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// How the numbers are written (rounded, `1,234` by default).
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// The height of the chart.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Size of the headline number in pixels (40 by default).
    pub fn value_size(mut self, size: f32) -> Self {
        self.value_size = size;
        self
    }

    /// The card background, also blended into the dimmed columns.
    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Adds a one-pixel ring around the card.
    pub fn ring(mut self, color: impl Into<Hsla>) -> Self {
        self.ring = Some(color.into());
        self
    }

    /// What the chart says when there are fewer than two points.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// Whether to list the channels below the axis when there is more than one (off by default).
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    fn legend(&self) -> Option<gpui::Div> {
        (self.show_legend && self.channels.len() > 1).then(|| {
            div()
                .mt(px(10.))
                .flex()
                .flex_wrap()
                .gap_x_4()
                .gap_y_1()
                .text_size(px(12.))
                .text_color(muted())
                .children(self.channels.iter().enumerate().map(|(i, channel)| {
                    div()
                        .debug_selector(|| format!("traffic-legend-{i}"))
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap_1p5()
                        .child(div().flex_none().size_2().rounded_full().bg(channel.color_at(i)))
                        .child(div().min_w_0().child(channel.label.clone()))
                }))
        })
    }

    /// Whether the number counts up and the columns rise when shown (by default they do).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Whether the system asks for less motion (`prefers-reduced-motion`, which GPUI does not read):
    /// nothing counts up or rises, and the ring and the tooltip are at once at the column being read. Fades stay.
    pub fn reduce_motion(mut self, reduce: bool) -> Self {
        self.reduce_motion = reduce;
        self
    }
}

/// `RangeSwitch`'s look.
fn range_switch_style(theme: &Theme) -> PillStyle {
    let dark = theme.is_dark();
    PillStyle {
        track: if dark { chart::white(0.07) } else { chart::black(0.045) },
        padding: px(3.),
        gap: px(0.),
        radius: px(9999.),
        pill_radius: None,
        height: px(28.),
        padding_x: px(14.),
        text_size: px(12.),
        mono: false,
        on_text: chart::pick(theme, NEUTRAL_900, NEUTRAL_50),
        off_text: muted(),
        off_hover_text: Some(chart::pick(theme, NEUTRAL_700, NEUTRAL_300)),
        pill: if dark { chart::white(0.14) } else { chart::hex(WHITE) },
        pill_border: None,
        pill_shadow: if dark {
            Vec::new()
        } else {
            vec![shadow(0., 1., 2., 0., chart::black(0.14))]
        },
        track_border: None,
        spring: Spring::from_duration(0.3, 0.12),
        color_transition: Tween::tailwind(0.15),
        ring: Some(chart::button_ring(theme)),
        roving: true,
    }
}

struct Segment {
    y: f32,
    h: f32,
    color: Hsla,
}

struct Column {
    x: f32,
    top: f32,
    segments: Vec<Segment>,
}

/// The capsules of each column, stacked up from the bottom with 3px between them.
fn columns(points: &[TrafficPoint], channels: &[TrafficChannel], width: f32, height: f32) -> (Vec<Column>, f32, f32) {
    let n = points.len();
    let totals: Vec<f64> = points
        .iter()
        .map(|p| channels.iter().map(|c| p.get(&c.id)).sum())
        .collect();
    let (pad_top, gap_y) = (6., 3.);
    let max_total = totals.iter().copied().fold(1., f64::max);
    let max_segments = points
        .iter()
        .map(|p| channels.iter().filter(|c| p.get(&c.id) > 0.).count())
        .max()
        .unwrap_or(0)
        .max(1);
    let scale = (height - pad_top - gap_y * (max_segments as f32 - 1.)).max(1.) / max_total as f32;
    let step_x = width / n.max(1) as f32;
    let bar_w = (step_x * 0.44).clamp(3., 10.);
    let columns = points
        .iter()
        .enumerate()
        .map(|(i, point)| {
            let mut segments = Vec::new();
            let mut cursor = height;
            for (ci, channel) in channels.iter().enumerate() {
                let value = point.get(&channel.id);
                if value <= 0. {
                    continue;
                }
                let h = (value as f32 * scale).max(2.);
                segments.push(Segment {
                    y: cursor - h,
                    h,
                    color: channel.color_at(ci),
                });
                cursor -= h + gap_y;
            }
            Column {
                x: step_x * i as f32 + step_x / 2. - bar_w / 2.,
                top: segments.last().map_or(height, |s| s.y),
                segments,
            }
        })
        .collect();
    (columns, step_x, bar_w)
}

struct TrafficState {
    range: Option<SharedString>,
    active: Option<usize>,
    focus: FocusHandle,
    had_focus: bool,
}

/// A column as drawn this frame: its x, its entrance progress, and its segments' y, height and color.
type PaintedColumn = (f32, f32, Vec<(f32, f32, Hsla)>);

impl RenderOnce for TrafficCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page_outline = focus::chart_outline(cx);
        let id = self.id.clone();
        let reduce = self.reduce_motion;
        let anim = self.animated && !reduce;
        let first_range = self
            .default_range
            .clone()
            .or_else(|| self.ranges.first().map(|r| r.id.clone()));
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, cx| TrafficState {
            range: first_range,
            active: None,
            focus: cx.focus_handle().tab_stop(true),
            had_focus: false,
        });
        // `onBlur={() => setActive(null)}`
        state.update(cx, |s, cx| {
            if chart::blurred(&mut s.had_focus, &s.focus, window) {
                s.active = None;
                cx.notify();
            }
        });
        let size_state = Measured::new(window, cx, key(&id, "size"));
        let measured = size_state.is_measured(cx);
        let width = size_state.width(cx, 340.);
        let height = self.height;
        let range_id = state.read(cx).range.clone();
        let range = self
            .ranges
            .iter()
            .find(|r| Some(&r.id) == range_id.as_ref())
            .or(self.ranges.first());
        let points: &[TrafficPoint] = range.map_or(&[], |r| &r.points);
        let n = points.len();
        let active = state.read(cx).active.filter(|a| *a < n);
        let totals: Vec<f64> = points
            .iter()
            .map(|p| self.channels.iter().map(|c| p.get(&c.id)).sum())
            .collect();
        let total = range.and_then(|r| r.total).unwrap_or_else(|| totals.iter().sum());
        let (cols, step_x, bar_w) = columns(points, &self.channels, width, height);

        // The headline counts up from 0 when first shown, and moves to each new total.
        let shown = if anim {
            let counted = motion::animate_from(
                window,
                cx,
                key(&id, "total"),
                0.,
                total as f32,
                Tween::new(0.9, EASE_OUT),
            );
            chart::settled(counted, total)
        } else {
            total
        };

        // Ring and tooltip: placed at once when they appear, then glide.
        let target = active.and_then(|a| cols.get(a)).map(|column| {
            let right = column.x + bar_w + 8.;
            let tip = if right + TOOLTIP_W <= width {
                right
            } else {
                4f32.max(column.x - 8. - TOOLTIP_W)
            };
            (column.x - 3., column.top - 3., height - column.top + 6., tip)
        });
        let mut glide = |name: &str, to: Option<f32>| {
            let name = key(&id, name);
            if reduce {
                // The first place after none is taken at once.
                chart::follow(window, cx, name.clone(), None, HOVER_SPRING);
            }
            chart::follow(window, cx, name, to, HOVER_SPRING)
        };
        let ring_x = glide("ring-x", target.map(|t| t.0));
        let ring_y = glide("ring-y", target.map(|t| t.1));
        let ring_h = glide("ring-h", target.map(|t| t.2));
        let tip_x = glide("tip-x", target.map(|t| t.3));
        let ring_opacity = motion::animate(
            window,
            cx,
            key(&id, "ring-o"),
            if active.is_some() { 1. } else { 0. },
            Tween::ease_in_out(0.12),
        );
        let tip_opacity = motion::animate(
            window,
            cx,
            key(&id, "tip-o"),
            if active.is_some() { 1. } else { 0. },
            Tween::new(0.14, EASE_OUT),
        );

        // The columns rise in again for each range, as React mounts them again.
        let range_key = range.map_or(SharedString::default(), |r| r.id.clone());
        let t = if anim && measured {
            chart::elapsed(window, cx, key(&id, format!("enter-{range_key}")))
        } else {
            f32::INFINITY
        };
        let slab = self.background.unwrap_or_else(|| card_ground(&theme));
        let painted: Vec<PaintedColumn> = cols
            .iter()
            .enumerate()
            .map(|(i, column)| {
                let p = ((t - i as f32 * 0.02) / 0.55).clamp(0., 1.);
                if p < 1. {
                    window.request_animation_frame();
                }
                let e = EASE_OUT.apply(p);
                let dim = active.is_some() && active != Some(i);
                let mix = motion::animate(
                    window,
                    cx,
                    chart::key_at(&id, "dim", i),
                    if dim { 1. } else { 0. },
                    Tween::css(0.18),
                );
                let scale = motion::lerp(0.9, 1., e);
                let segments = column
                    .segments
                    .iter()
                    .map(|segment| {
                        let y = height - (height - segment.y) * scale;
                        let color = crate::motion::mix(segment.color, slab, 0.62 * mix);
                        (y, segment.h * scale, color.opacity(e))
                    })
                    .collect();
                (column.x, e, segments)
            })
            .collect();

        let switch = (self.ranges.len() > 1).then(|| {
            let on_change = self.on_range_change.clone();
            let switch_state = state.clone();
            PillSwitch::new(
                key(&id, "range"),
                range.map_or(SharedString::default(), |r| r.id.clone()),
                self.ranges.iter().map(|r| (r.id.clone(), r.label.clone())).collect(),
                range_switch_style(&theme),
            )
            .on_change(move |value, window, cx| {
                switch_state.update(cx, |s, cx| {
                    s.range = Some(value.clone());
                    s.active = None;
                    cx.notify();
                });
                if let Some(on_change) = &on_change {
                    on_change(value, window, cx);
                }
            })
        });

        let header = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(strong(&theme))
                            .child(text::TrackedText::new(self.title.clone(), -0.01).truncate()),
                    )
                    .children(range.and_then(|r| r.caption.clone()).map(|caption| {
                        div()
                            .mt_0p5()
                            .truncate()
                            .text_size(px(12.5))
                            .text_color(muted())
                            .child(TruncatedText::new(caption))
                    })),
            )
            .children(switch);

        let headline_margins = text::baseline_margins([
            text::baseline(self.value_size, self.value_size),
            text::baseline(13., 19.5),
        ]);
        let headline = div()
            .mt_4()
            .flex()
            .items_start()
            .gap_2()
            .child(
                // `tracking-[-0.04em]`
                text::tracked(&(self.format)(shown), self.value_size, -0.04)
                    .tw_tabular_nums()
                    .mt(headline_margins[0])
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(relative(1.))
                    .text_color(chart::pick(&theme, NEUTRAL_900, NEUTRAL_50)),
            )
            .child(
                div()
                    .mt(headline_margins[1])
                    .text_size(px(13.))
                    .text_color(muted())
                    .child(self.unit.clone()),
            );

        let chart = (n > 1 && measured).then(|| {
            let state = state.clone();
            let painted = Rc::new(painted);
            canvas(
                move |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
                move |bounds, hitbox, window, _| {
                    for (x, _, segments) in painted.iter() {
                        for (y, h, color) in segments {
                            chart::rect(
                                window,
                                bounds.origin,
                                *x,
                                *y,
                                bar_w,
                                *h,
                                (bar_w / 2.).min(h / 2.),
                                *color,
                            );
                        }
                    }
                    let pick = move |(x, _): chart::P| (x / step_x).floor().clamp(0., n as f32 - 1.) as usize;
                    let move_state = state.clone();
                    chart::on_pointer_move(window, &hitbox, bounds, move |local, _, _, cx| {
                        let next = local.map(pick);
                        move_state.update(cx, |s, cx| {
                            if s.active != next {
                                s.active = next;
                                cx.notify();
                            }
                        });
                    });
                    let down_state = state.clone();
                    chart::on_pointer_down(window, &hitbox, bounds, move |local, _, _, cx| {
                        let Some(local) = local else { return };
                        down_state.update(cx, |s, cx| {
                            s.active = Some(pick(local));
                            cx.notify();
                        });
                    });
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        });

        let ring_border = if theme.is_dark() {
            chart::white(0.25)
        } else {
            chart::black(0.16)
        };
        let hover_ring = div()
            .debug_selector(|| "traffic-ring".into())
            .absolute()
            .left(px(ring_x))
            .top(px(ring_y))
            .w(px(bar_w + 6.))
            .h(px(ring_h))
            .rounded(px(bar_w / 2. + 3.))
            .border_1()
            .border_color(ring_border)
            .opacity(ring_opacity);

        let tooltip = div()
            .absolute()
            .left(px(tip_x))
            .top_0()
            .w(px(TOOLTIP_W))
            .rounded(theme.rounded_xl())
            .bg(if theme.is_dark() {
                chart::hex(NEUTRAL_900).opacity(0.95)
            } else {
                chart::white(0.95)
            })
            .px_2p5()
            .py_2()
            .text_size(px(11.))
            .tw_shadow_lg()
            .opacity(tip_opacity)
            .children(active.and_then(|a| points.get(a)).map(|point| {
                let a = active.unwrap_or(0);
                div()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(strong(&theme))
                            .child(div().truncate().child(TruncatedText::new(point.label.clone())))
                            .child(div().tw_tabular_nums().flex_none().child((self.format)(totals[a]))),
                    )
                    .child(div().mt_1p5().flex().flex_col().gap(px(3.)).children(
                        self.channels.iter().enumerate().filter_map(|(ci, channel)| {
                            let value = point.get(&channel.id);
                            (value > 0.).then(|| {
                                let color = channel.color_at(ci);
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .child(
                                        div()
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_1p5()
                                            .text_color(muted())
                                            .child(div().flex_none().size_1p5().rounded_full().bg(color))
                                            .child(div().truncate().child(TruncatedText::new(channel.label.clone()))),
                                    )
                                    .child(
                                        div()
                                            .tw_tabular_nums()
                                            .flex_none()
                                            .text_color(strong(&theme))
                                            .child((self.format)(value)),
                                    )
                            })
                        }),
                    ))
            }))
            .child(ring(&theme, theme.rounded_xl()));

        let focus = state.read(cx).focus.clone();
        let focus_visible = n > 1 && focus::is_focus_visible(&focus, window, cx);
        let key_focus = focus.clone();
        let key_state = state.clone();
        let out_state = state.clone();
        div()
            .id(key(&id, "card"))
            .relative()
            .w_full()
            .min_w_0()
            .rounded(px(20.))
            .bg(slab)
            .p_5()
            .text_color(chart::body(&theme))
            .line_height(relative(1.5))
            .shadow(card_shadow(24., 48., -32., 0.18))
            .on_mouse_down_out(move |_, _, cx| {
                out_state.update(cx, |s, cx| {
                    if s.active.take().is_some() {
                        cx.notify();
                    }
                })
            })
            .child(header)
            .child(headline)
            .child(
                div()
                    .id(key(&id, "chart"))
                    .debug_selector(|| "traffic-plot".into())
                    .relative()
                    .mt_4()
                    .h(px(height))
                    // The `<svg tabIndex={0}>` is there from two points on.
                    .when(n > 1, |el| el.track_focus(&focus))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        chart::key_pressed(event, &key_focus, window, cx);
                        if focus::modified_move(&event.keystroke) {
                            return;
                        }
                        if n == 0 {
                            return;
                        }
                        let last = n as i64 - 1;
                        let handled = key_state.update(cx, |s, cx| {
                            s.active = match event.keystroke.key.as_str() {
                                "right" => Some((s.active.map_or(last - 1, |a| a as i64) + 1).clamp(0, last) as usize),
                                "left" => Some((s.active.map_or(last + 1, |a| a as i64) - 1).clamp(0, last) as usize),
                                "home" => Some(0),
                                "end" => Some(n - 1),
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
                    .child(size_state.probe())
                    .children(chart)
                    .child(hover_ring)
                    .child(tooltip)
                    .children(chart::focus_outlines(
                        focus_visible,
                        theme.rounded_md(),
                        Some(chart::plot_ring(&theme)),
                        1.,
                        page_outline,
                    ))
                    .children((n < 2).then(|| {
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(12.5))
                            .text_color(muted())
                            .child(self.empty_label.clone())
                    })),
            )
            .child(
                div()
                    .tw_tabular_nums()
                    .mt_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .text_size(px(11.5))
                    .text_color(muted())
                    .child(points.first().map_or(SharedString::default(), |p| p.label.clone()))
                    .child(points.last().map_or(SharedString::default(), |p| p.label.clone())),
            )
            .children(self.legend())
            .children(self.ring.map(|color| focus::outline(px(20.), 1., 0., color)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_legend_is_opt_in_and_shares_the_column_colors() {
        let first = TrafficChannel::new("a", "Direct");
        let second = TrafficChannel::new("b", "Search").color(chart::hex(0x338ced));
        let both = vec![first.clone(), second];
        let card = TrafficCard::new("traffic").channels(both.clone());
        assert!(card.legend().is_none());
        assert_eq!(card.value_size, 40.);
        assert_eq!(card.empty_label.as_ref(), "Not enough data");
        let card = card.show_legend(true);
        assert!(card.legend().is_some());
        let points = [TrafficPoint::new("x").value("a", 1.).value("b", 2.)];
        let (cols, _, _) = columns(&points, &both, 100., 100.);
        assert_eq!(cols[0].segments[0].color, chart::hex(TRAFFIC_COLORS[0]));
        assert_eq!(cols[0].segments[1].color, chart::hex(0x338ced));
        assert!(card.channels(vec![first]).legend().is_none());
    }

    #[test]
    fn capsules_stack_up_with_gaps() {
        let channels = vec![TrafficChannel::new("a", "A"), TrafficChannel::new("b", "B")];
        let points = vec![
            TrafficPoint::new("1").value("a", 10.).value("b", 10.),
            TrafficPoint::new("2").value("a", 5.),
        ];
        let (cols, step_x, bar_w) = columns(&points, &channels, 100., 100.);
        assert_eq!((step_x, bar_w), (50., 10.));
        // 100 tall, 6 above and one 3px gap: 91px for the tallest column's 20 visits.
        let scale = 91. / 20.;
        let first = &cols[0].segments;
        assert!((first[0].y - (100. - 10. * scale)).abs() < 1e-4);
        assert!((first[1].y - (100. - 20. * scale - 3.)).abs() < 1e-4);
        assert_eq!(cols[1].x, 70.);
    }

    #[gpui::test]
    fn the_ring_is_at_once_around_the_next_column_where_motion_is_reduced(cx: &mut gpui::TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| crate::focus::Holder {
            draw: Rc::new(|| {
                let points = ["1", "2", "3", "4"].map(|day| TrafficPoint::new(day).value("a", 10.));
                let card = TrafficCard::new("traffic")
                    .channels(vec![TrafficChannel::new("a", "A")])
                    .ranges(vec![TrafficRange::new("day", "Day", points.to_vec())])
                    .reduce_motion(true);
                div().w(px(400.)).child(card).into_any_element()
            }),
            keys: Default::default(),
        });
        let draw = |cx: &mut gpui::VisualTestContext| {
            for _ in 0..3 {
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
            }
        };
        draw(cx);
        let plot = cx.debug_bounds("traffic-plot").expect("drawn");
        // The middle of the first column's place, then of the last one's.
        for along in [0.125, 0.875] {
            let at = gpui::point(plot.left() + plot.size.width * along, plot.center().y);
            cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
            cx.update(|window, _| window.refresh());
            let ring = cx.debug_bounds("traffic-ring").expect("drawn");
            assert!(ring.left() <= at.x && at.x <= ring.right(), "{ring:?} around {at:?}");
        }
    }

    #[gpui::test]
    fn a_long_name_wraps_in_the_legend_within_the_card(cx: &mut gpui::TestAppContext) {
        let mut legend = |name: String| {
            focus::laid_out(cx, ["card", "traffic-legend-0", "traffic-legend-1"], move || {
                let day = TrafficPoint::new("Mon").value("a", 2.).value("b", 1.);
                let card = TrafficCard::new("traffic")
                    .ranges(vec![TrafficRange::new("week", "Week", vec![day.clone(), day])])
                    .channels(vec![
                        TrafficChannel::new("a", name.clone()),
                        TrafficChannel::new("b", "B"),
                    ])
                    .show_legend(true)
                    .animated(false);
                let holder = div().debug_selector(|| "card".into()).w(px(300.));
                holder.child(card).into_any_element()
            })
        };
        let [_, short, beside] = legend("Direct".into());
        assert_eq!(short.size.height, px(18.), "one line");
        assert_eq!((beside.top(), beside.left()), (short.top(), short.right() + px(16.)));
        let [card, long, below] = legend("Direct and all the visits without a source ".repeat(3));
        assert!(
            long.left() >= card.left() && long.right() <= card.right(),
            "{long:?} in {card:?}"
        );
        assert!(long.size.height >= px(54.), "{long:?}");
        assert!(below.top() >= long.bottom(), "{below:?} under {long:?}");
    }
}
