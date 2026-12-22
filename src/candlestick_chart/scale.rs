// SPDX-FileCopyrightText: 2025 TradingView, Inc. https://www.tradingview.com/
// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The arithmetic of lightweight-charts that EasyUI's Candlestick Chart relies on: where each bar goes on the time
//! scale and how wheel, drag and range shortcuts move it, where each price goes on the price scale, which prices and
//! bars get a label, and how wide candles and volume columns are.

use super::data::{Prepared, civil};

/// `timeScale.minBarSpacing`.
pub(super) const MIN_SPACING: f32 = 1.5;
/// `timeScale.rightOffset`, in bars.
pub(super) const RIGHT_OFFSET: f32 = 4.;
/// The width lightweight-charts keeps for a time label: `(fontSize + 4) * 5 / 8` per character, for 8 characters.
pub(super) const TIME_LABEL_WIDTH: f32 = 70.;

/// The time scale: bars `spacing` apart, the last bar `right_offset` bars left of the right edge of a pane `width`
/// wide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TimeScale {
    pub spacing: f32,
    pub right_offset: f32,
    pub width: f32,
    pub n: usize,
}

impl TimeScale {
    fn base(&self) -> f32 {
        self.n as f32 - 1.
    }

    /// The x of the middle of bar `index` (`indexToCoordinate`).
    pub fn x(&self, index: f32) -> f32 {
        self.width - (self.base() + self.right_offset - index + 0.5) * self.spacing - 1.
    }

    /// `_coordinateToFloatIndex`.
    pub fn float_index(&self, x: f32) -> f32 {
        self.base() + self.right_offset - (self.width - 1. - x) / self.spacing
    }

    /// The bar under `x` (`coordinateToIndex`), which may lie outside the data.
    pub fn index(&self, x: f32) -> i64 {
        let index = (f64::from(self.float_index(x)) * 1e6).round() / 1e6;
        index.ceil() as i64
    }

    /// The visible logical range, `from` and `to` (`getVisibleLogicalRange`).
    pub fn range(&self) -> (f32, f32) {
        let to = self.base() + self.right_offset;
        (to - self.width / self.spacing + 1., to)
    }

    /// The bars at least partly visible, first and last.
    pub fn strict(&self) -> Option<(usize, usize)> {
        if self.n == 0 {
            return None;
        }
        let (from, to) = self.range();
        let first = from.floor().max(0.);
        let last = to.ceil().min(self.base());
        (first <= last).then_some((first as usize, last as usize))
    }

    fn clamp_spacing(&self, spacing: f32) -> f32 {
        let max = (self.width * 0.5).max(MIN_SPACING);
        spacing.clamp(MIN_SPACING, max)
    }

    /// `_correctOffset`: at least two bars stay on screen.
    fn correct(&mut self) {
        let keep = self.n.min(2) as f32;
        let min = -self.base() - 1. + keep;
        let max = self.width / self.spacing - keep;
        if self.right_offset < min {
            self.right_offset = min;
        }
        if self.right_offset > max {
            self.right_offset = max;
        }
    }

    /// `setVisibleLogicalRange`.
    pub fn set_range(&mut self, from: f32, to: f32) {
        self.spacing = self.clamp_spacing(self.width / (to - from + 1.));
        self.right_offset = to - self.base();
        self.correct();
    }

    /// `fitContent`: every bar, and the right offset.
    pub fn fit(&mut self) {
        self.set_range(0., self.base() + RIGHT_OFFSET);
    }

    /// `restoreDefault`: the spacing the chart was made with, and the right offset.
    pub fn restore(&mut self, spacing: f32) {
        self.spacing = self.clamp_spacing(spacing);
        self.right_offset = RIGHT_OFFSET;
        self.correct();
    }

    /// `zoom`: a wheel step of `scale` (from -1 to 1) at `x`, keeping the bar under `x` in place.
    pub fn zoom(&mut self, x: f32, scale: f32) {
        let at = self.float_index(x);
        self.spacing = self.clamp_spacing(self.spacing + scale * self.spacing / 10.);
        self.correct();
        self.right_offset += at - self.float_index(x);
        self.correct();
    }

    /// `scrollTo`: a drag that started at `start_x` with `start_offset` is now at `x`.
    pub fn pan(&mut self, start_x: f32, start_offset: f32, x: f32) {
        self.right_offset = start_offset + (start_x - x) / self.spacing;
        self.correct();
    }

