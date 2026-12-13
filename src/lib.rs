//! [EasyUI](https://easyui.site)'s components, rebuilt for [GPUI](https://www.gpui.rs/).
//!
//! Each EasyUI component is a module named after it (`button` for Button, `smooth_accordion` for Smooth
//! Accordion), and its main type is also at the crate's root.
//!
//! Before opening a window, call [`init`] (EasyUI's fonts), and give GPUI [`Assets`] (Lucide's icons):
//!
//! ```no_run
//! gpui::Application::new().with_assets(egpui::Assets).run(|cx: &mut gpui::App| {
//!     egpui::init(cx);
//!     // open the window
//! });
//! ```
//!
//! The components read their colors from the [`Theme`] set as GPUI's global, and fall back to EasyUI's dark palette
//! when none is set. To use the light palette, or colors of your own:
//!
//! ```no_run
//! # fn setup(cx: &mut gpui::App) {
//! cx.set_global(egpui::Theme::light());
//! # }
//! ```
#![warn(missing_docs)]

mod assets;
pub mod icon;
mod icon_names;
pub mod motion;
pub mod tailwind;
pub mod theme;

pub mod ai_image_reveal;
pub mod button;
mod canvas_2d;
pub mod car_smoke_page_transition;
pub mod dot_field;
pub mod dot_shader;
pub mod glyph_matrix;
pub mod gravity_particle_burst;
mod html_title;
pub mod particle_delete;
pub mod rocket_party_popper;
pub mod shooting_stars;
pub mod sparkles_core;
pub mod speed_warp;
mod svg_path;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use ai_image_reveal::AIImageReveal;
pub use button::{Button, ButtonSize, ButtonVariant};
pub use car_smoke_page_transition::{CarDirection, CarSize, CarSmokePageTransition, CarVerticalPosition, SmokeDensity};
pub use dot_field::DotField;
pub use dot_shader::DotShader;
pub use glyph_matrix::{GlyphMatrix, GlyphText};
pub use gravity_particle_burst::GravityParticleBurst;
pub use particle_delete::{
    DissolveDirection, ParticleDelete, ParticleDeleteContainer, ParticleDeleteHandle, ParticleDeleteIcon,
    ParticleDeleteItem, ParticleDeleteOptions,
};
pub use rocket_party_popper::RocketPartyPopper;
pub use shooting_stars::{MeteorShower, ShootingStars, SpaceBackground};
pub use sparkles_core::{SparkleCursorMode, SparkleDirection, SparkleShape, Sparkles, SparklesCore};
pub use speed_warp::SpeedWarp;
