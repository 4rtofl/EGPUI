//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod button;
mod combobox;
mod draw_checkbox;
mod expandable_search;
mod form;
mod ios_search_bar;
mod lock_input;
mod otp_input;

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
        name: "Combobox",
        slug: "combobox",
        build: combobox::build,
    },
    Page {
        name: "DrawCheckbox",
        slug: "draw-checkbox",
        build: draw_checkbox::build,
    },
    Page {
        name: "Expandable Search",
        slug: "expandable-search",
        build: expandable_search::build,
    },
    Page {
        name: "Form",
        slug: "form",
        build: form::build,
    },
    Page {
        name: "iOS-style Search Bar",
        slug: "ios-search-bar",
        build: ios_search_bar::build,
    },
    Page {
        name: "LockInput",
        slug: "lock-input",
        build: lock_input::build,
    },
    Page {
        name: "OTP Input",
        slug: "otp-input",
        build: otp_input::build,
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