    /// `scaleTo`: a drag on the time axis that started at `start_x` with `start_spacing` is now at `x`.
    pub fn stretch(&mut self, start_x: f32, start_spacing: f32, x: f32) {
        let now = (self.width - x).clamp(0., self.width);
        let start = (self.width - start_x).clamp(0., self.width);
        if now == 0. || start == 0. {
            return;
        }
        self.spacing = self.clamp_spacing(start_spacing * now / start);
        self.correct();
    }

    /// A new pane width, keeping the visible range (`lockVisibleTimeRangeOnResize`).
    pub fn resize(&mut self, width: f32) {
        if self.width > 0. {
            self.spacing *= width / self.width;
        }
        self.width = width;
        self.spacing = self.clamp_spacing(self.spacing);
        self.correct();
    }
}

/// The price scale of the candles or of the volume: `min` to `max` between margins of a pane `height` tall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PriceScale {
    pub min: f64,
    pub max: f64,
    pub height: f32,
    top: f32,
    bottom: f32,
}

impl PriceScale {
    /// `min` to `max` with `scaleMargins` of `top` and `bottom` (fractions of `height`). An empty range is widened
    /// by five times `min_move` on each side.
    pub fn new(min: f64, max: f64, height: f32, (top, bottom): (f32, f32), min_move: f64) -> Self {
        let (min, max) = if min == max {
            (min - 5. * min_move, max + 5. * min_move)
        } else {
            (min, max)
        };
        Self {
            min,
            max,
            height,
            top: top * height,
            bottom: bottom * height,
        }
    }

    fn inner(&self) -> f32 {
        self.height - self.top - self.bottom
    }

    /// `priceToCoordinate`.
    pub fn y(&self, price: f64) -> f32 {
        let fraction = ((price - self.min) / (self.max - self.min)) as f32;
        self.height - 1. - (self.bottom + (self.inner() - 1.) * fraction)
    }

    /// `coordinateToPrice`.
    pub fn price(&self, y: f32) -> f64 {
        let inverted = self.height - 1. - y;
        self.min + f64::from((inverted - self.bottom) / (self.inner() - 1.)) * (self.max - self.min)
    }
}

const EPSILON: f64 = 1e-14;

fn greater_or_equal(a: f64, b: f64) -> bool {
    b - a <= EPSILON
}

/// `PriceTickSpanCalculator.tickSpan`.
fn calculator_span(high: f64, low: f64, max_span: f64, base: f64, integral: [f64; 3]) -> f64 {
    let fractional = [2., 2.5, 2.];
    let min_move = 1. / base;
    let mut span = 10f64.powf((high - low).log10().ceil().max(0.));
    let mut index = 0;
    let mut c = integral[0];
    while greater_or_equal(span, min_move)
        && span > min_move + EPSILON
        && greater_or_equal(span, max_span * c)
        && greater_or_equal(span, 1.)
    {
        span /= c;
        index += 1;
        c = integral[index % 3];
    }
    if span <= min_move + EPSILON {
        span = min_move;
    }
    span = span.max(1.);
    if (span - 1.).abs() < EPSILON {
        index = 0;
        c = fractional[0];
        while greater_or_equal(span, min_move) && span > min_move + EPSILON && greater_or_equal(span, max_span * c) {
            span /= c;
            index += 1;
            c = fractional[index % 3];
        }
    }
    span
}

/// The distance lightweight-charts wants between price labels: 25px (2.5 times the 10px font) at least.
fn tick_span(high: f64, low: f64, height: f32, base: f64) -> f64 {
    let max_span = (high - low) * 25. / f64::from(height);
    [[2., 2.5, 2.], [2., 2., 2.5], [2.5, 2., 2.]]
        .into_iter()
        .map(|integral| calculator_span(high, low, max_span, base, integral))
        .fold(f64::INFINITY, f64::min)
}

/// The prices that get a label and a grid line: round prices across the pane, none closer to its edges than half
/// the font (`entireTextOnly`). `base` is `1 / minMove`.
pub(super) fn price_marks(scale: &PriceScale, base: f64) -> Vec<f64> {
    let top = scale.price(0.);
    let bottom = scale.price(scale.height - 1.);
    let (high, low) = (top.max(bottom), top.min(bottom));
    if high == low || !high.is_finite() || !low.is_finite() {
        return Vec::new();
    }
    let span = tick_span(high, low, scale.height, base);
    let mut rest = high % span;
    if rest < 0. {
        rest += span;
    }
    let (min_y, max_y) = (5., scale.height - 1. - 5.);
    let mut marks = Vec::new();
    let mut previous: Option<f32> = None;
    let start = high - rest;
    let mut k = 0.;
    loop {
        let price = start - k * span;
        k += 1.;
        if price <= low {
            break;
        }
        let y = scale.y(price);
        if previous.is_some_and(|p| (y - p).abs() < 25.) || y < min_y || y > max_y {
            continue;
        }
        marks.push(price);
        previous = Some(y);
    }
    marks
}

