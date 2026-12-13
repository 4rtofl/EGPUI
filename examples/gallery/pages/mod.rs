//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod airport_matrix_clock;
mod animated_number;
mod batch_gesture_tray;
mod button;
mod density_lens;
mod dependency_trace;
mod depth_corridor;
mod expandable_data_row;
mod not_found;
mod payment_receipt_printer;
mod pricing;
mod pull_to_refresh;
mod recovery_ledger;
mod selection_basket;
mod wallet_card;

/// A page: EasyUI's name of the component, its slug (easyui.site/components/<slug>), and how to build it.
pub struct Page {
    pub name: &'static str,
    pub slug: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The pages, in the order of EasyUI's names.
pub const PAGES: &[Page] = &[
    Page {
        name: "Airport Matrix Clock",
        slug: "airport-matrix-clock",
        build: airport_matrix_clock::build,
    },
    Page {
        name: "Animated Number Morph",
        slug: "animated-number",
        build: animated_number::build,
    },
    Page {
        name: "Batch Gesture Tray",
        slug: "batch-gesture-tray",
        build: batch_gesture_tray::build,
    },
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "Density Lens",
        slug: "density-lens",
        build: density_lens::build,
    },
    Page {
        name: "Dependency Trace",
        slug: "dependency-trace",
        build: dependency_trace::build,
    },
    Page {
        name: "Depth Corridor",
        slug: "depth-corridor",
        build: depth_corridor::build,
    },
    Page {
        name: "Expandable Data Row",
        slug: "expandable-data-row",
        build: expandable_data_row::build,
    },
    Page {
        name: "Not Found",
        slug: "not-found",
        build: not_found::build,
    },
    Page {
        name: "Payment Receipt Printer",
        slug: "payment-receipt-printer",
        build: payment_receipt_printer::build,
    },
    Page {
        name: "Pricing",
        slug: "pricing",
        build: pricing::build,
    },
    Page {
        name: "Pull to Refresh",
        slug: "pull-to-refresh",
        build: pull_to_refresh::build,
    },
    Page {
        name: "Recovery Ledger",
        slug: "recovery-ledger",
        build: recovery_ledger::build,
    },
    Page {
        name: "Selection Basket",
        slug: "selection-basket",
        build: selection_basket::build,
    },
    Page {
        name: "Wallet Card",
        slug: "wallet-card",
        build: wallet_card::build,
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
