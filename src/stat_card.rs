//! EasyUI's Stat Card (<https://easyui.site/components/stat-card>): [`StatCard`] and [`StatGrid`].
//!
//! # EasyUI との違い
//!
//! - The sparkline is drawn on GPUI's `canvas`; its `pathLength` entrance draws the first part of the line by length.
//! - The number's `tracking-[-0.035em]`: GPUI 0.2.2 has no letter spacing, so it is drawn by `text::TrackedText`, which paints each glyph after the spacing of the characters before it.
//! - The card's `overflow-hidden` clips the sparkline to the card's round corners. GPUI clips to a square, so the area
//!   and the line are cut along the corners' curves (`chart::area_in_rounded_bottom`), and the dots that cross them
//!   are drawn as polygons cut the same way (`chart::circle_in_rounded_box`).
//! - [`StatGrid`] measures its width and picks the number of columns that `repeat(auto-fit, minmax(min(100%, 210px),
//!   1fr))` gives (GPUI's grid has no `auto-fit`).
//! - `role="group"`, the `aria-label`s, the live region and `className` are left out: GPUI 0.2.2 has no accessibility
//!   tree.
//! - `prefers-reduced-motion` is not read: turn the motion off with [`StatCard::animated`].

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    RenderOnce, SharedString, Styled, Window, canvas, div, linear_color_stop, linear_gradient, prelude::*, px,
    relative,
};

use crate::chart::{self, EASE_OUT, P, card_ground, card_shadow, chart_color, key, muted, pct_text};
use crate::focus;
use crate::layout::Measured;
use crate::motion::{self, Easing, Spring, Tween};
use crate::tailwind::TailwindText;
use crate::tailwind::{EMERALD_400, EMERALD_500, EMERALD_600, NEUTRAL_50, NEUTRAL_900, ROSE_400, ROSE_500, ROSE_600};
use crate::text;
use crate::theme::ActiveTheme;
use crate::truncate::TruncatedText;

/// Which way is good news for a [`StatCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum GoodWhen {
    /// Rising is good (revenue, users).
    #[default]
    Up,
    /// Falling is good (churn, latency, costs).
    Down,
}

type Format = Rc<dyn Fn(f64) -> String>;

/// A KPI tile: a number that counts up, the change in a pill, and a sparkline to scrub through.
///
/// ```no_run
/// use egpui::StatCard;
/// # fn view() -> impl gpui::IntoElement {
/// StatCard::new("revenue", "Revenue", 48200.).trend(vec![41000., 43500., 48200.]).previous(41000.)
/// # }
/// ```
#[derive(IntoElement)]
pub struct StatCard {
    id: ElementId,
    label: SharedString,
    value: f64,
    trend: Vec<f64>,
    trend_labels: Option<Vec<SharedString>>,
    previous: Option<f64>,
    delta: Option<f64>,
    good_when: GoodWhen,
    period: SharedString,
    format: Format,
    color: Hsla,
    animated: bool,
}

impl StatCard {
    /// A tile for `label` showing `value`, with no sparkline yet.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            trend: Vec::new(),
            trend_labels: None,
            previous: None,
            delta: None,
            good_when: GoodWhen::default(),
            period: "vs previous period".into(),
            format: Rc::new(chart::full_format),
            color: chart_color(0),
            animated: true,
        }
    }

    /// The sparkline's points, oldest first.
    pub fn trend(mut self, trend: Vec<f64>) -> Self {
        self.trend = trend;
        self
    }

    /// The name of each point, shown while scrubbing (`Oct 12`).
    pub fn trend_labels(mut self, labels: Vec<SharedString>) -> Self {
        self.trend_labels = Some(labels);
        self
    }

    /// The previous period's value: the change is worked out from it.
    pub fn previous(mut self, previous: f64) -> Self {
        self.previous = Some(previous);
        self
    }

    /// The change in percent, given directly.
    pub fn delta(mut self, delta: f64) -> Self {
        self.delta = Some(delta);
        self
    }

    /// Which way is good news.
    pub fn good_when(mut self, good_when: GoodWhen) -> Self {
        self.good_when = good_when;
        self
    }

    /// The line under the number (`vs previous period` by default).
    pub fn period(mut self, period: impl Into<SharedString>) -> Self {
        self.period = period.into();
        self
    }

    /// How the number is written (`1,234.5` by default).
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// The sparkline's color.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }

    /// Whether the number counts up and the line draws itself when first shown (by default they do).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