/// `TickMarkWeight`: how big a step from the bar before a bar is (a new year, month, day, hour…).
pub(super) mod weight {
    pub const YEAR: u8 = 70;
    pub const MONTH: u8 = 60;
    pub const DAY: u8 = 50;
}

fn weight_by_time(ms: f64, previous: f64) -> u8 {
    let (y, m, d, ..) = civil(ms);
    let (py, pm, pd, ..) = civil(previous);
    if y != py {
        return weight::YEAR;
    }
    if m != pm {
        return weight::MONTH;
    }
    if d != pd {
        return weight::DAY;
    }
    const DIVISORS: [(f64, u8); 8] = [
        (1_000., 10),
        (60_000., 20),
        (300_000., 21),
        (1_800_000., 22),
        (3_600_000., 30),
        (10_800_000., 31),
        (21_600_000., 32),
        (43_200_000., 33),
    ];
    DIVISORS
        .iter()
        .rev()
        .find(|(divisor, _)| (previous / divisor).floor() != (ms / divisor).floor())
        .map_or(0, |(_, weight)| *weight)
}

/// `fillWeightsForPoints`: each bar's weight; the first is guessed from a bar the average step before it.
pub(super) fn weights(bars: &[Prepared]) -> Vec<u8> {
    let n = bars.len();
    let mut weights = vec![weight::DAY; n];
    for i in 1..n {
        weights[i] = weight_by_time(bars[i].time_ms, bars[i - 1].time_ms);
    }
    if n > 1 {
        let seconds = |i: usize| bars[i].time_ms / 1000.;
        let average = ((seconds(n - 1) - seconds(0)) / (n - 1) as f64).ceil();
        weights[0] = weight_by_time(bars[0].time_ms, (seconds(0) - average) * 1000.);
    }
    weights
}

/// `TickMarks._buildMarksImpl`: the bars that get a time label, heaviest first, none closer than
/// `max_indexes_per_mark` bars to another.
pub(super) fn time_marks(weights: &[u8], max_indexes_per_mark: usize) -> Vec<(usize, u8)> {
    let mut distinct: Vec<u8> = weights.to_vec();
    distinct.sort_unstable_by(|a, b| b.cmp(a));
    distinct.dedup();
    let gap = max_indexes_per_mark as f64;
    let mut marks: Vec<(usize, u8)> = Vec::new();
    for weight in distinct {
        let previous = std::mem::take(&mut marks);
        let mut pointer = 0;
        let mut right = f64::INFINITY;
        let mut left = f64::NEG_INFINITY;
        for (index, _) in weights.iter().enumerate().filter(|(_, w)| **w == weight) {
            while pointer < previous.len() {
                let last = previous[pointer].0;
                if last < index {
                    marks.push(previous[pointer]);
                    pointer += 1;
                    left = last as f64;
                    right = f64::INFINITY;
                } else {
                    right = last as f64;
                    break;
                }
            }
            if right - index as f64 >= gap && index as f64 - left >= gap {
                marks.push((index, weight));
                left = index as f64;
            }
        }
        marks.extend_from_slice(&previous[pointer..]);
    }
    marks
}

/// `optimalCandlestickWidth`, in device pixels, made the same parity as the wick (`max(1, floor(dpr))`).
pub(super) fn candle_width(spacing: f32, dpr: f32) -> f32 {
    let width = if (2.5..=4.).contains(&spacing) {
        (3. * dpr).floor()
    } else {
        let coeff = 1. - 0.2 * (spacing.max(4.) - 4.).atan() / (std::f32::consts::PI * 0.5);
        let optimal = (spacing * coeff * dpr).floor().min((spacing * dpr).floor());
        dpr.floor().max(optimal)
    };
    let wick = dpr.floor().max(1.);
    if width >= 2. && (wick % 2.) != (width % 2.) {
        width - 1.
    } else {
        width
    }
}

