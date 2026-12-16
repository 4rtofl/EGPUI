//! EasyUI's Bar Chart (<https://easyui.site/components/bar-chart>).
//!
//! # EasyUI との違い
//!
//! - The SVG is drawn on GPUI's `canvas`: the bars are paths of the same shape (a rounded top made of two quadratic
//!   curves), and the axis labels are text painted at the same places.
//! - The table for screen readers, `role="img"`, `ariaLabel` and the legend's `aria-pressed` are left out: EGPUI
//!   fills no accessibility tree. `className` is left out too.
//! - The bars change from their entrance tween to springs at 1.2s, or when the last bar has grown in if that is
//!   later.
//! - `prefers-reduced-motion` is not read: turn the motion off with [`BarChart::animated`].

use std::{rc::Rc, time::Instant};

use gpui::{
    App, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, ParentElement, PathBuilder, RenderOnce,
    SharedString, Styled, Window, canvas, div, point, prelude::*, px, relative,
};

use crate::chart::{
    self, Anchor, Baseline, Dot, EASE_OUT, TextStyle, Tooltip, chart_color, chart_spring, key, key_at, muted, strong,
};
use crate::focus;
use crate::layout::Measured;
use crate::motion::Spring;
use crate::motion::{self, Transition, Tween};
use crate::tailwind::NEUTRAL_400;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

/// A series of a [`BarChart`]: the key of its values in each [`BarDatum`], its name, and its color (the chart's
/// palette by default).
#[derive(Clone, Debug)]
pub struct BarSeries {
    key: SharedString,
    label: SharedString,
    color: Option<Hsla>,
}

impl BarSeries {
    /// The series of the values under `key`, named `label`.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: None,
        }
    }

    /// The color of its bars.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// A category of a [`BarChart`]: its label and a value for each series.
#[derive(Clone, Debug)]
pub struct BarDatum {
    label: SharedString,
    values: Vec<(SharedString, f64)>,
}

impl BarDatum {
    /// A category named `label`, with no values yet.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            values: Vec::new(),
        }
    }

    /// The value of the series `key`.
    pub fn value(mut self, key: impl Into<SharedString>, value: f64) -> Self {
        self.values.push((key.into(), value));
        self
    }

    /// The value of `key`: 0 when missing, not finite or below 0.
    fn get(&self, key: &str) -> f64 {
        self.values
            .iter()
            .find(|(k, _)| k.as_ref() == key)
            .map_or(0., |(_, v)| if v.is_finite() { v.max(0.) } else { 0. })
    }
}

/// How a [`BarChart`] places the bars of a category.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BarChartVariant {
    /// Side by side.
    #[default]
    Grouped,
    /// On top of each other.
    Stacked,
}

type Format = Rc<dyn Fn(f64) -> String>;

/// A bar chart of a few series over categories, grouped or stacked; changing the layout morphs the bars. Hovering a
/// category shows its values; clicking a series in the legend hides it.
///
/// ```no_run
/// use egpui::{BarChart, BarDatum, BarSeries};
/// # fn view() -> impl gpui::IntoElement {
/// BarChart::new("requests")
///     .data(vec![
///         BarDatum::new("Jan").value("web", 2400.).value("mobile", 1700.),
///         BarDatum::new("Feb").value("web", 2800.).value("mobile", 1950.),
///     ])
///     .series(vec![BarSeries::new("web", "Web"), BarSeries::new("mobile", "Mobile")])
/// # }
/// ```
#[derive(IntoElement)]
pub struct BarChart {
    id: ElementId,
    data: Vec<BarDatum>,
    series: Vec<BarSeries>,
    variant: BarChartVariant,
    height: f32,
    format_value: Format,
    format_tick: Format,
    show_legend: bool,
    animated: bool,
}

impl BarChart {
    /// A grouped chart 260px high, with no data yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            data: Vec::new(),
            series: Vec::new(),
            variant: BarChartVariant::default(),
            height: 260.,
            format_value: Rc::new(chart::full_format),
            format_tick: Rc::new(chart::compact_format),
            show_legend: true,
            animated: true,
        }
    }

    /// The categories, in order.
    pub fn data(mut self, data: Vec<BarDatum>) -> Self {
        self.data = data;
        self
    }

    /// The series, in order.
    pub fn series(mut self, series: Vec<BarSeries>) -> Self {
        self.series = series;
        self
    }

    /// Side by side or stacked.
    pub fn variant(mut self, variant: BarChartVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The height of the chart, without the legend.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// How the tooltip writes a value (`1,234.5` by default).
    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_value = Rc::new(format);
        self
    }

    /// How the y axis writes a value (`1.2K` by default).
    pub fn format_tick(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_tick = Rc::new(format);
        self
    }

    /// Whether to show the legend when there is more than one series (by default it is shown).
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Whether the bars grow in when first shown and spring when they change (by default they do).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

