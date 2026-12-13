//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod ai_image_reveal;
mod button;
mod car_smoke_page_transition;
mod dot_field;
mod dot_shader;
mod effect_controls;
mod glyph_matrix;
mod gravity_particle_burst;
mod particle_delete;
mod rocket_party_popper;
mod shooting_stars;
mod sparkles_core;
mod speed_warp;

/// A page: EasyUI's name of the component, its slug (easyui.site/components/<slug>), and how to build it.
pub struct Page {
    pub name: &'static str,
    pub slug: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The pages, in the order of EasyUI's names.
pub const PAGES: &[Page] = &[
    Page {
        name: "AI Image Reveal",
        slug: "ai-image-reveal",
        build: ai_image_reveal::build,
    },
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "Car Smoke Page Transition",
        slug: "car-smoke-page-transition",
        build: car_smoke_page_transition::build,
    },
    Page {
        name: "Dot Field",
        slug: "dot-field",
        build: dot_field::build,
    },
    Page {
        name: "Dot Shader",
        slug: "dot-shader",
        build: dot_shader::build,
    },
    Page {
        name: "Glyph Matrix",
        slug: "glyph-matrix",
        build: glyph_matrix::build,
    },
    Page {
        name: "Gravity Particle Burst",
        slug: "gravity-particle-burst",
        build: gravity_particle_burst::build,
    },
    Page {
        name: "Particle Delete",
        slug: "particle-delete",
        build: particle_delete::build,
    },
    Page {
        name: "Rocket Party Popper",
        slug: "rocket-party-popper",
        build: rocket_party_popper::build,
    },
    Page {
        name: "Shooting Stars",
        slug: "shooting-stars",
        build: shooting_stars::build,
    },
    Page {
        name: "Sparkles Core",
        slug: "sparkles-core",
        build: sparkles_core::build,
    },
    Page {
        name: "Speed Warp",
        slug: "speed-warp",
        build: speed_warp::build,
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