/// The histogram's column width in device pixels: the spacing less a gap of one CSS pixel.
pub(super) fn column_width(spacing: f32, dpr: f32) -> f32 {
    let gap = if (spacing * dpr).ceil() <= 1. {
        0.
    } else {
        dpr.floor().max(1.)
    };
    ((spacing * dpr).round() - gap).max(1.)
}

/// lightweight-charts' `TextWidthCache` measures a label with the digits 2 to 9 made 0, so that labels of one shape
/// share a width.
pub fn width_key(label: &str) -> String {
    label
        .chars()
        .map(|c| if ('2'..='9').contains(&c) { '0' } else { c })
        .collect()
}

/// The price axis's width for its widest label (`widest`, 0 for none), as lightweight-charts'
/// `PriceAxisWidget.optimalWidth` makes it at `font_size`: the border (1), the tick (5), the inner and outer paddings
/// (`font_size / 12` of the tick each) and 5, rounded up, and up again to an even width.
pub fn price_axis_width(widest: f32, font_size: f32) -> f32 {
    const BORDER: f32 = 1.;
    const TICK: f32 = 5.;
    let padding = font_size / 12. * TICK;
    let widest = if widest > 0. { widest } else { 34. };
    let width = (BORDER + TICK + 2. * padding + 5. + widest).ceil();
    width + width % 2.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scale(n: usize, width: f32) -> TimeScale {
        TimeScale {
            spacing: 8.,
            right_offset: RIGHT_OFFSET,
            width,
            n,
        }
    }

    #[test]
    fn three_months_fill_the_pane() {
        let mut s = scale(420, 728.);
        s.set_range(420. - 66., 419.);
        assert!((s.spacing - 728. / 66.).abs() < 1e-4);
        assert!((s.x(419.) - (728. - s.spacing / 2. - 1.)).abs() < 1e-3);
        assert_eq!(s.index(s.x(400.)), 400);
        assert_eq!(s.strict(), Some((354, 419)));
    }

    #[test]
    fn everything_fits_with_the_right_offset() {
        let mut s = scale(420, 728.);
        s.fit();
        assert!((s.spacing - 728. / 424.).abs() < 1e-4);
        assert_eq!(s.right_offset, RIGHT_OFFSET);
    }

    #[test]
    fn zooming_keeps_the_bar_under_the_pointer() {
        let mut s = scale(420, 728.);
        let before = s.float_index(300.);
        s.zoom(300., 1.);
        assert!((s.spacing - 8.8).abs() < 1e-4);
        assert!((s.float_index(300.) - before).abs() < 1e-3);
    }

    #[test]
    fn at_least_two_bars_stay_on_screen() {
        let mut s = scale(420, 728.);
        s.pan(0., RIGHT_OFFSET, 100_000.);
        assert_eq!(s.right_offset, -418.);
        s.pan(0., RIGHT_OFFSET, -100_000.);
        assert_eq!(s.right_offset, 728. / 8. - 2.);
    }

    #[test]
    fn price_labels_are_round() {
        let s = PriceScale::new(150., 190., 334., (0.08, 0.26), 0.01);
        let marks = price_marks(&s, 100.);
        assert!(marks.len() >= 4);
        assert!(marks.iter().all(|m| ((m / 5.).round() * 5. - m).abs() < 1e-6));
        assert!(marks.windows(2).all(|w| w[0] > w[1]));
    }

    #[test]
    fn heavier_marks_win() {
        // Days 0..10 with a new month at 6: the month mark and days at least 3 bars from every mark.
        let mut weights = vec![weight::DAY; 10];
        weights[6] = weight::MONTH;
        let marks = time_marks(&weights, 3);
        assert_eq!(marks, vec![(0, 50), (3, 50), (6, 60), (9, 50)]);
    }

    #[test]
    fn candles_narrow_as_bars_spread() {
        assert_eq!(candle_width(3., 2.), 6.);
        assert_eq!(candle_width(11., 2.), 16.);
        assert_eq!(candle_width(1.7, 2.), 2.);
        assert_eq!(column_width(11., 2.), 20.);
    }

    #[test]
    fn the_price_axis_is_as_wide_as_on_easyui_site() {
        assert_eq!(width_key("$184.72"), "$100.00");
        // easyui.site measures "$100.00" at 36.296 and lays the axis out 56 wide.
        assert_eq!(price_axis_width(36.296, 10.), 56.);
        assert_eq!(price_axis_width(38.76, 10.), 60.);
        assert_eq!(price_axis_width(0., 10.), 54.);
    }
}
