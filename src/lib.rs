//! [EasyUI](https://easyui.site)'s components, rebuilt for [GPUI](https://www.gpui.rs/).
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

mod button;
pub mod tailwind;
pub mod theme;

pub use button::{Button, ButtonSize, ButtonVariant};
pub use theme::{ActiveTheme, Appearance, Theme};
