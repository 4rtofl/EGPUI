// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The 24-hour clock of the pulse card: a wedge an hour, the mail received filling it from the middle, and a needle at
//! the time.

use gpui::{Bounds, FontWeight, Hsla, Pixels, SharedString, TextRun, Window, point, px, white};

use super::InboxHourMetric;
use crate::tailwind::tabular_nums;
use crate::text::TrackedLine;
use crate::vector::{self, Affine, P, Paint};

/// The side of the SVG's view box.
pub(super) const VIEW_BOX: f32 = 264.;
/// `cxDial`, `cyDial`.
const CENTER: f32 = 132.;
/// `rInner`, `rMax`: where a wedge starts and how far a full one goes.
const INNER: f32 = 40.;
const OUTER: f32 = 104.;
/// `slotSpan`: 360 / 24.
const SLOT: f32 = 15.;
/// `wedgeAngle`.
const WEDGE: f32 = 11.4;

/// `polarToCartesian`: 0° is up, and degrees go clockwise.
pub(super) fn polar(radius: f32, degrees: f32) -> P {
    let radians = (degrees - 90.).to_radians();
    (CENTER + radius * radians.cos(), CENTER + radius * radians.sin())
}

/// `buildWedgePath`, its arcs as lines.
fn wedge(inner: f32, outer: f32, from: f32, to: f32) -> Vec<P> {
    const STEPS: usize = 8;
    let along = |radius: f32, from: f32, to: f32| {
        (0..=STEPS).map(move |step| polar(radius, from + (to - from) * step as f32 / STEPS as f32))
    };
    along(outer, from, to).chain(along(inner, to, from)).collect()
}

/// The hour whose wedge is at a point of the view box, from 0 to 23.
pub(super) fn hour_at((x, y): P) -> Option<usize> {
    let (dx, dy) = (x - CENTER, y - CENTER);
    let radius = dx.hypot(dy);
    if !(INNER..=OUTER).contains(&radius) {
        return None;
    }
    let degrees = dx.atan2(-dy).to_degrees().rem_euclid(360.);
    let slot = (degrees / SLOT).round();
    ((degrees - slot * SLOT).abs() <= WEDGE / 2.).then_some(slot as usize % 24)
}

/// `formatClockHour`: `14.5` is `14:30`.
pub(super) fn clock(hour: f64) -> String {
    let hours = hour.rem_euclid(24.).floor();
    let minutes = super::data::js_round((hour - hour.floor()) * 60.) as u32 % 60;
    format!("{hours:02}:{minutes:02}")
}

/// The parts of `max` an hour received and replied, from 0 to 1.
pub(super) fn fractions(metric: &InboxHourMetric, max: u32) -> (f32, f32) {
    let part = |count: u32| count as f32 / max.max(1) as f32;
    let received = if metric.received > 0 {
        part(metric.received).clamp(0.1, 1.)
    } else {
        0.
    };
    let replied = if metric.replied > 0 {
        part(metric.replied).max(0.08).min(received.max(0.1))
    } else {
        0.
    };
    (received, replied)
}

/// An hour as it is drawn now.
pub(super) struct Hour {
    /// The parts of the wedge filled, and where the mark of the replies is.
    pub(super) received: f32,
    pub(super) replied: f32,
    /// The color of the whole wedge, and of the filled part.
    pub(super) track: Hsla,
    pub(super) fill: Hsla,
}

/// The clock's colors.
#[derive(Clone, Copy)]
pub(super) struct DialColors {
    pub(super) tick: Hsla,
    pub(super) tick_label: Hsla,
    pub(super) center: Hsla,
    pub(super) center_border: Hsla,
    pub(super) center_value: Hsla,
    pub(super) center_label: Hsla,
    pub(super) needle: Hsla,
    pub(super) needle_label: Hsla,
}

/// Everything the clock draws.
pub(super) struct Dial {
    pub(super) hours: Vec<Hour>,
    pub(super) center_value: SharedString,
    pub(super) center_label: SharedString,
    pub(super) now: f64,
    pub(super) colors: DialColors,
}

/// Where a text's `x` is on it.
#[derive(Clone, Copy)]
enum Anchor {
    Middle,
    End,
}

/// An SVG `<text>` of `size` units, `tracking` em apart.
struct Text {
    text: SharedString,
    size: f32,
    weight: FontWeight,
    tracking: f32,
    tabular: bool,
    color: Hsla,
}

