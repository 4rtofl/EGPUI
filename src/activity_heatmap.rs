//! EasyUI's Activity Heatmap (<https://easyui.site/components/activity-heatmap>).
//!
//! # EasyUI との違い
//!
//! - The SVG cells are drawn on GPUI's `canvas`. Their CSS entrance (`cj-cell`: scale from 0.4 and fade in) is
//!   computed each frame from the time the heatmap was first drawn; cells added later by a wider layout appear
//!   without it.
//! - Dates are `YYYY-MM-DD` strings (a JavaScript `Date` has no counterpart). Without `end_date` and data, the last
//!   day is today in UTC, where EasyUI takes the local date.
//! - `role="img"`, `ariaLabel`, the live region for screen readers and `className` are left out: GPUI 0.2.2 has no
//!   accessibility tree.
//! - `prefers-reduced-motion` is not read: turn the motion off with [`ActivityHeatmap::animated`].

use std::{collections::HashMap, rc::Rc};

use gpui::{
    App, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, ParentElement, RenderOnce, SharedString,
    Styled, Window, canvas, div, point, prelude::*, px, relative,
};

use crate::chart::{self, Anchor, Baseline, EASE_OUT, TextStyle, Tooltip, key, muted, strong, tabular};
use crate::focus;
use crate::motion;
use crate::motion::Tween;
use crate::tailwind::{NEUTRAL_900, WHITE};
use crate::theme::ActiveTheme;

/// A day's value in an [`ActivityHeatmap`] calendar.
#[derive(Clone, Debug)]
pub struct HeatDay {
    date: SharedString,
    value: f64,
}

impl HeatDay {
    /// The value of the day `date` (`YYYY-MM-DD`).
    pub fn new(date: impl Into<SharedString>, value: f64) -> Self {
        Self {
            date: date.into(),
            value,
        }
    }
}

/// What an [`ActivityHeatmap`] shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum HeatmapMode {
    /// One cell per day, a column per week.
    #[default]
    Calendar,
    /// A weekday × hour grid.
    Hours,
}

/// The first day of the calendar's weeks: the same type as the calendar's.
pub use crate::calendar::WeekStart;

/// A grid of cells shaded by value: a calendar of days, or a week of hours. Narrow screens show fewer weeks; hovering
/// a cell shows its value.
///
/// ```no_run
/// use egpui::{ActivityHeatmap, HeatDay};
/// # fn view() -> impl gpui::IntoElement {
/// ActivityHeatmap::new("activity").data(vec![HeatDay::new("2026-10-21", 4.), HeatDay::new("2026-10-20", 9.)])
/// # }
/// ```
#[derive(IntoElement)]
pub struct ActivityHeatmap {
    id: ElementId,
    mode: HeatmapMode,
    data: Vec<HeatDay>,
    matrix: Vec<Vec<f64>>,
    row_labels: Vec<SharedString>,
    weeks: usize,
    end_date: Option<SharedString>,
    week_start: WeekStart,
    color: Hsla,
    unit: SharedString,
    min_cell: f32,
    animated: bool,
}

impl ActivityHeatmap {
    /// A calendar of the last 53 weeks in emerald, with no data yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            mode: HeatmapMode::default(),
            data: Vec::new(),
            matrix: Vec::new(),
            row_labels: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
                .into_iter()
                .map(SharedString::from)
                .collect(),
            weeks: 53,
            end_date: None,
            week_start: WeekStart::default(),
            color: chart::hex(0x34d399),
            unit: "contributions".into(),
            min_cell: 11.,
            animated: true,
        }
    }

    /// A calendar of days, or a weekday × hour grid.
    pub fn mode(mut self, mode: HeatmapMode) -> Self {
        self.mode = mode;
        self
    }

    /// The days of the calendar (values of the same day add up).
    pub fn data(mut self, data: Vec<HeatDay>) -> Self {
        self.data = data;
        self
    }

    /// The grid of the hours mode: 7 rows of 24 hours.
    pub fn matrix(mut self, matrix: Vec<Vec<f64>>) -> Self {
        self.matrix = matrix;
        self
    }

    /// The names of the hours mode's rows (`Mon` to `Sun` by default).
    pub fn row_labels(mut self, labels: Vec<SharedString>) -> Self {
        self.row_labels = labels;
        self
    }

    /// The most weeks to show (53 by default); narrow screens show fewer.
    pub fn weeks(mut self, weeks: usize) -> Self {
        self.weeks = weeks.max(1);
        self
    }

    /// The last day shown, `YYYY-MM-DD` (by default the latest day in the data).
    pub fn end_date(mut self, date: impl Into<SharedString>) -> Self {
        self.end_date = Some(date.into());
        self
    }

    /// The first day of each column.
    pub fn week_start(mut self, week_start: WeekStart) -> Self {
        self.week_start = week_start;
        self
    }

    /// The color of the busiest cells.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }

    /// The plural noun of the tooltip and the summary (`contributions` by default).
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The smallest cell, in px, before weeks are dropped (11 by default).
    pub fn min_cell(mut self, min_cell: f32) -> Self {
        self.min_cell = min_cell;
        self
    }

    /// Whether the cells pop in when first shown (by default they do).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

