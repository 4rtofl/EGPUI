//! EasyUI's `chart-demo-data.ts`: the data its chart demos draw, made the same way (the same seeded random numbers).

#![allow(dead_code)]

use egpui::{BarDatum, BarSeries};

/// `rng`: mulberry32, as EasyUI's demos seed it.
pub fn rng(seed: u32) -> impl FnMut() -> f64 {
    let mut seed = seed;
    move || {
        seed = seed.wrapping_add(0x6d2b_79f5);
        let mut t = (seed ^ (seed >> 15)).wrapping_mul(1 | seed);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.
    }
}

/// JavaScript's `Math.round`.
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub const DAY_MS: f64 = 86_400_000.;

pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `CHART_BARS`
pub fn chart_bars() -> Vec<BarDatum> {
    MONTHS
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let i = i as f64;
            BarDatum::new(*label)
                .value("web", js_round(2400. + i * 140. + (i * 1.3).sin() * 520.))
                .value("mobile", js_round(1700. + i * 190. + (i * 0.9).cos() * 380.))
                .value("api", js_round(900. + i * 120. + (i * 2.1).sin() * 260.))
        })
        .collect()
}

/// `CHART_SERIES`
pub fn chart_series() -> Vec<BarSeries> {
    vec![
        BarSeries::new("web", "Web"),
        BarSeries::new("mobile", "Mobile"),
        BarSeries::new("api", "API"),
    ]
}

/// `CHART_DONUT`
pub fn chart_donut() -> Vec<egpui::DonutDatum> {
    use egpui::DonutDatum;
    vec![
        DonutDatum::new("Compute", 5240.),
        DonutDatum::new("Storage", 3180.),
        DonutDatum::new("Bandwidth", 2260.),
        DonutDatum::new("Databases", 1610.),
    ]
}
