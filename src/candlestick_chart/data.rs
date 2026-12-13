//! The bars of a [`super::CandlestickChart`]: their types, EasyUI's sample data, and the checks the bars go
//! through before they are drawn.

use gpui::SharedString;

use crate::chart::{MONTHS, WEEKDAYS, civil_from_days, days_from_civil, js_round, weekday};

const DAY_MS: f64 = 86_400_000.;

/// When a [`CandlestickBar`] happened: a day (`YYYY-MM-DD`), or a UNIX time in seconds for intraday data.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CandlestickTime {
    /// A day, `YYYY-MM-DD` (an ISO 8601 date and time is read too).
    Date(SharedString),
    /// Seconds since the epoch (milliseconds are recognised and divided down).
    Timestamp(f64),
}

impl From<&str> for CandlestickTime {
    fn from(date: &str) -> Self {
        Self::Date(date.to_string().into())
    }
}

impl From<String> for CandlestickTime {
    fn from(date: String) -> Self {
        Self::Date(date.into())
    }
}

impl From<SharedString> for CandlestickTime {
    fn from(date: SharedString) -> Self {
        Self::Date(date)
    }
}

impl From<f64> for CandlestickTime {
    fn from(seconds: f64) -> Self {
        Self::Timestamp(seconds)
    }
}

impl From<i64> for CandlestickTime {
    fn from(seconds: i64) -> Self {
        Self::Timestamp(seconds as f64)
    }
}

/// An OHLCV bar.
#[derive(Clone, Debug, PartialEq)]
pub struct CandlestickBar {
    /// When it happened.
    pub time: CandlestickTime,
    /// The first price.
    pub open: f64,
    /// The highest price.
    pub high: f64,
    /// The lowest price.
    pub low: f64,
    /// The last price.
    pub close: f64,
    /// The volume traded.
    pub volume: Option<f64>,
}

impl CandlestickBar {
    /// A bar with no volume.
    pub fn new(time: impl Into<CandlestickTime>, open: f64, high: f64, low: f64, close: f64) -> Self {
        Self {
            time: time.into(),
            open,
            high,
            low,
            close,
            volume: None,
        }
    }

    /// The volume traded.
    pub fn volume(mut self, volume: f64) -> Self {
        self.volume = Some(volume);
        self
    }
}

/// A range shortcut of a [`super::CandlestickChart`]: the most recent `bars` (all of them when `None`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandlestickTimeframe {
    /// The label on its button (`3M`).
    pub label: SharedString,
    /// The number of most recent bars shown, or `None` for all of them.
    pub bars: Option<usize>,
}

impl CandlestickTimeframe {
    /// A shortcut to the most recent `bars`, or all of them when `None`.
    pub fn new(label: impl Into<SharedString>, bars: Option<usize>) -> Self {
        Self {
            label: label.into(),
            bars,
        }
    }
}

/// `DEFAULT_CANDLESTICK_TIMEFRAMES`: 1M, 3M, 6M, 1Y and All.
pub fn default_candlestick_timeframes() -> Vec<CandlestickTimeframe> {
    vec![
        CandlestickTimeframe::new("1M", Some(22)),
        CandlestickTimeframe::new("3M", Some(66)),
        CandlestickTimeframe::new("6M", Some(132)),
        CandlestickTimeframe::new("1Y", Some(252)),
        CandlestickTimeframe::new("All", None),
    ]
}

fn round_price(value: f64) -> f64 {
    js_round(value * 100.) / 100.
}

