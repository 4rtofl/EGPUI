//! [EasyUI](https://easyui.site)'s components, rebuilt for [GPUI](https://www.gpui.rs/).
//!
//! Each EasyUI component is a module named after it (`button` for Button, `smooth_accordion` for Smooth
//! Accordion), and its main type is also at the crate's root.
//!
//! Before opening a window, call [`init`] (EasyUI's fonts), and give GPUI [`Assets`] (Lucide's icons):
//!
//! ```no_run
//! gpui::Application::new().with_assets(egpui::Assets).run(|cx: &mut gpui::App| {
//!     egpui::init(cx);
//!     // open the window
//! });
//! ```
//!
//! The components read their colors from the [`Theme`] set as GPUI's global, and fall back to EasyUI's dark palette
//! when none is set. To use the light palette, or colors of your own:
//!
//! ```no_run
//! # fn setup(cx: &mut gpui::App) {
//! cx.set_global(egpui::Theme::light());
//! # }
//! ```
#![warn(missing_docs)]

mod assets;
pub mod icon;
mod icon_names;
pub mod motion;
pub mod tailwind;
pub mod theme;

pub mod activity_heatmap;
pub mod bar_chart;
pub mod button;
pub mod candlestick_chart;
pub mod chart;
pub mod donut_chart;
pub mod earnings;
pub mod funnel_chart;
pub mod interactive_area_chart;
pub mod live_line_chart;
pub mod metric_hud;
pub mod stat_card;
pub mod traffic_card;
pub mod wallet_balance;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use activity_heatmap::{ActivityHeatmap, HeatDay, HeatmapMode, WeekStart};
pub use bar_chart::{BarChart, BarChartVariant, BarDatum, BarSeries};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use candlestick_chart::{
    CandlestickBar, CandlestickChart, CandlestickChartTheme, CandlestickTime, CandlestickTimeframe,
};
pub use donut_chart::{DonutChart, DonutChartVariant, DonutDatum};
pub use earnings::{Earnings, EarningsPayout, EarningsPeriod, EarningsSource};
pub use funnel_chart::{FunnelChart, FunnelStage};
pub use interactive_area_chart::{ChartPoint, InteractiveAreaChart};
pub use live_line_chart::{LiveLineChart, LivePush};
pub use metric_hud::{MetricDelta, MetricHUD, MetricItem, MetricStatus, MetricTrend};
pub use stat_card::{GoodWhen, StatCard, StatGrid};
pub use traffic_card::{TrafficCard, TrafficChannel, TrafficPoint, TrafficRange};
pub use wallet_balance::{WalletAccount, WalletBalance};
