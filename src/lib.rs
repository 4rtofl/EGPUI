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

pub mod button;
pub mod combobox;
pub mod draw_checkbox;
pub mod expandable_search;
mod focus;
pub mod form;
pub mod ios_search_bar;
pub mod lock_input;
pub mod otp_input;
pub mod text_input;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use button::{Button, ButtonSize, ButtonVariant};
pub use combobox::{Combobox, ComboboxAlign, ComboboxOption};
pub use draw_checkbox::DrawCheckbox;
pub use expandable_search::ExpandableSearch;
pub use form::{Form, FormControl, FormDescription, FormItem, FormLabel, FormMessage};
pub use ios_search_bar::IOSSearchBar;
pub use lock_input::LockInput;
pub use otp_input::OTPInput;
pub use text_input::{TextInput, TextInputEvent};