const H: f32 = 52.;
const PAD_T: f32 = 8.;
const PAD_B: f32 = 6.;
const CURSOR: Spring = Spring::new(600., 44., 0.5);

/// The sparkline's points in a box `width` wide.
fn spark_points(trend: &[f64], width: f32) -> Vec<P> {
    let n = trend.len();
    let min = trend.iter().copied().fold(f64::INFINITY, f64::min);
    let max = trend.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = if n == 0 || max - min == 0. { 1. } else { max - min };
    let step = if n > 1 { width / (n - 1) as f32 } else { 0. };
    trend
        .iter()
        .enumerate()
        .map(|(i, v)| {
            (
                i as f32 * step,
                PAD_T + (1. - ((v - min) / span) as f32) * (H - PAD_T - PAD_B),
            )
        })
        .collect()
}

/// The change in percent, rounded to one decimal: given, or from the previous value, or across the trend.
fn rounded_delta(card: &StatCard) -> f64 {
    let n = card.trend.len();
    let pct = card.delta.unwrap_or_else(|| match card.previous {
        Some(previous) if previous != 0. => (card.value - previous) / previous.abs() * 100.,
        _ if n > 1 && card.trend[0] != 0. => (card.trend[n - 1] - card.trend[0]) / card.trend[0].abs() * 100.,
        _ => 0.,
    });
    chart::js_round(pct * 10.) / 10.
}

/// The number counts up to its first target on a slow tween; once the target changes, it moves on a quick one.
#[derive(Clone, Copy, PartialEq)]
enum Intro {
    NotStarted,
    Running(f32),
    Done,
}

struct StatState {
    active: Option<usize>,
    focus: FocusHandle,
    had_focus: bool,
    intro: Intro,
}

