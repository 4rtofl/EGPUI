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
mod showcase;
pub mod tailwind;
pub mod theme;

pub mod airport_matrix_clock;
pub mod animated_number;
pub mod batch_gesture_tray;
pub mod button;
pub mod density_lens;
pub mod dependency_trace;
pub mod depth_corridor;
pub mod expandable_data_row;
pub mod not_found;
pub mod payment_receipt_printer;
pub mod pricing;
pub mod pull_to_refresh;
pub mod recovery_ledger;
pub mod selection_basket;
pub mod wallet_card;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use airport_matrix_clock::{AirportMatrixCity, AirportMatrixClock, AirportMatrixCountry, AirportMatrixFormat};
pub use animated_number::AnimatedNumber;
pub use batch_gesture_tray::{BatchAction, BatchActionColor, BatchGestureTray, BatchItem};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use density_lens::{DensityLens, LensPosition, LensShape};
pub use dependency_trace::{DependencyTrace, TraceConnection, TraceNode, TraceNodeType};
pub use depth_corridor::{DepthCorridor, DepthLayer};
pub use expandable_data_row::{
    DataRowActivity, DataRowItem, DataRowMetadata, DataRowStatus, DataRowUser, ExpandableDataRow,
};
pub use not_found::{NotFound, NotFoundIllustration, NotFoundSuggestion};
pub use payment_receipt_printer::{PaperTheme, PaymentReceiptPrinter, ReceiptAmount, ReceiptItem, ReceiptStatus};
pub use pricing::{Pricing, PricingColumns, PricingFeature, PricingTier};
pub use pull_to_refresh::{
    FinancialAction, FinancialDataPoint, FinancialStatsCard, PullState, PullStatus, PullToRefresh,
};
pub use recovery_ledger::{LedgerDetails, LedgerEntry, LedgerVariant, RecoveryLedger};
pub use selection_basket::{SelectionAction, SelectionActionVariant, SelectionBasket, SelectionBasketMode};
pub use wallet_card::WalletCard;
