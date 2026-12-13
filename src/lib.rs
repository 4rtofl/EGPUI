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
mod overlay;
pub mod tailwind;
pub mod theme;

pub mod button;
pub mod dialog;
pub mod directional_tooltip;
pub mod focus_mode;
pub mod interactive_timeline;
pub mod intro_loader;
pub mod loader;
pub mod morphing_dialog;
pub mod morphing_shape_loader;
pub mod notification_bell;
pub mod notification_stack;
pub mod orbital_loading_ring;
pub mod payment_status;
pub mod peek_card;
pub mod settle_modal;
pub mod sheet;
pub mod smooth_accordion;
pub mod stack_unfold_panel;
pub mod undo_toast;
pub mod unfold_accordion;
pub mod velocity_toast;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use button::{Button, ButtonSize, ButtonVariant};
pub use dialog::{Dialog, DialogPlacement};
pub use directional_tooltip::{DirectionalTooltip, TooltipAlign, TooltipSide};
pub use focus_mode::{FocusMode, FocusModeItem};
pub use interactive_timeline::InteractiveTimeline;
pub use intro_loader::{GreetingItem, IntroLoader};
pub use loader::{Loader, LoaderVariant};
pub use morphing_dialog::{MorphingDialog, OpenDialog};
pub use morphing_shape_loader::{MorphingShapeLoader, ShapeKind};
pub use notification_bell::NotificationBell;
pub use notification_stack::NotificationStack;
pub use orbital_loading_ring::{OrbitalLoadingRing, OrbitalVariant};
pub use payment_status::{PaymentLifecycleStatus, PaymentStatus};
pub use peek_card::{PeekCard, PeekPlacement};
pub use settle_modal::{SettleModal, SettleModalSize};
pub use sheet::{Sheet, SheetSide};
pub use smooth_accordion::SmoothAccordion;
pub use stack_unfold_panel::{StackUnfoldPanel, StackUnfoldVariant};
pub use undo_toast::{UndoToast, UndoToastPosition, UndoToastVariant};
pub use unfold_accordion::UnfoldAccordion;
pub use velocity_toast::{VelocityToast, VelocityToastPosition, VelocityToastVariant};