/// `SAMPLE_CANDLESTICK_DATA`: 420 trading days of made-up daily bars, to Friday, Nov 20 2026, closing at 184.72.
pub fn sample_candlestick_data() -> Vec<CandlestickBar> {
    let end = days_from_civil(2026, 11, 20);
    let mut days = Vec::with_capacity(420);
    let mut cursor = end;
    while days.len() < 420 {
        let day = weekday(cursor);
        if day != 0 && day != 6 {
            days.push(cursor);
        }
        cursor -= 1;
    }
    days.reverse();

    let mut random = crate::canvas_2d::mulberry32(0x51f2a9);
    let mut previous_close = 128.4;
    let mut raw: Vec<(i64, f64, f64, f64, f64, f64)> = days
        .iter()
        .enumerate()
        .map(|(index, day)| {
            let gap = (random() - 0.5) * 0.007;
            let open = previous_close * (1. + gap);
            let i = index as f64;
            let cycle = (i / 26.).sin() * 0.0008 + (i / 8.).sin() * 0.00035;
            let shock = if random() < 0.024 {
                (if random() < 0.55 { -1. } else { 1. }) * (0.024 + random() * 0.02)
            } else {
                0.
            };
            let close = open * (1. + 0.0008 + cycle + (random() - 0.5) * 0.02 + shock);
            let high = open.max(close) * (1. + random() * 0.011);
            let low = open.min(close) * (1. - random() * 0.011);
            let range = (high - low) / open.max(1.);
            let volume = js_round(
                27_000_000. * (0.62 + random() * 0.82 + range * 9.)
                    + if shock != 0. { 18_000_000. * random() } else { 0. },
            );
            previous_close = close;
            (*day, open, high, low, close, volume)
        })
        .collect();

    // EasyUI finishes on a confident green session.
    let n = raw.len();
    let final_previous = raw[n - 2].4;
    let final_open = final_previous * 1.003;
    let final_close = final_previous * 1.014;
    raw[n - 1] = (
        raw[n - 1].0,
        final_open,
        final_close * 1.004,
        final_open * 0.996,
        final_close,
        42_300_000.,
    );

    let scale = 184.72 / raw[n - 1].4;
    raw.iter()
        .map(|&(day, open, high, low, close, volume)| {
            let open = round_price(open * scale);
            let close = round_price(close * scale);
            CandlestickBar::new(
                iso_date(day),
                open,
                round_price((high * scale).max(open).max(close)),
                round_price((low * scale).min(open).min(close)),
                close,
            )
            .volume(volume)
        })
        .collect()
}

fn iso_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// A bar that passed the checks, with its time in milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Prepared {
    pub time_ms: f64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub source: CandlestickBar,
}

