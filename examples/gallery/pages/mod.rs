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
mod chat;
mod circular_orbit;
mod code_snippet_deck;
mod combobox;
mod command_menu;
mod cursor_follower;
mod directional_tooltip;
mod drag_to_confirm;
mod draw_checkbox;
mod evil_eye;
mod expandable_search;
mod faq;
mod focus_mode;
mod form;
mod glitch_text;
mod interactive_timeline;
mod intro_loader;
mod ios_search_bar;
mod liquid_ripple_button;
mod liquid_toggle;
mod loader;
mod lock_input;
mod magnetic_button;
mod meteors;
mod model_picker;
mod morphing_blob;
mod morphing_button;
mod morphing_dialog;
mod morphing_icon;
mod morphing_shape_loader;
mod neon_edge_button;
mod nimbu_mirchi;
mod notification_bell;
mod notification_stack;
mod orbital_loading_ring;
mod origin_dropdown;
mod otp_input;
mod payment_status;
mod peek_card;
mod press_button;
mod prompt_input;
mod rainbow_button;
mod scrollvelocitytext;
mod settle_modal;
mod sheet;
mod skeleton;
mod smart_comparison;
mod smooth_accordion;
mod split_button;
mod spotlight_search;
mod spring_select;
mod stack_unfold_panel;
mod stretch_switch;
mod text_scramble_decoder;
mod thinking_orb;
mod torque_dial;
mod typewriter_button;
mod undo_toast;
mod unfold_accordion;
mod velocity_toast;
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
        name: "Chat",
        slug: "chat",
        build: chat::build,
    },
    Page {
        name: "Circular Orbit",
        slug: "circular-orbit",
        build: circular_orbit::build,
    },
    Page {
        name: "Code Snippet Deck",
        slug: "code-snippet-deck",
        build: code_snippet_deck::build,
    },
    Page {
        name: "Combobox",
        slug: "combobox",
        build: combobox::build,
    },
    Page {
        name: "Command Menu",
        slug: "command-menu",
        build: command_menu::build,
    },
    Page {
        name: "Cursor Follower",
        slug: "cursor-follower",
        build: cursor_follower::build,
    },
    Page {
        name: "DirectionalTooltip",
        slug: "directional-tooltip",
        build: directional_tooltip::build,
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
        name: "FAQ",
        slug: "faq",
        build: faq::build,
    },
    Page {
        name: "Focus Mode",
        slug: "focus-mode",
        build: focus_mode::build,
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
        name: "Loader",
        slug: "loader",
        build: loader::build,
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
        name: "Model Picker",
        slug: "model-picker",
        build: model_picker::build,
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
        name: "Morphing Dialog",
        slug: "morphing-dialog",
        build: morphing_dialog::build,
    },
    Page {
        name: "Morphing Icon",
        slug: "morphing-icon",
        build: morphing_icon::build,
    },
    Page {
        name: "Morphing Shape Loader",
        slug: "morphing-shape-loader",
        build: morphing_shape_loader::build,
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
        name: "PressButton",
        slug: "press-button",
        build: press_button::build,
    },
    Page {
        name: "Prompt Input",
        slug: "prompt-input",
        build: prompt_input::build,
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
        name: "Skeleton",
        slug: "skeleton",
        build: skeleton::build,
    },
    Page {
        name: "Smart Comparison",
        slug: "smart-comparison",
        build: smart_comparison::build,
    },
    Page {
        name: "Smooth Accordion",
        slug: "smooth-accordion",
        build: smooth_accordion::build,
    },
    Page {
        name: "Split Button",
        slug: "split-button",
        build: split_button::build,
    },
    Page {
        name: "Spotlight Search",
        slug: "spotlight-search",
        build: spotlight_search::build,
    },
    Page {
        name: "SpringSelect",
        slug: "spring-select",
        build: spring_select::build,
    },
    Page {
        name: "Stack Unfold Panel",
        slug: "stack-unfold-panel",
        build: stack_unfold_panel::build,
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