const LEVEL_MIX: [f32; 5] = [0., 28., 52., 76., 100.];
const TOP: f32 = 18.;

#[derive(Clone)]
struct HeatCell {
    c: usize,
    r: usize,
    v: f64,
    title: String,
}

struct Model {
    cells: Vec<HeatCell>,
    thresholds: [f64; 3],
    total: f64,
    best: Option<usize>,
    first: i64,
}

impl Model {
    fn level(&self, v: f64) -> usize {
        let [t1, t2, t3] = self.thresholds;
        if v <= 0. {
            0
        } else if v <= t1 {
            1
        } else if v <= t2 {
            2
        } else if v <= t3 {
            3
        } else {
            4
        }
    }

    fn find(&self, c: usize, r: usize) -> Option<&HeatCell> {
        self.cells.iter().find(|cell| cell.c == c && cell.r == r)
    }
}

/// `dayFmt`: `Wed, Oct 21, 2026`.
fn day_title(day: i64) -> String {
    let (year, month, d) = chart::civil_from_days(day);
    format!(
        "{}, {} {d}, {year}",
        chart::WEEKDAYS[chart::weekday(day)],
        chart::MONTHS[month as usize - 1]
    )
}

fn today() -> i64 {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    seconds.div_euclid(86_400)
}

/// The cells, their quartile thresholds, the total and the busiest cell, as EasyUI's `model`.
fn build_model(heatmap: &ActivityHeatmap, cols: usize) -> Model {
    let mut cells = Vec::new();
    let mut first = 0;
    match heatmap.mode {
        HeatmapMode::Hours => {
            for r in 0..7 {
                for c in 0..24 {
                    let v = heatmap.matrix.get(r).and_then(|row| row.get(c)).copied().unwrap_or(0.);
                    let v = if v.is_finite() { v.max(0.) } else { 0. };
                    let label = heatmap.row_labels.get(r).map_or("", |l| l.as_ref());
                    cells.push(HeatCell {
                        c,
                        r,
                        v,
                        title: format!("{label} · {c:02}:00"),
                    });
                }
            }
        }
        _ => {
            let mut map: HashMap<i64, f64> = HashMap::new();
            let mut max_day = None::<i64>;
            for d in &heatmap.data {
                let Some(day) = chart::parse_day(&d.date) else { continue };
                let v = if d.value.is_finite() { d.value.max(0.) } else { 0. };
                *map.entry(day).or_insert(0.) += v;
                max_day = Some(max_day.map_or(day, |m| m.max(day)));
            }
            let end_day = heatmap
                .end_date
                .as_ref()
                .and_then(|d| chart::parse_day(d))
                .or(max_day)
                .unwrap_or_else(today);
            let week_start = if heatmap.week_start == WeekStart::Monday { 1 } else { 0 };
            let last_col_start = end_day - ((chart::weekday(end_day) as i64 - week_start + 7) % 7);
            first = last_col_start - (cols as i64 - 1) * 7;
            for c in 0..cols {
                for r in 0..7 {
                    let day = first + c as i64 * 7 + r as i64;
                    if day > end_day {
                        continue;
                    }
                    cells.push(HeatCell {
                        c,
                        r,
                        v: map.get(&day).copied().unwrap_or(0.),
                        title: day_title(day),
                    });
                }
            }
        }
    }
    let mut nz: Vec<f64> = cells.iter().map(|x| x.v).filter(|v| *v > 0.).collect();
    nz.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f64| {
        if nz.is_empty() {
            0.
        } else {
            nz[((p * nz.len() as f64).floor() as usize).min(nz.len() - 1)]
        }
    };
    let thresholds = [q(0.25), q(0.5), q(0.75)];
    let total = cells.iter().map(|x| x.v).sum();
    let mut best: Option<usize> = None;
    for (i, cell) in cells.iter().enumerate() {
        if best.is_none_or(|b| cell.v > cells[b].v) {
            best = Some(i);
        }
    }
    Model {
        cells,
        thresholds,
        total,
        best,
        first,
    }
}

