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
mod hanging;
pub mod icon;
mod icon_names;
pub mod motion;
pub mod tailwind;
pub mod theme;
mod vector;

pub mod butterfly;
pub mod button;
pub mod circular_orbit;
pub mod cursor_follower;
pub mod evil_eye;
pub mod glitch_text;
pub mod meteors;
pub mod morphing_blob;
pub mod nimbu_mirchi;
pub mod scrollvelocitytext;
pub mod text_scramble_decoder;
pub mod thinking_orb;
pub mod wave_transition;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use butterfly::{AsciiSide, Butterfly, ButterflyBehavior, ButterflyVariant};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use circular_orbit::{CircularOrbit, OrbitItem};
pub use cursor_follower::CursorFollower;
pub use evil_eye::EvilEye;
pub use glitch_text::{GlitchIntensity, GlitchText, GlitchTrigger, GlitchVariant};
pub use meteors::Meteors;
pub use morphing_blob::MorphingBlob;
pub use nimbu_mirchi::NimbuMirchi;
pub use scrollvelocitytext::ScrollVelocityText;
pub use text_scramble_decoder::{ScrambleTrigger, TextScrambleDecoder};
pub use thinking_orb::{ThinkingOrb, ThinkingOrbState};
pub use wave_transition::{WavePalette, WaveSource, WaveTransition, WaveType};