struct BarState {
    hidden: Vec<SharedString>,
    active: Option<usize>,
    mounted: Instant,
    focus: FocusHandle,
    had_focus: bool,
}

/// A bar's shape: `barPath`'s rectangle with a rounded top, as the numbers its path is made of.
#[derive(Clone, Copy)]
struct BarShape {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
}

impl BarShape {
    fn new(x: f32, y: f32, w: f32, h: f32, r: f32) -> Self {
        let r = r.min(w / 2.).min(h).max(0.);
        Self { x, y, w, h, r }
    }
}

struct PaintedBar {
    shape: BarShape,
    color: Hsla,
    opacity: f32,
}

struct Scene {
    width: f32,
    height: f32,
    left: f32,
    right: f32,
    top: f32,
    ih: f32,
    ticks: Vec<(f32, String, f32)>,
    band: (f32, f32, f32),
    bars: Vec<PaintedBar>,
    labels: Vec<(f32, SharedString, bool)>,
    dark: bool,
}

const GAP_IN: f32 = 3.;

impl RenderOnce for BarChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, cx| BarState {
            hidden: Vec::new(),
            active: None,
            mounted: Instant::now(),
            // `tabIndex={0}`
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
        let size = Measured::new(window, cx, key(&id, "size"));
        let n = self.data.len();
        if n == 0 {
            return chart::no_data();
        }
        let measured = size.is_measured(cx);
        let width = size.width(cx, 640.);
        let height = self.height;
        let anim = self.animated;
        let (hidden, active, mounted, focus) = {
            let s = state.read(cx);
            (
                s.hidden.clone(),
                s.active.filter(|a| *a < n),
                s.mounted,
                s.focus.clone(),
            )
        };

