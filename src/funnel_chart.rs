// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Funnel Chart (<https://easyui.site/components/funnel-chart>).
//!
//! # Differences from EasyUI
//!
//! - The SVG bars, bridges and chips are drawn on GPUI's `canvas`; a bridge's shape springs by its four corners.
//! - The headline's `tracking-[-0.03em]`: GPUI has no letter spacing, so it is drawn by `text::TrackedText`, which paints each glyph after the spacing of the characters before it. The number and the words after it are put on one
//!   baseline with top margins: GPUI's text gives taffy no baseline.
//! - Where the names of the biggest drop wrap, its percentage is at the right of their last line, not right after the
//!   last word.
//! - The table for screen readers, `role="img"`, `ariaLabel` and `className` are left out: EGPUI fills no
//!   accessibility tree.
//! - The chart is drawn from its second frame, once its width is known: React measures it before the first paint.
//! - The labels, chip fill and signs on changes can be set by the caller. Their defaults are EasyUI's.
//! - `prefers-reduced-motion` is not read: pass it on with [`FunnelChart::reduce_motion`].

use std::rc::Rc;

use gpui::{
    App, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, ParentElement, PathBuilder, RenderOnce,
    SharedString, Styled, Window, canvas, div, linear_color_stop, linear_gradient, point, prelude::*, px, relative,
};

use crate::chart::{self, Anchor, Baseline, TextStyle, Tooltip, card_ground, key, key_at, muted, pct_text, strong};
use crate::focus;
use crate::layout::Measured;
use crate::motion::Spring;
use crate::motion::Tween;
use crate::motion::{self, Transition};
use crate::tailwind::TailwindText;
use crate::tailwind::{NEUTRAL_400, NEUTRAL_600, NEUTRAL_900, ROSE_400, ROSE_500, WHITE};
use crate::text;
use crate::theme::ActiveTheme;

/// A stage of a [`FunnelChart`].
#[derive(Clone, Debug)]
pub struct FunnelStage {
    label: SharedString,
    value: f64,
    color: Option<Hsla>,
}

impl FunnelStage {
    /// The stage `label`, reached by `value`.
    pub fn new(label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
            color: None,
        }
    }

    /// The color of its bar (by default a blend from indigo to teal down the funnel).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

type Format = Rc<dyn Fn(f64) -> String>;

/// The summary, tooltip and empty state of a [`FunnelChart`]. See [`FunnelChart::labels`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FunnelChartLabels {
    /// After the overall conversion percentage.
    pub conversion: SharedString,
    /// Before the two stage names, including any punctuation and space.
    pub drop_prefix: SharedString,
    /// The value at the selected stage.
    pub value: SharedString,
    /// The share of the first stage.
    pub of_top: SharedString,
    /// The change to the next stage.
    pub next: SharedString,
    /// When there are no stages.
    pub empty: SharedString,
}

impl Default for FunnelChartLabels {
    fn default() -> Self {
        Self {
            conversion: "overall conversion".into(),
            drop_prefix: "Biggest drop: ".into(),
            value: "Users".into(),
            of_top: "Of top".into(),
            next: "Lost next".into(),
            empty: "No data".into(),
        }
    }
}

/// A conversion funnel: a bar per stage, with curved bridges for the users lost between them and a chip with the
/// drop. Hovering a stage shows its numbers.
///
/// ```no_run
/// use egpui::{FunnelChart, FunnelStage};
/// # fn view() -> impl gpui::IntoElement {
/// FunnelChart::new("signup").stages(vec![
///     FunnelStage::new("Visited site", 48200.),
///     FunnelStage::new("Signed up", 15840.),
/// ])
/// # }
/// ```
#[derive(IntoElement)]
pub struct FunnelChart {
    id: ElementId,
    stages: Vec<FunnelStage>,
    format_value: Format,
    show_summary: bool,
    labels: FunnelChartLabels,
    signed_changes: bool,
    chip_background: Option<Hsla>,
    animated: bool,
    reduce_motion: bool,
}

