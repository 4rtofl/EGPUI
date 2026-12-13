//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod button;
mod directional_tooltip;
mod focus_mode;
mod interactive_timeline;
mod intro_loader;
mod loader;
mod morphing_dialog;
mod morphing_shape_loader;
mod notification_bell;
mod notification_stack;
mod orbital_loading_ring;
mod payment_status;
mod peek_card;
mod settle_modal;
mod sheet;
mod smooth_accordion;
mod stack_unfold_panel;
mod undo_toast;
mod unfold_accordion;
mod velocity_toast;

/// A page: EasyUI's name of the component, its slug (easyui.site/components/<slug>), and how to build it.
pub struct Page {
    pub name: &'static str,
    pub slug: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The pages, in the order of EasyUI's names.
pub const PAGES: &[Page] = &[
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "DirectionalTooltip",
        slug: "directional-tooltip",
        build: directional_tooltip::build,
    },
    Page {
        name: "Focus Mode",
        slug: "focus-mode",
        build: focus_mode::build,
    },
    Page {
        name: "Interactive Timeline",
        slug: "interactive-timeline",
        build: interactive_timeline::build,
    },
    Page {
        name: "Intro Loader",
        slug: "intro-loader",
        build: intro_loader::build,
    },
    Page {
        name: "Loader",
        slug: "loader",
        build: loader::build,
    },
    Page {
        name: "Morphing Dialog",
        slug: "morphing-dialog",
        build: morphing_dialog::build,
    },
    Page {
        name: "Morphing Shape Loader",
        slug: "morphing-shape-loader",
        build: morphing_shape_loader::build,
    },
    Page {
        name: "Notification Bell",
        slug: "notification-bell",
        build: notification_bell::build,
    },
    Page {
        name: "Notification Stack",
        slug: "notification-stack",
        build: notification_stack::build,
    },
    Page {
        name: "Orbital Loading Ring",
        slug: "orbital-loading-ring",
        build: orbital_loading_ring::build,
    },
    Page {
        name: "Payment Status",
        slug: "payment-status",
        build: payment_status::build,
    },
    Page {
        name: "Peek Card",
        slug: "peek-card",
        build: peek_card::build,
    },
    Page {
        name: "SettleModal",
        slug: "settle-modal",
        build: settle_modal::build,
    },
    Page {
        name: "Sheet",
        slug: "sheet",
        build: sheet::build,
    },
    Page {
        name: "Smooth Accordion",
        slug: "smooth-accordion",
        build: smooth_accordion::build,
    },
    Page {
        name: "Stack Unfold Panel",
        slug: "stack-unfold-panel",
        build: stack_unfold_panel::build,
    },
    Page {
        name: "Undo Toast",
        slug: "undo-toast",
        build: undo_toast::build,
    },
    Page {
        name: "UnfoldAccordion",
        slug: "unfold-accordion",
        build: unfold_accordion::build,
    },
    Page {
        name: "VelocityToast",
        slug: "velocity-toast",
        build: velocity_toast::build,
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