/// The month labels over a calendar's columns: `Oct` where a month starts, spaced at least 3 columns apart.
fn month_labels(first: i64, cols: usize) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut prev = None;
    let mut last_c: i64 = -9;
    for c in 0..cols {
        let (_, month, _) = chart::civil_from_days(first + c as i64 * 7);
        if prev != Some(month) {
            let text = chart::MONTHS[month as usize - 1].to_string();
            let spaced = prev.is_some() && c as i64 - last_c >= 3 && c + 2 <= cols;
            if spaced || (prev.is_none() && cols > 6) {
                out.push((c, text));
                last_c = c as i64;
            }
            prev = Some(month);
        }
    }
    out
}

struct HeatState {
    active: Option<(usize, usize)>,
    focus: FocusHandle,
    had_focus: bool,
}

struct Geometry {
    lw: f32,
    gap: f32,
    cw: f32,
    ch: f32,
    cols: usize,
}

impl Geometry {
    fn gx(&self, c: usize) -> f32 {
        self.lw + c as f32 * (self.cw + self.gap)
    }

    fn gy(&self, r: usize) -> f32 {
        TOP + r as f32 * (self.ch + self.gap)
    }

    /// The cell under `(x, y)`, if any.
    fn locate(&self, model: &Model, (x, y): chart::P) -> Option<(usize, usize)> {
        let c = ((x - self.lw) / (self.cw + self.gap)).floor();
        let r = ((y - TOP) / (self.ch + self.gap)).floor();
        if c < 0. || r < 0. || c as usize >= self.cols || r > 6. {
            return None;
        }
        let (c, r) = (c as usize, r as usize);
        model.find(c, r).map(|_| (c, r))
    }
}

struct PaintedCell {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    color: Hsla,
}

/// A crosshair band: x, y, width, height and opacity.
type Band = (f32, f32, f32, f32, f32);

struct Scene {
    cells: Vec<PaintedCell>,
    top_labels: Vec<(f32, String)>,
    row_names: Vec<(f32, String)>,
    bands: Option<[Band; 2]>,
    ring: (f32, f32, f32, f32, f32, f32),
}

impl RenderOnce for ActivityHeatmap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, cx| HeatState {
            active: None,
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
        let size_state = chart::measured(window, cx, key(&id, "size"));
        let measured = size_state.read(cx).is_measured();
        let width = size_state.read(cx).width(720.);
        let anim = self.animated;

        let hours = self.mode == HeatmapMode::Hours;
        let narrow = width < 440.;
        let lw = match (hours, narrow) {
            (true, true) => 30.,
            (true, false) => 36.,
            (false, true) => 18.,
            (false, false) => 30.,
        };
        let gap = if hours && narrow { 2. } else { 3. };
        let inner_w = (width - lw).max(40.);
        let cols = if hours {
            24
        } else {
            let fit = ((inner_w + gap) / (self.min_cell + gap)).floor().max(0.) as usize;
            self.weeks.min(fit).clamp(4.min(self.weeks), self.weeks)
        };
        let column_w = (inner_w - (cols as f32 - 1.) * gap) / cols as f32;
        let (cw, ch) = if hours {
            (column_w, column_w.clamp(10., 22.))
        } else {
            let cell = column_w.min(16.);
            (cell, cell)
        };
        let geo = Geometry { lw, gap, cw, ch, cols };
        let svg_h = TOP + 7. * ch + 6. * gap + 2.;
        let model = Rc::new(build_model(&self, cols));
        let active = state.read(cx).active.filter(|(c, r)| model.find(*c, *r).is_some());
        let cur = active.and_then(|(c, r)| model.find(c, r)).cloned();