        let colors: Vec<Hsla> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| s.color.unwrap_or_else(|| chart_color(i)))
            .collect();
        let visible: Vec<usize> = (0..self.series.len())
            .filter(|i| !hidden.contains(&self.series[*i].key))
            .collect();
        let stacked = self.variant == BarChartVariant::Stacked;
        let val = |d: &BarDatum, s: usize| d.get(&self.series[s].key);
        let group_value = |d: &BarDatum| {
            if stacked {
                visible.iter().map(|s| val(d, *s)).sum::<f64>()
            } else {
                visible.iter().map(|s| val(d, *s)).fold(0., f64::max)
            }
        };
        let max_v = self.data.iter().map(group_value).fold(1e-9, f64::max);
        let step = chart::nice_step(max_v / 4.);
        let y_max = step * 4.;
        let tick_text: Vec<String> = (0..5).map(|i| (self.format_tick)(i as f64 * step)).collect();

        let left = (tick_text.iter().map(|s| s.chars().count()).max().unwrap_or(0) as f32 * 6.4).ceil() + 10.;
        let (top, right, bottom) = (8., 6., 26.);
        let iw = (width - left - right).max(10.);
        let ih = height - top - bottom;
        let base = top + ih;
        let y = |v: f64| base - (v / y_max) as f32 * ih;
        let step_x = iw / n.max(1) as f32;
        let k = visible.len().max(1) as f32;
        let bar_w = if stacked {
            (step_x * 0.62).clamp(4., 46.)
        } else {
            ((step_x * 0.74 - GAP_IN * (k - 1.)) / k).clamp(3., 34.)
        };
        let group_w = if stacked { bar_w } else { bar_w * k + GAP_IN * (k - 1.) };
        let longest = self
            .data
            .iter()
            .map(|d| d.label.chars().count())
            .max()
            .unwrap_or(1)
            .max(1);
        let label_every = ((longest as f32 * 6.4 + 14.) / step_x).ceil().max(1.) as usize;

        // The entrance ends at 1.2s, or when its last bar has grown in.
        let entrance = 0.8 + (n as f32 - 1.) * 0.04 + (self.series.len() as f32 - 1.).max(0.) * 0.025;
        let entered = !anim || mounted.elapsed().as_secs_f32() >= entrance.max(1.2);
        let transition = |i: usize, si: usize| -> Transition {
            if entered {
                chart_spring().into()
            } else {
                Transition::from(Tween::new(0.8, EASE_OUT)).delay(i as f32 * 0.04 + si as f32 * 0.025)
            }
        };

        let mut bars = Vec::new();
        let mut labels = Vec::new();
        let mut ticks = Vec::new();
        if measured {
            for (i, d) in self.data.iter().enumerate() {
                let centre = left + step_x * i as f32 + step_x / 2.;
                let top_series = visible.iter().rev().find(|s| val(d, **s) > 0.).copied();
                let group_opacity = motion::animate(
                    window,
                    cx,
                    key_at(&id, "group", i),
                    if active.is_none() || active == Some(i) {
                        1.
                    } else {
                        0.38
                    },
                    Tween::css(0.2),
                );
                let mut cum = 0.;
                for (si, _) in self.series.iter().enumerate() {
                    let vi = visible.iter().position(|v| *v == si);
                    let v = val(d, si);
                    let (target, opacity) = match vi {
                        None => (BarShape::new(centre, base, 0., 0., 0.), 0.),
                        Some(_) if stacked => {
                            let y1 = y(cum + v);
                            let y0 = y(cum);
                            let h = (y0 - y1 - if cum > 0. && v > 0. { 1.5 } else { 0. }).max(0.);
                            cum += v;
                            let r = if top_series == Some(si) {
                                (bar_w / 2.).min(6.)
                            } else {
                                0.
                            };
                            (BarShape::new(centre - bar_w / 2., y1, bar_w, h, r), 1.)
                        }
                        Some(vi) => {
                            let bx = centre - group_w / 2. + vi as f32 * (bar_w + GAP_IN);
                            let h = (v / y_max) as f32 * ih;
                            (BarShape::new(bx, base - h, bar_w, h, (bar_w / 2.).min(6.)), 1.)
                        }
                    };
                    let start = BarShape::new(centre - bar_w / 2., base, bar_w, 0., 0.);
                    let t = transition(i, si);
                    let mut value = |name: &str, from: f32, to: f32| {
                        let k = key(&id, format!("bar-{i}-{si}-{name}"));
                        if anim {
                            motion::animate_from(window, cx, k, from, to, t)
                        } else {
                            motion::animate(window, cx, k, to, t)
                        }
                    };
                    let shape = BarShape {
                        x: value("x", start.x, target.x),
                        y: value("y", start.y, target.y),
                        w: value("w", start.w, target.w),
                        h: value("h", start.h, target.h),
                        r: value("r", start.r, target.r),
                    };
                    let opacity = value("o", 0., opacity);
                    bars.push(PaintedBar {
                        shape,
                        color: colors[si],
                        opacity: opacity.clamp(0., 1.) * group_opacity,
                    });
                }
                if i % label_every == 0 {
                    labels.push((centre, d.label.clone(), active == Some(i)));
                }
            }
            for (t, text) in tick_text.iter().enumerate() {
                let gy = base - (t as f32 / 4.) * ih;
                let k = key(&id, format!("tick-{t}-{text}"));
                let opacity = if anim {
                    motion::animate_from(window, cx, k, 0., 1., Tween::ease_in_out(0.25))
                } else {
                    1.
                };
                ticks.push((gy, text.clone(), opacity));
            }
        }
        let band_x = motion::animate(
            window,
            cx,
            key(&id, "band-x"),
            left + step_x * active.unwrap_or(0) as f32,
            Spring::from_duration(0.3, 0.1),
        );
        let band_opacity = motion::animate(
            window,
            cx,
            key(&id, "band-o"),
            if active.is_some() { 1. } else { 0. },
            Tween::ease_in_out(0.15),
        );

        let scene = Rc::new(Scene {
            width,
            height,
            left,
            right,
            top,

            ih,
            ticks,
            band: (band_x, step_x, band_opacity),
            bars,
            labels,
            dark: theme.is_dark(),
        });

        let tooltip_anchor = active.map(|a| (left + step_x * (a as f32 + 0.5), y(group_value(&self.data[a]))));
        let tooltip = Tooltip::new(key(&id, "tooltip"), tooltip_anchor, width).children(active.map(|a| {
            let d = &self.data[a];
            let rows = visible.iter().map(|s| {
                let series = &self.series[*s];
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_color(muted())
                            .child(Dot::new(colors[*s]))
                            .child(series.label.clone()),
                    )
                    .child(
                        div()
                            .text_color(strong(&theme))
                            .tw_tabular_nums()
                            .child((self.format_value)(val(d, *s))),
                    )
            });
            let total = (stacked && visible.len() > 1).then(|| {
                div()
                    .mt_1p5()
                    .pt_1p5()
                    .border_t_1()
                    .border_color(if theme.is_dark() {
                        chart::white(0.08)
                    } else {
                        chart::black(0.06)
                    })
                    .flex()
                    .justify_between()
                    .gap_4()
                    .child(div().text_color(muted()).child("Total"))
                    .child(
                        div()
                            .text_color(strong(&theme))
                            .tw_tabular_nums()
                            .child((self.format_value)(visible.iter().map(|s| val(d, *s)).sum())),
                    )
            });
            div()
                .child(
                    div()
                        .mb_1p5()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(strong(&theme))
                        .child(d.label.clone()),
                )
                .child(div().flex().flex_col().gap_1().children(rows))
                .children(total)
        }));

        let plot = {
            let scene = scene.clone();
            let state = state.clone();
            canvas(
                move |bounds, window, _| {
                    let plot = gpui::Bounds::new(
                        point(bounds.origin.x + px(left), bounds.origin.y + px(top)),
                        gpui::size(px(iw), px(ih)),
                    );
                    window.insert_hitbox(plot, gpui::HitboxBehavior::Normal)
                },
                move |bounds, hitbox, window, cx| {
                    paint(&scene, bounds.origin, window, cx);
                    let pick = move |x: f32| ((x - left) / step_x).floor().clamp(0., n as f32 - 1.) as usize;
                    let move_state = state.clone();
                    chart::on_pointer_move(window, &hitbox, bounds, move |local, _, _, cx| {
                        let next = local.map(|(x, _)| pick(x));
                        move_state.update(cx, |s, cx| {
                            if s.active != next {
                                s.active = next;
                                cx.notify();
                            }
                        });
                    });
                    let down_state = state.clone();
                    chart::on_pointer_down(window, &hitbox, bounds, move |local, _, _, cx| {
                        let next = local.map(|(x, _)| pick(x));
                        down_state.update(cx, |s, cx| {
                            if s.active != next {
                                s.active = next;
                                cx.notify();
                            }
                        });
                    });
                },
            )
            .size_full()
        };

        let legend = (self.show_legend && self.series.len() > 1).then(|| {
            let visible_count = visible.len();
            div()
                .mt_3()
                .flex()
                .flex_wrap()
                .gap_x_1()
                .gap_y_0p5()
                .children(self.series.iter().enumerate().map(|(i, series)| {
                    let on = !hidden.contains(&series.key);
                    let opacity = motion::animate(
                        window,
                        cx,
                        key_at(&id, "chip", i),
                        if on { 1. } else { 0.6 },
                        Tween::tailwind(0.15),
                    );
                    let series_key = series.key.clone();
                    let state = state.clone();
                    // A `<button>` with `focus` of `chart-primitives`.
                    let chip_focus = window
                        .use_keyed_state(key_at(&id, "legend-focus", i), cx, |_, cx| {
                            cx.focus_handle().tab_stop(true)
                        })
                        .read(cx)
                        .clone();
                    let chip_visible = focus::is_focus_visible(&chip_focus, window, cx);
                    let mut chip = div()
                        .id(key_at(&id, "legend", i))
                        .relative()
                        .track_focus(&chip_focus)
                        .flex()
                        .h_8()
                        .items_center()
                        .gap_2()
                        .rounded_full()
                        .px_3()
                        .text_size(px(12.))
                        .cursor_pointer()
                        .opacity(opacity)
                        .text_color(if on {
                            chart::body(&theme)
                        } else {
                            chart::hex(NEUTRAL_400)
                        })
                        .hover(|s| s.bg(chart::hover_ground(&theme)))
                        .child(Dot::new(if on { colors[i] } else { chart::hex(NEUTRAL_400) }));
                    chip = if on {
                        chip.child(series.label.clone())
                    } else {
                        chip.child(div().line_through().child(series.label.clone()))
                    };
                    chip.children(chart::focus_outlines(
                        chip_visible,
                        px(9999.),
                        Some(chart::button_ring(&theme)),
                        1.,
                        &theme,
                    ))
                    .on_click(move |_, _, cx| {
                        state.update(cx, |s, cx| {
                            if let Some(index) = s.hidden.iter().position(|k| *k == series_key) {
                                s.hidden.remove(index);
                            } else if visible_count > 1 {
                                s.hidden.push(series_key.clone());
                            }
                            cx.notify();
                        })
                    })
                }))
        });

        let key_state = state.clone();
        let key_focus = focus.clone();
        let plot_visible = focus::is_focus_visible(&focus, window, cx);
        div()
            .w_full()
            .line_height(relative(1.5))
            .child(
                div()
                    .id(key(&id, "plot"))
                    .relative()
                    .h(px(height))
                    .track_focus(&focus)
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        chart::key_pressed(event, &key_focus, window, cx);
                        if focus::modified_move(&event.keystroke) {
                            return;
                        }
                        let last = n - 1;
                        let next = |a: Option<usize>| -> Option<Option<usize>> {
                            match event.keystroke.key.as_str() {
                                "right" => Some(Some(a.map_or(0, |a| (a + 1).min(last)))),
                                "left" => Some(Some(a.map_or(last, |a| a.saturating_sub(1)))),
                                "home" => Some(Some(0)),
                                "end" => Some(Some(last)),
                                "escape" => Some(None),
                                _ => None,
                            }
                        };
                        let handled = key_state.update(cx, |s, cx| {
                            let active = next(s.active)?;
                            s.active = active;
                            cx.notify();
                            Some(())
                        });
                        if handled.is_some() {
                            cx.stop_propagation();
                        }
                    })
                    .child(size.probe())
                    .child(plot)
                    .child(tooltip)
                    .children(chart::focus_outlines(
                        plot_visible,
                        theme.rounded_lg(),
                        Some(chart::plot_ring(&theme)),
                        1.,
                        &theme,
                    )),
            )
            .children(legend)
            .into_any_element()
    }
}