impl RenderOnce for StatCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let anim = self.animated;
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, cx| StatState {
            active: None,
            // `tabIndex={0}`
            focus: cx.focus_handle().tab_stop(true),
            had_focus: false,
            intro: Intro::NotStarted,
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
        let box_bounds = size_state.bounds(cx);
        let width = size_state.width(cx, 220.);
        let n = self.trend.len();
        let active = state.read(cx).active.filter(|a| *a < n);
        let pts = spark_points(&self.trend, width);
        let rounded = rounded_delta(&self);
        let good = (rounded != 0.).then_some(match self.good_when {
            GoodWhen::Down => rounded < 0.,
            _ => rounded > 0.,
        });

        // The number: counts up on the first frame, then follows the scrubber.
        let target = active.map_or(self.value, |a| self.trend[a]) as f32;
        let in_intro = state.update(cx, |s, _| {
            s.intro = match s.intro {
                Intro::NotStarted if anim => Intro::Running(target),
                Intro::Running(first) if first == target => Intro::Running(target),
                _ => Intro::Done,
            };
            s.intro != Intro::Done
        });
        let shown = motion::animate_from(
            window,
            cx,
            key(&id, "number"),
            if anim { 0. } else { target },
            target,
            Tween::new(if in_intro { 1.1 } else { 0.22 }, EASE_OUT),
        );

        let pill = {
            let (ground, color) = match good {
                None => (
                    if theme.is_dark() {
                        chart::white(0.06)
                    } else {
                        chart::black(0.05)
                    },
                    muted(),
                ),
                Some(true) => (
                    chart::hex(EMERALD_500).opacity(0.1),
                    chart::pick(&theme, EMERALD_600, EMERALD_400),
                ),
                Some(false) => (
                    chart::hex(ROSE_500).opacity(0.1),
                    chart::pick(&theme, ROSE_600, ROSE_400),
                ),
            };
            let down = rounded < 0.;
            div()
                .tw_tabular_nums()
                .flex()
                .flex_none()
                .items_center()
                .gap_1()
                .rounded_full()
                .px_2()
                .py_0p5()
                .bg(ground)
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .children((rounded != 0.).then(|| {
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            // `M5 1.5 9 7.5H1Z` of a 10×10 box drawn at 8px, turned over for a fall.
                            let flip = |y: f32| if down { 8. - y } else { y };
                            let points = [(4., flip(1.2)), (7.2, flip(6.)), (0.8, flip(6.))];
                            chart::fill_polygon(window, bounds.origin, &points, color);
                        },
                    )
                    .size_2()
                }))
                .child(pct_text(rounded.abs()))
        };

        let sub = match active {
            None => self.period.clone(),
            Some(a) => self
                .trend_labels
                .as_ref()
                .and_then(|labels| labels.get(a).cloned())
                .unwrap_or_else(|| format!("Point {}", a + 1).into()),
        };

        // The sparkline's motion.
        let t = chart::elapsed(window, cx, key(&id, "clock"));
        let (area_opacity, line_length) = if anim {
            let area = ((t - 0.5) / 0.8).clamp(0., 1.);
            let line = ((t - 0.15) / 1.1).clamp(0., 1.);
            if area < 1. || line < 1. {
                window.request_animation_frame();
            }
            (Easing::EASE_IN_OUT.apply(area), EASE_OUT.apply(line))
        } else {
            (1., 1.)
        };
        let pulse = anim.then(|| {
            window.request_animation_frame();
            let p = Easing::EASE_OUT.apply((t % 1.8) / 1.8);
            (motion::lerp(3.5, 3.5 * 2.8, p), motion::lerp(0.4, 0., p))
        });
        let latest_opacity = motion::animate(
            window,
            cx,
            key(&id, "latest-o"),
            if active.is_none() { 1. } else { 0. },
            Tween::css(0.15),
        );
        let scrub_opacity = motion::animate(
            window,
            cx,
            key(&id, "scrub-o"),
            if active.is_none() { 0. } else { 1. },
            Tween::ease_in_out(0.12),
        );
        let cursor = active.and_then(|a| pts.get(a).copied());
        let cur_x = chart::follow(window, cx, key(&id, "cur-x"), cursor.map(|p| p.0), CURSOR);
        let cur_y = chart::follow(window, cx, key(&id, "cur-y"), cursor.map(|p| p.1), CURSOR);

        let color = self.color;
        let ring = card_ground(&theme);
        let dash = if theme.is_dark() {
            chart::white(0.2)
        } else {
            chart::black(0.15)
        };
        let radius = f32::from(theme.rounded_2xl());
        let spark = (n > 1 && measured).then(|| {
            let pts = pts.clone();
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let origin = bounds.origin;
                    let w = f32::from(bounds.size.width);
                    let line = chart::flatten(pts[0], &chart::monotone(&pts));
                    // The sparkline runs into the card's rounded bottom corners, which clip it (`overflow-hidden`).
                    let area = chart::area_in_rounded_bottom(&line, w, H, radius);
                    chart::fill_polygon(
                        window,
                        origin,
                        &area,
                        linear_gradient(
                            180.,
                            linear_color_stop(color.opacity(0.28 * area_opacity), 0.),
                            linear_color_stop(color.opacity(0.), 1.),
                        ),
                    );
                    if line_length > 0. {
                        let drawn = crate::svg_path::partial(&line, line_length);
                        for part in chart::line_in_rounded_bottom(&drawn, w, H, radius) {
                            chart::stroke_line(window, origin, &part, 2., color);
                        }
                    }
                    let last = pts[n - 1];
                    let card = (w, H, radius);
                    if let Some((r, opacity)) = pulse {
                        let pulse = color.opacity(opacity * latest_opacity);
                        chart::circle_in_rounded_box(window, origin, last, r, pulse, None, card);
                    }
                    chart::circle_in_rounded_box(window, origin, last, 3.5, color.opacity(latest_opacity), None, card);
                    if scrub_opacity > 0. {
                        chart::dashed_line(
                            window,
                            origin,
                            (cur_x, 0.),
                            (cur_x, chart::rounded_bottom(cur_x, w, H, radius)),
                            1.,
                            &[2., 3.],
                            dash.opacity(scrub_opacity),
                        );
                        chart::circle_in_rounded_box(
                            window,
                            origin,
                            (cur_x, cur_y),
                            4.5,
                            color.opacity(scrub_opacity),
                            Some((2., ring.opacity(scrub_opacity))),
                            card,
                        );
                    }
                },
            )
            .size_full()
        });

        let step_x = if n > 1 { width / (n - 1) as f32 } else { 0. };
        let pick = move |x: gpui::Pixels| -> Option<usize> {
            let bounds = box_bounds?;
            if n < 2 {
                return None;
            }
            let local = f32::from(x - bounds.origin.x);
            Some(chart::js_round((local / step_x) as f64).clamp(0., n as f64 - 1.) as usize)
        };
        let set = |state: &gpui::Entity<StatState>, next: Option<usize>, cx: &mut App| {
            state.update(cx, |s, cx| {
                if s.active != next {
                    s.active = next;
                    cx.notify();
                }
            })
        };
        let focus = state.read(cx).focus.clone();
        let (move_state, down_state, hover_state, out_state, key_state) = (
            state.clone(),
            state.clone(),
            state.clone(),
            state.clone(),
            state.clone(),
        );
        let value_color = chart::pick(&theme, NEUTRAL_900, NEUTRAL_50);
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let key_focus = focus.clone();
        let card = div()
            .id(key(&id, "card"))
            .relative()
            .min_w_0()
            .overflow_hidden()
            .rounded(theme.rounded_2xl())
            .bg(card_ground(&theme))
            .pt_4()
            .text_color(chart::body(&theme))
            .line_height(relative(1.5))
            .shadow(card_shadow(18., 36., -28., 0.2))
            .track_focus(&focus)
            .on_mouse_move(move |event, _, cx| set(&move_state, pick(event.position.x), cx))
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                set(&down_state, pick(event.position.x), cx);
            })
            .on_hover(move |hovered, _, cx| {
                if !hovered {
                    set(&hover_state, None, cx);
                }
            })
            .on_mouse_down_out(move |_, _, cx| set(&out_state, None, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                chart::key_pressed(event, &key_focus, window, cx);
                if n == 0 {
                    return;
                }
                let last = n as i64 - 1;
                let handled = key_state.update(cx, |s, cx| {
                    s.active = match event.keystroke.key.as_str() {
                        "right" => Some((s.active.map_or(last - 1, |a| a as i64) + 1).clamp(0, last) as usize),
                        "left" => Some((s.active.map_or(last + 1, |a| a as i64) - 1).clamp(0, last) as usize),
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
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .px_4()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.5))
                            .text_color(muted())
                            .child(TruncatedText::new(self.label.clone())),
                    )
                    .child(pill),
            )
            .child(
                div()
                    .tw_tabular_nums()
                    .mt_1p5()
                    .px_4()
                    .text_size(px(30.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(relative(1.))
                    .text_color(value_color)
                    // `tracking-[-0.035em]`
                    .child(text::tracked(&(self.format)(shown as f64), 30., -0.035)),
            )
            .child(
                div()
                    .mt_1p5()
                    .px_4()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(muted())
                    .child(TruncatedText::new(sub)),
            )
            .child(
                div()
                    .relative()
                    .mt_3()
                    .h(px(H))
                    .child(size_state.probe())
                    .children(spark),
            );
        // The card clips what is inside it (`overflow-hidden`), so its outline is drawn next to it. Its inline
        // `boxShadow` takes the place of `ring` and of `focus`'s `focus-visible:ring-2`: only the page's outline shows.
        div().relative().min_w_0().child(card).children(chart::focus_outlines(
            focus_visible,
            theme.rounded_2xl(),
            None,
            1.,
            &theme,
        ))
    }
}

/// `StatGrid`: [`StatCard`]s in as many columns of at least 210px as fit.
#[derive(IntoElement)]
pub struct StatGrid {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl StatGrid {
    /// An empty grid.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for StatGrid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// The columns of `repeat(auto-fit, minmax(min(100%, min_width), 1fr))` for `count` items in `width`.
fn auto_fit_columns(width: f32, min_width: f32, gap: f32, count: usize) -> usize {
    let fit = ((width + gap) / (min_width.min(width) + gap)).floor().max(1.) as usize;
    fit.min(count.max(1))
}

impl RenderOnce for StatGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size_state = Measured::new(window, cx, key(&self.id, "size"));
        let width = size_state.width(cx, 0.);
        let cols = auto_fit_columns(width, 210., 16., self.children.len());
        div()
            .relative()
            .w_full()
            .grid()
            .grid_cols(cols as u16)
            .gap_4()
            .child(size_state.probe())
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_fit_as_auto_fit_does() {
        assert_eq!(auto_fit_columns(1024., 210., 16., 4), 4);
        assert_eq!(auto_fit_columns(700., 210., 16., 4), 3);
        assert_eq!(auto_fit_columns(400., 210., 16., 4), 1);
        assert_eq!(auto_fit_columns(150., 210., 16., 4), 1);
    }

    #[test]
    fn deltas_come_from_the_previous_value_first() {
        let card = StatCard::new("t", "T", 110.).previous(100.).trend(vec![50., 110.]);
        assert_eq!(rounded_delta(&card), 10.);
        let card = StatCard::new("t", "T", 110.).trend(vec![50., 110.]);
        assert_eq!(rounded_delta(&card), 120.);
        let pts = spark_points(&[1., 3., 2.], 100.);
        assert_eq!(pts[0], (0., H - PAD_B));
        assert_eq!(pts[1], (50., PAD_T));
    }
}