impl FunnelChart {
    /// A funnel with no stages yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            stages: Vec::new(),
            format_value: Rc::new(chart::full_format),
            show_summary: true,
            labels: FunnelChartLabels::default(),
            signed_changes: false,
            chip_background: None,
            animated: true,
            reduce_motion: false,
        }
    }

    /// The stages, from the top.
    pub fn stages(mut self, stages: Vec<FunnelStage>) -> Self {
        self.stages = stages;
        self
    }

    /// How the values are written (`1,234.5` by default).
    pub fn format_value(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_value = Rc::new(format);
        self
    }

    /// Whether to show the overall conversion and the biggest drop above the chart (by default it is shown).
    pub fn show_summary(mut self, show: bool) -> Self {
        self.show_summary = show;
        self
    }

    /// Changes the words of the summary, tooltip and empty state.
    pub fn labels(mut self, edit: impl FnOnce(&mut FunnelChartLabels)) -> Self {
        edit(&mut self.labels);
        self
    }

    /// Whether to mark increases with a plus and losses with a minus, including in the tooltip's percentage.
    /// By default every step is presented as a loss.
    pub fn signed_changes(mut self, signed: bool) -> Self {
        self.signed_changes = signed;
        self
    }

    /// The fill of the chips between stages. Defaults to the card background.
    pub fn chip_background(mut self, color: impl Into<Hsla>) -> Self {
        self.chip_background = Some(color.into());
        self
    }

    fn drop_text(&self, drop: f64) -> String {
        if self.signed_changes && drop < 0. {
            format!("+{}", pct_text(-drop))
        } else {
            format!("−{}", pct_text(drop))
        }
    }

    fn next_text(&self, values: &[f64], i: usize) -> String {
        let loss = values[i] - values[i + 1];
        let drop = drop_pct(values, i);
        if self.signed_changes {
            let sign = if loss < 0. { "+" } else { "−" };
            format!("{sign}{} ({})", (self.format_value)(loss.abs()), self.drop_text(drop))
        } else {
            format!("−{} ({})", (self.format_value)(loss), pct_text(drop))
        }
    }

    /// Whether the bars grow in when first shown (by default they do).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Whether the system asks for less motion (`prefers-reduced-motion`, which GPUI does not read):
    /// nothing grows in, and the bars take their new sizes at once. Fades stay.
    pub fn reduce_motion(mut self, reduce: bool) -> Self {
        self.reduce_motion = reduce;
        self
    }
}

const TEXT: f32 = 22.;
const BAR: f32 = 30.;
const BRIDGE: f32 = 30.;
const BLOCK: f32 = TEXT + BAR + BRIDGE;

/// The bars of a funnel `width` wide: each stage's left edge and width, no narrower than 28px.
fn bar_extents(values: &[f64], width: f32) -> Vec<(f32, f32)> {
    let top = values.first().copied().unwrap_or(1.).max(1e-9);
    let max = values.iter().copied().fold(top, f64::max);
    values
        .iter()
        .map(|v| {
            let w = (width * (v.max(0.) / max) as f32).max(28.).min(width);
            ((width - w) / 2., w)
        })
        .collect()
}

/// The share of stage `i` lost before the next one, in percent.
fn drop_pct(values: &[f64], i: usize) -> f64 {
    if values[i] > 0. {
        (1. - values[i + 1] / values[i]) * 100.
    } else {
        0.
    }
}

struct FunnelState {
    active: Option<usize>,
    focus: FocusHandle,
    had_focus: bool,
}

struct PaintedBridge {
    corners: [f32; 4],
    top_color: Hsla,
    bottom_color: Hsla,
    opacity: f32,
}

struct PaintedStage {
    label: SharedString,
    value: String,
    pct: Option<String>,
    label_color: Hsla,
    bar: (f32, f32),
    color: Hsla,
    opacity: f32,
}

struct PaintedChip {
    text: String,
    hot: bool,
    opacity: f32,
}