fn paint(scene: &Scene, origin: gpui::Point<gpui::Pixels>, window: &mut Window, cx: &mut App) {
    let dark = scene.dark;
    for (t, (gy, text, opacity)) in scene.ticks.iter().enumerate() {
        let line = match (t == 0, dark) {
            (true, true) => chart::white(0.15),
            (true, false) => chart::black(0.15),
            (false, true) => chart::white(0.07),
            (false, false) => chart::black(0.06),
        };
        chart::rect(
            window,
            origin,
            scene.left,
            gy - 0.5,
            scene.width - scene.right - scene.left,
            1.,
            0.,
            line,
        );
        let style = TextStyle::new(cx, 11., muted().opacity(*opacity)).tabular();
        chart::text(
            window,
            cx,
            origin,
            (scene.left - 8., *gy),
            text,
            Anchor::End,
            Baseline::Middle,
            &style,
        );
    }

    let (band_x, band_w, band_opacity) = scene.band;
    if band_opacity > 0. {
        let ground = if dark { chart::white(0.05) } else { chart::black(0.04) };
        chart::rect(
            window,
            origin,
            band_x,
            scene.top,
            band_w,
            scene.ih,
            8.,
            ground.opacity(band_opacity),
        );
    }

    for bar in &scene.bars {
        let BarShape { x, y, w, h, r } = bar.shape;
        if w <= 0.01 || h <= 0.01 || bar.opacity <= 0. {
            continue;
        }
        let p = |px_: f32, py: f32| point(origin.x + px(px_), origin.y + px(py));
        let mut path = PathBuilder::fill();
        path.move_to(p(x, y + h));
        path.line_to(p(x, y + r));
        path.curve_to(p(x + r, y), p(x, y));
        path.line_to(p(x + w - r, y));
        path.curve_to(p(x + w, y + r), p(x + w, y));
        path.line_to(p(x + w, y + h));
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, bar.color.opacity(bar.opacity));
        }
    }

    let theme = cx.theme().clone();
    for (x, label, on) in &scene.labels {
        let color = if *on { strong(&theme) } else { muted() };
        let style = TextStyle::new(cx, 11., color);
        chart::text(
            window,
            cx,
            origin,
            (*x, scene.height - 8.),
            label,
            Anchor::Middle,
            Baseline::Alphabetic,
            &style,
        );
    }
}