impl Text {
    /// Paints the text with its baseline and its anchor at `at`, in the view box.
    fn paint(self, at: P, anchor: Anchor, view: &Affine, window: &mut Window) {
        let mut font = window.text_style().font();
        font.weight = self.weight;
        if self.tabular {
            font.features = tabular_nums();
        }
        let run = TextRun {
            len: self.text.len(),
            font,
            color: self.color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let size = px(self.size * view.scale_factor());
        let line = TrackedLine::shape(window, self.text, size, run, size * self.tracking);
        let (x, y) = view.apply(at);
        let left = match anchor {
            Anchor::Middle => px(x) - line.width / 2.,
            Anchor::End => px(x) - line.width,
        };
        line.paint_on_baseline(point(left, px(y)), self.color, window);
    }
}

impl Dial {
    pub(super) fn paint(self, bounds: Bounds<Pixels>, window: &mut Window) {
        let scale = f32::from(bounds.size.width) / VIEW_BOX;
        let (x, y) = vector::origin_of(bounds);
        let view = Affine::scale(scale, scale).then(Affine::translate(x, y));
        let colors = self.colors;
        let fill = |window: &mut Window, shape: &[P], color: Hsla| {
            vector::fill_contours(window, &[view.apply_all(shape)], Paint::Solid(color), 1.);
        };
        let line = |window: &mut Window, from: P, to: P, width: f32, color: Hsla| {
            vector::stroke(
                window,
                &view.apply_all(&[from, to]),
                false,
                width * scale,
                Paint::Solid(color),
                1.,
            );
        };
        let circle = |center: P, radius: f32| -> Vec<P> {
            (0..64)
                .map(|step| {
                    let angle = step as f32 * std::f32::consts::TAU / 64.;
                    (center.0 + radius * angle.cos(), center.1 + radius * angle.sin())
                })
                .collect()
        };

        for (label, degrees, at) in [
            ("00", 0., (CENTER, 12.)),
            ("06", 90., (251., CENTER + 3.5)),
            ("12", 180., (CENTER, 256.)),
            ("18", 270., (13., CENTER + 3.5)),
        ] {
            line(window, polar(108., degrees), polar(113., degrees), 1.2, colors.tick);
            Text {
                text: label.into(),
                size: 10.,
                weight: FontWeight::NORMAL,
                tracking: 0.,
                tabular: true,
                color: colors.tick_label,
            }
            .paint(at, Anchor::Middle, &view, window);
        }

        for (index, hour) in self.hours.iter().enumerate() {
            let middle = index as f32 * SLOT;
            let (from, to) = (middle - WEDGE / 2., middle + WEDGE / 2.);
            fill(window, &wedge(INNER, OUTER, from, to), hour.track);
            if hour.received > 0. {
                let outer = INNER + hour.received * (OUTER - INNER);
                fill(window, &wedge(INNER, outer, from, to), hour.fill);
            }
            if hour.replied > 0. {
                let radius = INNER + hour.replied * (OUTER - INNER);
                let mark = [polar(radius, from + 1.1), polar(radius, to - 1.1)];
                vector::stroke_round(
                    window,
                    &view.apply_all(&mark),
                    1.6 * scale,
                    Paint::Solid(white().opacity(0.92)),
                    1.,
                );
            }
        }

        let middle = circle((CENTER, CENTER), 33.);
        fill(window, &middle, colors.center);
        vector::stroke(
            window,
            &view.apply_all(&middle),
            true,
            scale,
            Paint::Solid(colors.center_border),
            1.,
        );
        Text {
            text: self.center_value,
            size: 13.,
            weight: FontWeight::SEMIBOLD,
            tracking: 0.,
            tabular: true,
            color: colors.center_value,
        }
        .paint((CENTER, CENTER - 2.), Anchor::Middle, &view, window);
        Text {
            text: self.center_label,
            size: 8.5,
            weight: FontWeight::NORMAL,
            tracking: 0.08,
            tabular: false,
            color: colors.center_label,
        }
        .paint((CENTER, CENTER + 12.), Anchor::Middle, &view, window);

        let degrees = (self.now * 15.) as f32;
        let tip = polar(111., degrees);
        line(window, polar(35., degrees), tip, 1.4, colors.needle);
        fill(window, &circle(tip, 3.2), colors.needle);
        Text {
            text: format!("NOW {}", clock(self.now)).into(),
            size: 9.5,
            weight: FontWeight::NORMAL,
            tracking: 0.05,
            tabular: true,
            color: colors.needle_label,
        }
        .paint(
            (tip.0 - 4., tip.1 + 14.),
            if degrees >= 180. { Anchor::End } else { Anchor::Middle },
            &view,
            window,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each wedge answers to its hour, midnight's on both sides of the top, and the gaps between them to none.
    #[test]
    fn the_wedges_are_where_their_hours_are() {
        for hour in 0..24 {
            let middle = hour as f32 * SLOT;
            for degrees in [middle - 5.6, middle, middle + 5.6] {
                assert_eq!(hour_at(polar(70., degrees)), Some(hour), "{degrees}°");
            }
            assert_eq!(hour_at(polar(70., middle + 7.5)), None);
        }
        assert_eq!(hour_at(polar(39., 0.)), None);
        assert_eq!(hour_at(polar(105., 0.)), None);
    }

    #[test]
    fn the_needle_tells_the_time() {
        assert_eq!(clock(14.5), "14:30");
        assert_eq!(clock(-1.), "23:00");
        // As EasyUI has it, a minute that rounds up to 60 does not take the hour with it.
        assert_eq!(clock(9.999), "09:00");
    }
}