        let top_labels: Vec<(f32, String)> = if hours {
            let every = if cw < 14. { 6 } else { 3 };
            (0..24).step_by(every).map(|c| (geo.gx(c), c.to_string())).collect()
        } else {
            month_labels(model.first, cols)
                .into_iter()
                .map(|(c, text)| (geo.gx(c), text))
                .collect()
        };
        let row_names: Vec<(f32, String)> = if hours {
            self.row_labels
                .iter()
                .enumerate()
                .filter(|(r, _)| !narrow || r % 2 == 0)
                .map(|(r, l)| {
                    let text = if narrow {
                        l.chars().take(1).collect()
                    } else {
                        l.to_string()
                    };
                    (geo.gy(r) + ch / 2., text)
                })
                .collect()
        } else {
            let week_start = if self.week_start == WeekStart::Monday { 1 } else { 0 };
            [1usize, 3, 5]
                .iter()
                .map(|k| {
                    let r = (k + 7 - week_start) % 7;
                    let name = chart::WEEKDAYS[*k];
                    let text = if narrow {
                        name[..1].to_string()
                    } else {
                        name.to_string()
                    };
                    (geo.gy(r) + ch / 2., text)
                })
                .collect()
        };

        // The cells pop in from 0.4 of their size, each a little after the one before it.
        let t = if anim && measured {
            chart::elapsed(window, cx, key(&id, "clock"))
        } else {
            f32::INFINITY
        };
        let mut entering = false;
        let empty = if theme.is_dark() {
            chart::white(0.06)
        } else {
            chart::black(0.05)
        };
        let cells: Vec<PaintedCell> = model
            .cells
            .iter()
            .map(|x| {
                let level = model.level(x.v);
                let color = if level == 0 {
                    empty
                } else {
                    self.color.opacity(LEVEL_MIX[level] / 100.)
                };
                let delay = x.c as f32 * 0.012 + x.r as f32 * 0.02;
                let p = ((t - delay) / 0.55).clamp(0., 1.);
                if p < 1. {
                    entering = true;
                }
                let e = EASE_OUT.apply(p);
                let scale = motion::lerp(0.4, 1., e);
                let (w, h) = (cw * scale, ch * scale);
                PaintedCell {
                    x: geo.gx(x.c) + (cw - w) / 2.,
                    y: geo.gy(x.r) + (ch - h) / 2.,
                    w,
                    h,
                    radius: 3f32.min(cw / 4.) * scale,
                    color: color.opacity(color.a * e),
                }
            })
            .collect();
        if entering {
            window.request_animation_frame();
        }

        let fade = Tween::ease_in_out(0.15);
        let bands = hours.then(|| {
            let band_y = motion::animate(
                window,
                cx,
                key(&id, "band-y"),
                geo.gy(active.map_or(0, |a| a.1)) - 2.,
                fade,
            );
            let band_x = motion::animate(
                window,
                cx,
                key(&id, "band-x"),
                geo.gx(active.map_or(0, |a| a.0)) - 2.,
                fade,
            );
            let opacity = motion::animate(
                window,
                cx,
                key(&id, "band-o"),
                if active.is_some() { 1. } else { 0. },
                fade,
            );
            [
                (lw - 2., band_y, 24. * (cw + gap), ch + 4., opacity),
                (band_x, TOP - 2., cw + 4., 7. * (ch + gap), opacity),
            ]
        });
        let quick = Tween::ease_in_out(0.12);
        let ring = (
            motion::animate(
                window,
                cx,
                key(&id, "ring-x"),
                geo.gx(active.map_or(0, |a| a.0)) - 1.,
                quick,
            ),
            motion::animate(
                window,
                cx,
                key(&id, "ring-y"),
                geo.gy(active.map_or(0, |a| a.1)) - 1.,
                quick,
            ),
            cw + 2.,
            ch + 2.,
            4f32.min(cw / 3.),
            motion::animate(
                window,
                cx,
                key(&id, "ring-o"),
                if active.is_some() { 1. } else { 0. },
                quick,
            ),
        );
        let scene = Rc::new(Scene {
            cells,
            top_labels,
            row_names,
            bands,
            ring,
        });

