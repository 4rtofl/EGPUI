//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod activity_heatmap;
mod bar_chart;
mod button;
mod candlestick_chart;
mod chart_demo_data;
mod donut_chart;
mod earnings;
mod funnel_chart;
mod interactive_area_chart;
mod live_line_chart;
mod metric_hud;
mod stat_card;
mod traffic_card;
mod wallet_balance;

/// A page: EasyUI's name of the component, its slug (easyui.site/components/<slug>), and how to build it.
pub struct Page {
    pub name: &'static str,
    pub slug: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The pages, in the order of EasyUI's names.
pub const PAGES: &[Page] = &[
    Page {
        name: "Activity Heatmap",
        slug: "activity-heatmap",
        build: activity_heatmap::build,
    },
    Page {
        name: "Bar Chart",
        slug: "bar-chart",
        build: bar_chart::build,
    },
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "Candlestick Chart",
        slug: "candlestick-chart",
        build: candlestick_chart::build,
    },
    Page {
        name: "Donut Chart",
        slug: "donut-chart",
        build: donut_chart::build,
    },
    Page {
        name: "Earnings",
        slug: "earnings",
        build: earnings::build,
    },
    Page {
        name: "Funnel Chart",
        slug: "funnel-chart",
        build: funnel_chart::build,
    },
    Page {
        name: "Interactive Area Chart",
        slug: "interactive-area-chart",
        build: interactive_area_chart::build,
    },
    Page {
        name: "Live Line Chart",
        slug: "live-line-chart",
        build: live_line_chart::build,
    },
    Page {
        name: "Metric HUD",
        slug: "metric-hud",
        build: metric_hud::build,
    },
    Page {
        name: "Stat Card",
        slug: "stat-card",
        build: stat_card::build,
    },
    Page {
        name: "Traffic Card",
        slug: "traffic-card",
        build: traffic_card::build,
    },
    Page {
        name: "Wallet Balance",
        slug: "wallet-balance",
        build: wallet_balance::build,
    },
];

/// A titled part of a page.
pub fn section(title: &'static str, cx: &App, content: impl IntoElement) -> impl IntoElement {
    let theme: &Theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().text_sm().text_color(theme.text_muted).child(title))
        .child(content)
}

/// Things in a row that wraps.
pub fn row(items: impl IntoIterator<Item = impl IntoElement>) -> impl IntoElement {
    div().flex().flex_wrap().items_center().gap_3().children(items)
}

/// The column the sections of a page stack in.
pub fn page() -> gpui::Div {
    div().flex().flex_col().gap_8()
}
