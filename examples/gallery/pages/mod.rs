//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod animated_tabs;
mod breadcrumb;
mod button;
mod dynamic_island;
mod floating_action_dock;
mod glass_navbar;
mod gooey_menu;
mod hamburger_menu;
mod morphing_mega_menu;
mod pill_navigation;
mod product_tour;
mod scroll_progress_nav;
mod sidebar;
mod slide_pagination;
mod small_floating_dock;
mod stepper;
mod sticky_pages;

/// A page: EasyUI's name of the component, its slug (easyui.site/components/<slug>), and how to build it.
pub struct Page {
    pub name: &'static str,
    pub slug: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The pages, in the order of EasyUI's names.
pub const PAGES: &[Page] = &[
    Page {
        name: "Animated Tabs",
        slug: "animated-tabs",
        build: animated_tabs::build,
    },
    Page {
        name: "Breadcrumb",
        slug: "breadcrumb",
        build: breadcrumb::build,
    },
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "Dynamic Island",
        slug: "dynamic-island",
        build: dynamic_island::build,
    },
    Page {
        name: "Floating Action Dock",
        slug: "floating-action-dock",
        build: floating_action_dock::build,
    },
    Page {
        name: "Glass Navbar",
        slug: "glass-navbar",
        build: glass_navbar::build,
    },
    Page {
        name: "Gooey Menu",
        slug: "gooey-menu",
        build: gooey_menu::build,
    },
    Page {
        name: "Hamburger Menu",
        slug: "hamburger-menu",
        build: hamburger_menu::build,
    },
    Page {
        name: "Morphing Mega Menu",
        slug: "morphing-mega-menu",
        build: morphing_mega_menu::build,
    },
    Page {
        name: "Pill Navigation",
        slug: "pill-navigation",
        build: pill_navigation::build,
    },
    Page {
        name: "Product Tour",
        slug: "product-tour",
        build: product_tour::build,
    },
    Page {
        name: "Scroll Progress Navigation",
        slug: "scroll-progress-nav",
        build: scroll_progress_nav::build,
    },
    Page {
        name: "Sidebar",
        slug: "sidebar",
        build: sidebar::build,
    },
    Page {
        name: "SlidePagination",
        slug: "slide-pagination",
        build: slide_pagination::build,
    },
    Page {
        name: "Small Floating Dock",
        slug: "small-floating-dock",
        build: small_floating_dock::build,
    },
    Page {
        name: "Stepper",
        slug: "stepper",
        build: stepper::build,
    },
    Page {
        name: "Sticky Pages",
        slug: "sticky-pages",
        build: sticky_pages::build,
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