/// Reads `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS[.sss]][Z]` as milliseconds since the epoch (UTC).
fn parse_iso(input: &str) -> Option<(f64, bool)> {
    let bytes = input.as_bytes();
    let digits = |range: std::ops::Range<usize>| -> Option<i64> {
        let part = input.get(range)?;
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
    };
    if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let (y, m, d) = (digits(0..4)?, digits(5..7)?, digits(8..10)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let day_ms = days_from_civil(y, m as u32, d as u32) as f64 * DAY_MS;
    if bytes.len() == 10 {
        return Some((day_ms, true));
    }
    if bytes[10] != b'T' && bytes[10] != b' ' {
        return None;
    }
    let rest = input[11..].trim_end_matches('Z');
    let mut parts = rest.split(':');
    let hours: f64 = parts.next()?.parse().ok()?;
    let minutes: f64 = parts.next()?.parse().ok()?;
    let seconds: f64 = parts.next().map_or(Some(0.), |s| s.parse().ok())?;
    Some((day_ms + ((hours * 60. + minutes) * 60. + seconds) * 1000., false))
}

/// `normalizeTime`: the key a bar is told apart by, and its time in milliseconds.
fn normalize_time(time: &CandlestickTime) -> Option<(String, f64)> {
    match time {
        CandlestickTime::Timestamp(value) => {
            if !value.is_finite() || *value < 0. {
                return None;
            }
            let seconds = if *value > 100_000_000_000. {
                (value / 1000.).floor()
            } else {
                value.floor()
            };
            Some((format!("{seconds}"), seconds * 1000.))
        }
        CandlestickTime::Date(text) => {
            let input = text.trim();
            let (ms, day_only) = parse_iso(input)?;
            if day_only {
                Some((input.to_string(), ms))
            } else {
                let seconds = (ms / 1000.).floor();
                Some((format!("{seconds}"), seconds * 1000.))
            }
        }
    }
}

/// `prepareCandlestickData`: drops bars with a bad time or price, keeps the last of two bars at the same time,
/// widens `high`/`low` to cover `open` and `close`, and sorts by time.
pub(super) fn prepare(data: &[CandlestickBar]) -> Vec<Prepared> {
    let mut keys: Vec<String> = Vec::new();
    let mut bars: Vec<Prepared> = Vec::new();
    for bar in data {
        let Some((key, time_ms)) = normalize_time(&bar.time) else {
            continue;
        };
        let (open, high, low, close) = (bar.open, bar.high, bar.low, bar.close);
        if ![open, high, low, close].iter().all(|v| v.is_finite() && *v > 0.) {
            continue;
        }
        let safe_high = high.max(open).max(close);
        let safe_low = low.min(open).min(close);
        if !safe_high.is_finite() || !safe_low.is_finite() || safe_low <= 0. {
            continue;
        }
        let volume = bar.volume.filter(|v| v.is_finite() && *v > 0.).unwrap_or(0.);
        let prepared = Prepared {
            time_ms,
            open,
            high: safe_high,
            low: safe_low,
            close,
            volume,
            source: bar.clone(),
        };
        // A `Map.set` on a key already there replaces the value where it stands.
        match keys.iter().position(|k| *k == key) {
            Some(i) => bars[i] = prepared,
            None => {
                keys.push(key);
                bars.push(prepared);
            }
        }
    }
    bars.sort_by(|a, b| a.time_ms.total_cmp(&b.time_ms));
    bars
}

/// The date and time of `ms` (UTC): year, month (1–12), day, weekday (0 = Sunday), hours, minutes.
pub(super) fn civil(ms: f64) -> (i64, u32, u32, usize, u32, u32) {
    let days = (ms / DAY_MS).floor() as i64;
    let (y, m, d) = civil_from_days(days);
    let minutes = ((ms - days as f64 * DAY_MS) / 60_000.).floor() as u32;
    (y, m, d, weekday(days), minutes / 60, minutes % 60)
}

/// `{ month: "short", day: "numeric", year: "numeric" }` in en-US: `Nov 20, 2026`.
pub(super) fn short_date(ms: f64) -> String {
    let (y, m, d, ..) = civil(ms);
    format!("{} {d}, {y}", MONTHS[m as usize - 1])
}

/// The tooltip's date: `Fri, Nov 20, 2026`, with `, 09:30 AM` when times are shown.
pub(super) fn tooltip_date(ms: f64, time_visible: bool) -> String {
    let (y, m, d, wd, h, min) = civil(ms);
    let date = format!("{}, {} {d}, {y}", WEEKDAYS[wd], MONTHS[m as usize - 1]);
    if !time_visible {
        return date;
    }
    let (hour, half) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!("{date}, {hour:02}:{min:02} {half}")
}

/// The crosshair's label on the time axis: lightweight-charts' `dd MMM 'yy`, with `HH:mm` when times are shown.
pub(super) fn crosshair_date(ms: f64, time_visible: bool) -> String {
    let (y, m, d, _, h, min) = civil(ms);
    let date = format!("{d:02} {} '{:02}", MONTHS[m as usize - 1], y.rem_euclid(100));
    if time_visible {
        format!("{date} {h:02}:{min:02}")
    } else {
        date
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_ends_where_easyui_ends() {
        let data = sample_candlestick_data();
        assert_eq!(data.len(), 420);
        let last = data.last().unwrap();
        assert_eq!(last.time, CandlestickTime::from("2026-11-20"));
        assert_eq!(last.close, 184.72);
        assert_eq!(last.volume, Some(42_300_000.));
        // Rows of EasyUI's own `SAMPLE_CANDLESTICK_DATA`, run in Node.
        let first = &data[0];
        assert_eq!(first.time, CandlestickTime::from("2025-04-14"));
        assert_eq!(
            (first.open, first.high, first.low, first.close),
            (210.02, 212.47, 207.96, 211.88)
        );
        assert_eq!(first.volume, Some(30_408_474.));
        let middle = &data[199];
        assert_eq!(
            (middle.open, middle.high, middle.low, middle.close),
            (197.6, 200.54, 197.59, 199.49)
        );
        assert!(
            data.iter()
                .all(|bar| bar.low <= bar.open.min(bar.close) && bar.high >= bar.open.max(bar.close))
        );
    }

    #[test]
    fn bad_rows_are_dropped_and_repeats_replaced() {
        let bars = prepare(&[
            CandlestickBar::new("2026-01-03", 2., 3., 1., 2.5),
            CandlestickBar::new("2026-01-02", 2., 1., 3., 2.5),
            CandlestickBar::new("2026-01-03", 4., 5., 3., 4.5),
            CandlestickBar::new("nope", 2., 3., 1., 2.5),
            CandlestickBar::new(-5i64, 2., 3., 1., 2.5),
            CandlestickBar::new("2026-01-04", 0., 3., 1., 2.5),
        ]);
        assert_eq!(bars.len(), 2);
        assert_eq!((bars[0].high, bars[0].low), (2.5, 2.));
        assert_eq!(bars[1].open, 4.);
    }

    #[test]
    fn dates_read_as_easyui_writes_them() {
        let ms = days_from_civil(2026, 10, 9) as f64 * DAY_MS + 9.5 * 3_600_000.;
        assert_eq!(short_date(ms), "Oct 9, 2026");
        assert_eq!(tooltip_date(ms, false), "Fri, Oct 9, 2026");
        assert_eq!(tooltip_date(ms, true), "Fri, Oct 9, 2026, 09:30 AM");
        assert_eq!(crosshair_date(ms, false), "09 Oct '26");
        assert_eq!(parse_iso("2026-10-09T09:30:00Z"), Some((ms, false)));
    }
}
