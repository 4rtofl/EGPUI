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
mod card_canvas;
pub mod icon;
mod icon_names;
pub mod motion;
pub mod tailwind;
pub mod theme;

pub mod ai_agent_activity;
pub mod bookshelf;
pub mod button;
pub mod calendar;
pub mod date_picker;
pub mod mac_os_folder_cards;
pub mod package_box;
pub mod photo_box;
pub mod profile_card;
pub mod reveal_card;
pub mod spotlight_card;
pub mod stacked_cards;
pub mod story_card;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use ai_agent_activity::{
    AIAgentActivity, ActivityStatus, ActivityType, ActivityValue, AgentActivityDetails, AgentActivityItemData,
    JsonValue,
};
pub use bookshelf::{BookItem, BookTypeface, Bookshelf, CloseBook};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use calendar::{Calendar, CalendarDate, CalendarMode, CalendarOptions, DateRange, WeekStart};
pub use date_picker::{DatePicker, DatePickerAlign, DatePickerSide, DateRangePicker};
pub use mac_os_folder_cards::{MacOSFolderCardItem, MacOSFolderCards};
pub use package_box::{PackageBox, PackageBoxColors, PackageSlip, PackageSlipItem};
pub use photo_box::{PhotoArt, PhotoBox, PhotoPrint};
pub use profile_card::ProfileCard;
pub use reveal_card::RevealCard;
pub use spotlight_card::SpotlightCard;
pub use stacked_cards::{StackedCard, StackedCards};
pub use story_card::{StoryCard, StoryCards};
