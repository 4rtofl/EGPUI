//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod alert;
mod avatar_stack;
mod badge;
mod book_call_button;
mod branching_submenu;
mod button;
mod drag_to_confirm;
mod liquid_ripple_button;
mod liquid_toggle;
mod magnetic_button;
mod morphing_button;
mod morphing_icon;
mod neon_edge_button;
mod origin_dropdown;
mod press_button;
mod rainbow_button;
mod skeleton;
mod split_button;
mod spring_select;
mod stretch_switch;
mod torque_dial;
mod typewriter_button;

/// A page: EasyUI's name of the component, its slug (easyui.site/components/<slug>), and how to build it.
pub struct Page {
    pub name: &'static str,
    pub slug: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The pages, in the order of EasyUI's names.
pub const PAGES: &[Page] = &[
    Page {
        name: "Alert",
        slug: "alert",
        build: alert::build,
    },
    Page {
        name: "Avatar Stack",
        slug: "avatar-stack",
        build: avatar_stack::build,
    },
    Page {
        name: "Badge",
        slug: "badge",
        build: badge::build,
    },
    Page {
        name: "Book Call Button",
        slug: "book-call-button",
        build: book_call_button::build,
    },
    Page {
        name: "Branching Submenu",
        slug: "branching-submenu",
        build: branching_submenu::build,
    },
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "Drag to Confirm",
        slug: "drag-to-confirm",
        build: drag_to_confirm::build,
    },
    Page {
        name: "Liquid Ripple Button",
        slug: "liquid-ripple-button",
        build: liquid_ripple_button::build,
    },
    Page {
        name: "Liquid Toggle",
        slug: "liquid-toggle",
        build: liquid_toggle::build,
    },
    Page {
        name: "Magnetic Button",
        slug: "magnetic-button",
        build: magnetic_button::build,
    },
    Page {
        name: "Morphing Button",
        slug: "morphing-button",
        build: morphing_button::build,
    },
    Page {
        name: "Morphing Icon",
        slug: "morphing-icon",
        build: morphing_icon::build,
    },
    Page {
        name: "Neon Edge Button",
        slug: "neon-edge-button",
        build: neon_edge_button::build,
    },
    Page {
        name: "OriginDropdown",
        slug: "origin-dropdown",
        build: origin_dropdown::build,
    },
    Page {
        name: "PressButton",
        slug: "press-button",
        build: press_button::build,
    },
    Page {
        name: "Rainbow Button",
        slug: "rainbow-button",
        build: rainbow_button::build,
    },
    Page {
        name: "Skeleton",
        slug: "skeleton",
        build: skeleton::build,
    },
    Page {
        name: "Split Button",
        slug: "split-button",
        build: split_button::build,
    },
    Page {
        name: "SpringSelect",
        slug: "spring-select",
        build: spring_select::build,
    },
    Page {
        name: "StretchSwitch",
        slug: "stretch-switch",
        build: stretch_switch::build,
    },
    Page {
        name: "Torque Dial",
        slug: "torque-dial",
        build: torque_dial::build,
    },
    Page {
        name: "Typewriter Button",
        slug: "typewriter-button",
        build: typewriter_button::build,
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
