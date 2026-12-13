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
mod nav_layout;
pub mod tailwind;
pub mod theme;

pub mod animated_tabs;
pub mod breadcrumb;
pub mod button;
pub mod dynamic_island;
pub mod floating_action_dock;
pub mod glass_navbar;
pub mod gooey_menu;
pub mod hamburger_menu;
pub mod morphing_mega_menu;
pub mod pill_navigation;
pub mod product_tour;
pub mod scroll_progress_nav;
pub mod sidebar;
pub mod slide_pagination;
pub mod small_floating_dock;
pub mod stepper;
pub mod sticky_pages;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use animated_tabs::{AnimatedTabs, AnimatedTabsVariant, TabItem};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbSeparator};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use dynamic_island::{
    DynamicIsland, DynamicIslandMetadataItem, DynamicIslandSocialItem, DynamicIslandSocialPlatform, DynamicIslandState,
};
pub use floating_action_dock::{DockItem, FloatingActionDock};
pub use glass_navbar::{GlassNavbar, GlassNavbarVariant, NavItem};
pub use gooey_menu::{GooeyMenu, GooeyMenuAlign, GooeyOptionColor};
pub use hamburger_menu::HamburgerMenu;
pub use morphing_mega_menu::{MegaMenuItem, MenuIcon, MenuLink, MorphingMegaMenu};
pub use pill_navigation::{PillNavigation, PillNavigationChange, PillNavigationItem, PillSubItem};
pub use product_tour::{ProductTour, TourCloseReason, TourPlacement, TourStep, TourTarget};
pub use scroll_progress_nav::{NavSectionItem, ScrollProgressNav, ScrollProgressNavMode, ScrollProgressNavPosition};
pub use sidebar::{Sidebar, SidebarChild, SidebarItem, SidebarSection, SidebarTrigger};
pub use slide_pagination::SlidePagination;
pub use small_floating_dock::{
    SmallFloatingDock, SmallFloatingDockItem, SmallFloatingDockPosition, SmallFloatingDockSize,
    SmallFloatingDockVariant,
};
pub use stepper::{Step, StepPanels, Stepper, StepperOrientation};
pub use sticky_pages::{StickyPage, StickyPageItem, StickyPages};
