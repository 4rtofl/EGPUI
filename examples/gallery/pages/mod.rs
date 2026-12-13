//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod butterfly;
mod button;
mod circular_orbit;
mod cursor_follower;
mod evil_eye;
mod glitch_text;
mod meteors;
mod morphing_blob;
mod nimbu_mirchi;
mod scrollvelocitytext;
mod text_scramble_decoder;
mod thinking_orb;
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
        name: "Cursor Follower",
        slug: "cursor-follower",
        build: cursor_follower::build,
    },
    Page {
        name: "Evil Eye",
        slug: "evil-eye",
        build: evil_eye::build,
    },
    Page {
        name: "Glitch Text",
        slug: "glitch-text",
        build: glitch_text::build,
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
        name: "Nimbu Mirchi",
        slug: "nimbu-mirchi",
        build: nimbu_mirchi::build,
    },
    Page {
        name: "Scroll Velocity Text",
        slug: "scrollvelocitytext",
        build: scrollvelocitytext::build,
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