impl RenderOnce for FunnelChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page_outline = focus::chart_outline(cx);
        let id = self.id.clone();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, cx| FunnelState {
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
        let size_state = Measured::new(window, cx, key(&id, "size"));
        let n = self.stages.len();
        if n == 0 {
            return div()
                .py_10()
                .text_center()
                .text_size(px(13.))
                .text_color(muted())
                .child(self.labels.empty)
                .into_any_element();
        }
        let measured = size_state.is_measured(cx);
        let width = size_state.width(cx, 480.);
        let reduce = self.reduce_motion;
        let anim = self.animated && !reduce;
        let active = state.read(cx).active.filter(|a| *a < n);
        let values: Vec<f64> = self.stages.iter().map(|s| s.value).collect();
        let top = values[0].max(1e-9);
        let pct = |i: usize| values[i] / top * 100.;
        let h = n as f32 * (TEXT + BAR) + (n as f32 - 1.) * BRIDGE;
        let colors: Vec<Hsla> = (0..n)
            .map(|i| {
                self.stages[i].color.unwrap_or_else(|| {
                    let p = if n > 1 {
                        chart::js_round(i as f64 / (n - 1) as f64 * 100.)
                    } else {
                        0.
                    };
                    chart::mix_oklch(chart::hex(0x6d7cff), chart::hex(0x34d1bf), p as f32 / 100.)
                })
            })
            .collect();
        let extents = bar_extents(&values, width);
        let reshape = Transition::from(Spring::from_duration(0.7, 0.1)).unless(reduce);

        let mut bridges = Vec::new();
        let mut painted = Vec::new();
        let mut chips = Vec::new();
        if measured {
            for i in 0..n.saturating_sub(1) {
                let target = [
                    extents[i].0,
                    extents[i].0 + extents[i].1,
                    extents[i + 1].0,
                    extents[i + 1].0 + extents[i + 1].1,
                ];
                let mut corners = [0.; 4];
                for (c, t) in target.iter().enumerate() {
                    corners[c] = motion::animate(window, cx, key(&id, format!("bridge-{i}-{c}")), *t, reshape);
                }
                let opacity_target = if active.is_none() || active == Some(i) {
                    1.
                } else {
                    0.35
                };
                let opacity = if anim {
                    let fade = Transition::from(Tween::ease_in_out(0.4)).delay(0.3 + i as f32 * 0.1);
                    motion::animate_from(window, cx, key_at(&id, "bridge-o", i), 0., opacity_target, fade)
                } else {
                    motion::animate(
                        window,
                        cx,
                        key_at(&id, "bridge-o", i),
                        opacity_target,
                        Tween::ease_in_out(0.2),
                    )
                };
                bridges.push(PaintedBridge {
                    corners,
                    top_color: colors[i].opacity(0.34),
                    bottom_color: colors[i + 1].opacity(0.08),
                    opacity,
                });
            }
            for (i, stage) in self.stages.iter().enumerate() {
                let grow: Transition = if anim {
                    Transition::from(Spring::from_duration(0.9, 0.12)).delay(i as f32 * 0.09)
                } else {
                    reshape
                };
                let (bx, bw) = extents[i];
                let (x0, w0) = if anim { (width / 2., 0.) } else { (bx, bw) };
                let x = motion::animate_from(window, cx, key_at(&id, "bar-x", i), x0, bx, grow);
                let w = motion::animate_from(window, cx, key_at(&id, "bar-w", i), w0, bw, grow);
                let dim = active.is_some() && active != Some(i);
                let opacity = motion::animate(
                    window,
                    cx,
                    key_at(&id, "stage-o", i),
                    if dim { 0.5 } else { 1. },
                    Tween::css(0.2),
                );
                let label_color = if active == Some(i) {
                    chart::pick(&theme, NEUTRAL_900, WHITE)
                } else {
                    chart::pick(&theme, NEUTRAL_600, NEUTRAL_400)
                };
                painted.push(PaintedStage {
                    label: stage.label.clone(),
                    value: (self.format_value)(stage.value),
                    pct: (width >= 300.).then(|| format!(" · {}", pct_text(pct(i)))),
                    label_color,
                    bar: (x, w.max(0.)),
                    color: colors[i],
                    opacity,
                });
            }
            for i in 0..n.saturating_sub(1) {
                let hot = active == Some(i);
                let target = if active.is_none() || hot { 1. } else { 0.4 };
                let delay = if anim && active.is_none() {
                    0.6 + i as f32 * 0.1
                } else {
                    0.
                };
                let fade = Transition::from(Tween::ease_in_out(0.3)).delay(delay);
                let from = if anim { 0. } else { target };
                let opacity = motion::animate_from(window, cx, key_at(&id, "chip-o", i), from, target, fade);
                chips.push(PaintedChip {
                    text: self.drop_text(drop_pct(&values, i)),
                    hot,
                    opacity,
                });
            }
        }

        let summary = (self.show_summary && n >= 2).then(|| {
            let conversion_margins = text::baseline_margins([text::baseline(22., 33.), text::baseline(13., 19.5)]);
            let mut worst = 0;
            for i in 0..n - 1 {
                if drop_pct(&values, i) > drop_pct(&values, worst) {
                    worst = i;
                }
            }
            div()
                .mb_4()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap_x_5()
                .gap_y_1()
                .child(
                    // One line of text: the 22px number and the 13px words share a baseline.
                    div()
                        .flex()
                        .items_start()
                        .gap(px(3.1))
                        .text_size(px(13.))
                        .text_color(strong(&theme))
                        .child(
                            div()
                                .tw_tabular_nums()
                                .mt(conversion_margins[0])
                                .text_size(px(22.))
                                .font_weight(FontWeight::SEMIBOLD)
                                // `tracking-[-0.03em]`
                                .child(text::tracked(&pct_text(pct(n - 1)), 22., -0.03)),
                        )
                        .child(
                            div()
                                .mt(conversion_margins[1])
                                .text_color(muted())
                                .child(self.labels.conversion.clone()),
                        ),
                )
                .child(
                    div()
                        .debug_selector(|| "funnel-drop".into())
                        .flex()
                        .min_w_0()
                        // Beside the last line of names that wrap.
                        .items_end()
                        .gap(px(3.))
                        .text_size(px(12.))
                        .text_color(muted())
                        .child(div().min_w_0().child(format!(
                            "{}{} → {}",
                            self.labels.drop_prefix,
                            self.stages[worst].label,
                            self.stages[worst + 1].label
                        )))
                        .child(
                            div()
                                .debug_selector(|| "funnel-drop-percent".into())
                                .flex_none()
                                .tw_tabular_nums()
                                .text_color(chart::hex(ROSE_500))
                                .child(self.drop_text(drop_pct(&values, worst))),
                        ),
                )
        });

        let chip_ground = self.chip_background.unwrap_or_else(|| card_ground(&theme));
        let chip_border = if theme.is_dark() {
            chart::white(0.12)
        } else {
            chart::black(0.1)
        };
        let value_color = strong(&theme);
        let plot = {
            let state = state.clone();
            let bridges = Rc::new(bridges);
            let painted = Rc::new(painted);
            let chips = Rc::new(chips);
            canvas(
                move |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
                move |bounds, hitbox, window, cx| {
                    if !measured {
                        return;
                    }
                    let origin = bounds.origin;
                    let p = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
                    for (i, bridge) in bridges.iter().enumerate() {
                        let [l1, r1, l2, r2] = bridge.corners;
                        let yb = i as f32 * BLOCK + TEXT + BAR;
                        let m = BRIDGE / 2.;
                        let mut path = PathBuilder::fill();
                        path.move_to(p(l1, yb));
                        path.line_to(p(r1, yb));
                        path.cubic_bezier_to(p(r2, yb + BRIDGE), p(r1, yb + m), p(r2, yb + m));
                        path.line_to(p(l2, yb + BRIDGE));
                        path.cubic_bezier_to(p(l1, yb), p(l2, yb + m), p(l1, yb + m));
                        path.close();
                        if let Ok(path) = path.build() {
                            let top = bridge.top_color.opacity(bridge.opacity);
                            let bottom = bridge.bottom_color.opacity(bridge.opacity);
                            window.paint_path(
                                path,
                                linear_gradient(180., linear_color_stop(top, 0.), linear_color_stop(bottom, 1.)),
                            );
                        }
                    }
                    for (i, stage) in painted.iter().enumerate() {
                        let y = i as f32 * BLOCK;
                        let o = stage.opacity;
                        let label = TextStyle::new(cx, 12.5, stage.label_color.opacity(o));
                        chart::text(
                            window,
                            cx,
                            origin,
                            (0., y + 14.),
                            &stage.label,
                            Anchor::Start,
                            Baseline::Alphabetic,
                            &label,
                        );
                        let value = TextStyle::new(cx, 12.5, value_color.opacity(o)).tabular();
                        let mut right = width;
                        if let Some(pct) = &stage.pct {
                            let style = value.clone().color(muted().opacity(o));
                            chart::text(
                                window,
                                cx,
                                origin,
                                (right, y + 14.),
                                pct,
                                Anchor::End,
                                Baseline::Alphabetic,
                                &style,
                            );
                            right -= chart::text_width(window, pct, &style);
                        }
                        chart::text(
                            window,
                            cx,
                            origin,
                            (right, y + 14.),
                            &stage.value,
                            Anchor::End,
                            Baseline::Alphabetic,
                            &value,
                        );
                        let (x, w) = stage.bar;
                        chart::rect(window, origin, x, y + TEXT, w, BAR, 9., stage.color.opacity(o));
                    }
                    for (i, chip) in chips.iter().enumerate() {
                        let yc = i as f32 * BLOCK + TEXT + BAR + BRIDGE / 2.;
                        let o = chip.opacity;
                        let border = if chip.hot {
                            chart::hex(ROSE_400).opacity(0.6)
                        } else {
                            chip_border
                        };
                        // The SVG stroke is centered on the rect's outline.
                        chart::rect(
                            window,
                            origin,
                            width / 2. - 28.5,
                            yc - 10.5,
                            57.,
                            21.,
                            10.5,
                            border.opacity(o),
                        );
                        chart::rect(
                            window,
                            origin,
                            width / 2. - 27.5,
                            yc - 9.5,
                            55.,
                            19.,
                            9.5,
                            chip_ground.opacity(o),
                        );
                        let color = if chip.hot { chart::hex(ROSE_500) } else { muted() };
                        let style = TextStyle::new(cx, 11., color.opacity(o)).tabular();
                        chart::text(
                            window,
                            cx,
                            origin,
                            (width / 2., yc),
                            &chip.text,
                            Anchor::Middle,
                            Baseline::Central,
                            &style,
                        );
                    }
                    let stage_at = move |(_, y): chart::P| -> Option<usize> {
                        let i = (y / BLOCK).floor();
                        if i < 0. {
                            return None;
                        }
                        let i = (i as usize).min(n - 1);
                        (i < n - 1 || y - i as f32 * BLOCK < TEXT + BAR).then_some(i)
                    };
                    let move_state = state.clone();
                    chart::on_pointer_move(window, &hitbox, bounds, move |local, _, _, cx| {
                        let next = local.and_then(stage_at);
                        move_state.update(cx, |s, cx| {
                            if s.active != next {
                                s.active = next;
                                cx.notify();
                            }
                        });
                    });
                    let down_state = state.clone();
                    chart::on_pointer_down(window, &hitbox, bounds, move |local, _, _, cx| {
                        let Some(local) = local else {
                            down_state.update(cx, |s, cx| {
                                if s.active.take().is_some() {
                                    cx.notify();
                                }
                            });
                            return;
                        };
                        if let Some(i) = stage_at(local) {
                            down_state.update(cx, |s, cx| {
                                s.active = Some(i);
                                cx.notify();
                            });
                        }
                    });
                },
            )
            .size_full()
        };

        let tooltip = Tooltip::new(
            key(&id, "tooltip"),
            active.map(|a| (width / 2., a as f32 * BLOCK + TEXT)),
            width,
        )
        .children(active.map(|a| {
            let stage = &self.stages[a];
            let row = |label: &SharedString, value: String, color: Hsla| {
                div()
                    .flex()
                    .justify_between()
                    .gap_4()
                    .child(div().min_w_0().text_color(muted()).child(label.clone()))
                    .child(div().tw_tabular_nums().text_color(color).child(value))
            };
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .mb_1()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(strong(&theme))
                        .child(stage.label.clone()),
                )
                .child(row(
                    &self.labels.value,
                    (self.format_value)(stage.value),
                    strong(&theme),
                ))
                .child(row(&self.labels.of_top, pct_text(pct(a)), strong(&theme)))
                .children((a < n - 1).then(|| {
                    row(&self.labels.next, self.next_text(&values, a), chart::hex(ROSE_500))
                        .mt_1p5()
                        .pt_1p5()
                        .border_t_1()
                        .border_color(if theme.is_dark() {
                            chart::white(0.08)
                        } else {
                            chart::black(0.06)
                        })
                }))
        }));

        let focus = state.read(cx).focus.clone();
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let key_focus = focus.clone();
        let key_state = state.clone();
        div()
            .relative()
            .w_full()
            .line_height(relative(1.5))
            .child(size_state.probe())
            .children(summary)
            .child(
                div()
                    .id(key(&id, "plot"))
                    .relative()
                    .h(px(h))
                    .track_focus(&focus)
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        chart::key_pressed(event, &key_focus, window, cx);
                        if focus::modified_move(&event.keystroke) {
                            return;
                        }
                        let handled = key_state.update(cx, |s, cx| {
                            s.active = match event.keystroke.key.as_str() {
                                "down" => Some(s.active.map_or(0, |a| (a + 1).min(n - 1))),
                                "up" => Some(s.active.map_or(n - 1, |a| a.saturating_sub(1))),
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
                    .child(plot)
                    .child(tooltip)
                    .children(chart::focus_outlines(
                        focus_visible,
                        theme.rounded_lg(),
                        Some(chart::plot_ring(&theme)),
                        1.,
                        page_outline,
                    )),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_changes_apply_to_both_amounts_and_percentages() {
        let funnel = FunnelChart::new("change").format_value(|n| format!("{n}件"));
        assert_eq!(funnel.next_text(&[100., 75.], 0), "−25件 (25%)");
        assert_eq!(funnel.labels.next.as_ref(), "Lost next");
        let funnel = funnel
            .signed_changes(true)
            .labels(|labels| labels.next = "次の段階まで".into());
        assert_eq!(funnel.labels.next.as_ref(), "次の段階まで");
        assert_eq!(funnel.labels.value.as_ref(), "Users");
        assert_eq!(funnel.next_text(&[100., 75.], 0), "−25件 (−25%)");
        assert_eq!(funnel.next_text(&[100., 125.], 0), "+25件 (+25%)");
        assert_eq!(funnel.next_text(&[0., 5.], 0), "+5件 (−0.0%)");
        assert_eq!(funnel.drop_text(-2.5), "+2.5%");
    }

    #[test]
    fn bars_are_centred_and_never_too_thin() {
        let bars = bar_extents(&[100., 50., 0.], 400.);
        assert_eq!(bars[0], (0., 400.));
        assert_eq!(bars[1], (100., 200.));
        assert_eq!(bars[2], (186., 28.));
        assert!((drop_pct(&[100., 30.], 0) - 70.).abs() < 1e-9);
    }

    #[gpui::test]
    fn long_names_wrap_in_the_biggest_drop_within_the_chart(cx: &mut gpui::TestAppContext) {
        let mut drop = |name: String| {
            focus::laid_out(cx, ["chart", "funnel-drop", "funnel-drop-percent"], move || {
                let stages = vec![FunnelStage::new(name.clone(), 9.), FunnelStage::new("Paid", 3.)];
                let chart = FunnelChart::new("funnel").stages(stages).animated(false);
                let holder = div().debug_selector(|| "chart".into()).w(px(300.));
                holder.child(chart).into_any_element()
            })
        };
        let [_, short, percent] = drop("Visits".into());
        assert_eq!(short.size.height, px(18.), "one line");
        assert_eq!((percent.top(), percent.right()), (short.top(), short.right()));
        let [chart, long, percent] = drop("Visits from every place ".repeat(4));
        assert!(
            long.left() >= chart.left() && long.right() <= chart.right(),
            "{long:?} in {chart:?}"
        );
        assert!(long.size.height >= px(54.), "{long:?}");
        assert_eq!((percent.bottom(), percent.right()), (long.bottom(), long.right()));
    }
}
