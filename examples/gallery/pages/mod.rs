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
mod butterfly;
mod button;
mod circular_orbit;
mod combobox;
mod cursor_follower;
mod drag_to_confirm;
mod draw_checkbox;
mod evil_eye;
mod expandable_search;
mod form;
mod glitch_text;
mod ios_search_bar;
mod liquid_ripple_button;
mod liquid_toggle;
mod lock_input;
mod magnetic_button;
mod meteors;
mod morphing_blob;
mod morphing_button;
mod morphing_icon;
mod neon_edge_button;
mod nimbu_mirchi;
mod origin_dropdown;
mod otp_input;
mod press_button;
mod rainbow_button;
mod scrollvelocitytext;
mod skeleton;
mod split_button;
mod spring_select;
mod stretch_switch;
mod text_scramble_decoder;
mod thinking_orb;
mod torque_dial;
mod typewriter_button;
mod wave_transition;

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
        name: "Butterfly",
        slug: "butterfly",
        build: butterfly::build,
    },
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "Circular Orbit",
        slug: "circular-orbit",
        build: circular_orbit::build,
    },
    Page {
        name: "Combobox",
        slug: "combobox",
        build: combobox::build,
    },
    Page {
        name: "Cursor Follower",
        slug: "cursor-follower",
        build: cursor_follower::build,
    },
    Page {
        name: "Drag to Confirm",
        slug: "drag-to-confirm",
        build: drag_to_confirm::build,
    },
    Page {
        name: "DrawCheckbox",
        slug: "draw-checkbox",
        build: draw_checkbox::build,
    },
    Page {
        name: "Evil Eye",
        slug: "evil-eye",
        build: evil_eye::build,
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
        name: "Glitch Text",
        slug: "glitch-text",
        build: glitch_text::build,
    },
    Page {
        name: "iOS-style Search Bar",
        slug: "ios-search-bar",
        build: ios_search_bar::build,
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
        name: "LockInput",
        slug: "lock-input",
        build: lock_input::build,
    },
    Page {
        name: "Magnetic Button",
        slug: "magnetic-button",
        build: magnetic_button::build,
    },
    Page {
        name: "Meteors",
        slug: "meteors",
        build: meteors::build,
    },
    Page {
        name: "Morphing Blob",
        slug: "morphing-blob",
        build: morphing_blob::build,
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
        name: "Nimbu Mirchi",
        slug: "nimbu-mirchi",
        build: nimbu_mirchi::build,
    },
    Page {
        name: "OriginDropdown",
        slug: "origin-dropdown",
        build: origin_dropdown::build,
    },
    Page {
        name: "OTP Input",
        slug: "otp-input",
        build: otp_input::build,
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
        name: "Scroll Velocity Text",
        slug: "scrollvelocitytext",
        build: scrollvelocitytext::build,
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
        name: "Text Scramble Decoder",
        slug: "text-scramble-decoder",
        build: text_scramble_decoder::build,
    },
    Page {
        name: "Thinking Orb",
        slug: "thinking-orb",
        build: thinking_orb::build,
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
    Page {
        name: "Wave Transition",
        slug: "wave-transition",
        build: wave_transition::build,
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