        let summary = if hours {
            format!("{} {} per week", chart::full_format(model.total), self.unit)
        } else {
            let span = if cols >= 52 {
                "year".to_string()
            } else if cols >= 8 {
                format!("{} months", chart::js_round(cols as f64 / 4.345))
            } else {
                format!("{cols} weeks")
            };
            format!("{} {} in the last {span}", chart::full_format(model.total), self.unit)
        };
        let peak = model.best.map(|b| &model.cells[b]).filter(|b| b.v > 0.).map(|best| {
            div()
                .text_size(px(12.))
                .text_color(muted())
                .child(format!("Peak {} · ", best.title))
                .child(tabular(div()).child(chart::full_format(best.v)))
                .flex()
        });
        let header = div()
            .mb_3()
            .flex()
            .flex_wrap()
            .items_baseline()
            .justify_between()
            .gap_x_4()
            .gap_y_1()
            .child(
                tabular(div())
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(strong(&theme))
                    .child(summary),
            )
            .children(peak);

        let ring_color = chart::hex(if theme.is_dark() { WHITE } else { NEUTRAL_900 });
        let band_color = if theme.is_dark() {
            chart::white(0.04)
        } else {
            chart::black(0.035)
        };
        let plot = {
            let state = state.clone();
            let model = model.clone();
            let surface = (lw, TOP, cols as f32 * (cw + gap), 7. * (ch + gap));
            canvas(
                move |bounds, window, _| {
                    let surface = gpui::Bounds::new(
                        point(bounds.origin.x + px(surface.0), bounds.origin.y + px(surface.1)),
                        gpui::size(px(surface.2), px(surface.3)),
                    );
                    window.insert_hitbox(surface, gpui::HitboxBehavior::Normal)
                },
                move |bounds, hitbox, window, cx| {
                    if !measured {
                        return;
                    }
                    let origin = bounds.origin;
                    let label = TextStyle::new(cx, 11., muted());
                    for (x, text) in &scene.top_labels {
                        chart::text(
                            window,
                            cx,
                            origin,
                            (*x, 11.),
                            text,
                            Anchor::Start,
                            Baseline::Alphabetic,
                            &label,
                        );
                    }
                    let row = TextStyle::new(cx, 10.5, muted());
                    for (y, text) in &scene.row_names {
                        chart::text(
                            window,
                            cx,
                            origin,
                            (0., *y),
                            text,
                            Anchor::Start,
                            Baseline::Middle,
                            &row,
                        );
                    }
                    if let Some(bands) = scene.bands {
                        for (x, y, w, h, opacity) in bands {
                            chart::rect(
                                window,
                                origin,
                                x,
                                y,
                                w,
                                h,
                                5.,
                                band_color.opacity(band_color.a * opacity),
                            );
                        }
                    }
                    for cell in &scene.cells {
                        chart::rect(window, origin, cell.x, cell.y, cell.w, cell.h, cell.radius, cell.color);
                    }
                    let (x, y, w, h, radius, opacity) = scene.ring;
                    if opacity > 0. {
                        // An SVG stroke is centered on the outline: half of its 1.5px falls outside.
                        chart::rect_outline(
                            window,
                            origin,
                            (x - 0.75, y - 0.75, w + 1.5, h + 1.5),
                            radius + 0.75,
                            1.5,
                            ring_color.opacity(opacity),
                        );
                    }
                    let move_state = state.clone();
                    let move_model = model.clone();
                    let move_geo = Geometry { lw, gap, cw, ch, cols };
                    chart::on_pointer_move(window, &hitbox, bounds, move |p, _, _, cx| {
                        let next = p.and_then(|p| move_geo.locate(&move_model, p));
                        move_state.update(cx, |s, cx| {
                            if s.active != next {
                                s.active = next;
                                cx.notify();
                            }
                        });
                    });
                    let down_state = state.clone();
                    let down_model = model.clone();
                    let down_geo = Geometry { lw, gap, cw, ch, cols };
                    chart::on_pointer_down(window, &hitbox, bounds, move |p, _, _, cx| {
                        let next = p.and_then(|p| down_geo.locate(&down_model, p));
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

        let tooltip = Tooltip::new(
            key(&id, "tooltip"),
            active.map(|(c, r)| (geo.gx(c) + cw / 2., geo.gy(r))),
            width,
        )
        .children(cur.map(|cur| {
            div()
                .child(
                    tabular(div())
                        .flex()
                        .gap_1()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(strong(&theme))
                        .child(chart::full_format(cur.v))
                        .child(
                            div()
                                .font_weight(FontWeight::NORMAL)
                                .text_color(muted())
                                .child(self.unit.clone()),
                        ),
                )
                .child(div().mt_0p5().text_color(muted()).child(cur.title))
        }));

        let legend = div()
            .mt_3()
            .flex()
            .items_center()
            .justify_end()
            .gap_2()
            .text_size(px(11.5))
            .text_color(muted())
            .child("Less")
            .child(
                div()
                    .flex()
                    .gap(px(3.))
                    .children(LEVEL_MIX.iter().enumerate().map(|(i, m)| {
                        let color = if i == 0 { empty } else { self.color.opacity(m / 100.) };
                        div().size(px(11.)).rounded(px(3.)).bg(color)
                    })),
            )
            .child("More");

        let focus = state.read(cx).focus.clone();
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let key_focus = focus.clone();
        let key_state = state.clone();
        let key_model = model.clone();
        div()
            .relative()
            .w_full()
            .line_height(relative(1.5))
            .child(chart::measure(&size_state))
            .child(header)
            .child(
                div()
                    .id(key(&id, "grid"))
                    .relative()
                    .h(px(svg_h))
                    .track_focus(&focus)
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        chart::key_pressed(event, &key_focus, window, cx);
                        let (dc, dr): (i64, i64) = match event.keystroke.key.as_str() {
                            "right" => (1, 0),
                            "left" => (-1, 0),
                            "down" => (0, 1),
                            "up" => (0, -1),
                            "escape" => {
                                key_state.update(cx, |s, cx| {
                                    s.active = None;
                                    cx.notify();
                                });
                                return;
                            }
                            _ => return,
                        };
                        cx.stop_propagation();
                        key_state.update(cx, |s, cx| {
                            let from = s.active.unwrap_or((cols - 1, 0));
                            let next = (
                                (from.0 as i64 + dc).clamp(0, cols as i64 - 1) as usize,
                                (from.1 as i64 + dr).clamp(0, 6) as usize,
                            );
                            s.active = Some(if key_model.find(next.0, next.1).is_some() {
                                next
                            } else {
                                from
                            });
                            cx.notify();
                        });
                    })
                    .child(plot)
                    .child(tooltip)
                    .children(chart::focus_outlines(
                        focus_visible,
                        theme.rounded_md(),
                        Some(chart::plot_ring(&theme)),
                        1.,
                        &theme,
                    )),
            )
            .child(legend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendars_end_on_the_last_day() {
        let heatmap =
            ActivityHeatmap::new("t").data(vec![HeatDay::new("2026-10-21", 3.), HeatDay::new("2026-10-21", 2.)]);
        let model = build_model(&heatmap, 53);
        let last = model.cells.last().unwrap();
        // 2026-10-21 is a Wednesday: the last column runs Sunday to Wednesday.
        assert_eq!((last.c, last.r, last.v), (52, 3, 5.));
        assert_eq!(last.title, "Wed, Oct 21, 2026");
        assert_eq!(model.cells.len(), 52 * 7 + 4);
        assert_eq!(model.level(5.), 1);
    }

    #[test]
    fn month_labels_skip_crowded_months() {
        // Sunday 2025-10-19: Oct, then Nov would start two columns later, too close, so Dec (Dec 7) comes next.
        let first = chart::days_from_civil(2025, 10, 19);
        let labels = month_labels(first, 53);
        assert_eq!(labels[0], (0, "Oct".to_string()));
        assert_eq!(labels[1], (7, "Dec".to_string()));
        assert!(labels.windows(2).all(|w| w[1].0 - w[0].0 >= 3));
    }
}
