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
mod pressable;
pub mod tailwind;
pub mod theme;
mod vector;

pub mod alert;
pub mod avatar_stack;
pub mod badge;
pub mod book_call_button;
pub mod branching_submenu;
pub mod butterfly;
pub mod button;
pub mod circular_orbit;
pub mod combobox;
pub mod cursor_follower;
pub mod drag_to_confirm;
pub mod draw_checkbox;
pub mod evil_eye;
pub mod expandable_search;
mod focus;
pub mod form;
pub mod glitch_text;
pub mod ios_search_bar;
pub mod liquid_ripple_button;
pub mod liquid_toggle;
pub mod lock_input;
pub mod magnetic_button;
pub mod meteors;
pub mod morphing_blob;
pub mod morphing_button;
pub mod morphing_icon;
pub mod neon_edge_button;
pub mod nimbu_mirchi;
pub mod origin_dropdown;
pub mod otp_input;
pub mod press_button;
pub mod rainbow_button;
pub mod scrollvelocitytext;
pub mod skeleton;
pub mod split_button;
pub mod spring_select;
pub mod stretch_switch;
pub mod text_input;
pub mod text_scramble_decoder;
pub mod thinking_orb;
pub mod torque_dial;
pub mod typewriter_button;
pub mod wave_transition;

pub use assets::{Assets, init};
pub use icon::{Icon, IconName};
pub use theme::{ActiveTheme, Appearance, Theme};

pub use alert::{Alert, AlertDescription, AlertTitle, AlertTone};
pub use avatar_stack::{AvatarStack, AvatarStackItem, AvatarStackOverlap, AvatarStackSize};
pub use badge::{Badge, BadgeTone, BadgeVariant};
pub use book_call_button::BookCallButton;
pub use branching_submenu::{BranchingSubmenu, BranchingSubmenuChild, BranchingSubmenuItem};
pub use butterfly::{AsciiSide, Butterfly, ButterflyBehavior, ButterflyVariant};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use circular_orbit::{CircularOrbit, OrbitItem};
pub use combobox::{Combobox, ComboboxAlign, ComboboxOption};
pub use cursor_follower::CursorFollower;
pub use drag_to_confirm::{DragConfirmActionType, DragConfirmSize, DragConfirmVariant, DragToConfirm};
pub use draw_checkbox::DrawCheckbox;
pub use evil_eye::EvilEye;
pub use expandable_search::ExpandableSearch;
pub use form::{Form, FormControl, FormDescription, FormItem, FormLabel, FormMessage};
pub use glitch_text::{GlitchIntensity, GlitchText, GlitchTrigger, GlitchVariant};
pub use ios_search_bar::IOSSearchBar;
pub use liquid_ripple_button::{LiquidRippleButton, LiquidRippleButtonVariant};
pub use liquid_toggle::LiquidToggle;
pub use lock_input::LockInput;
pub use magnetic_button::{MagneticButton, MagneticButtonSize, MagneticButtonVariant};
pub use meteors::Meteors;
pub use morphing_blob::MorphingBlob;
pub use morphing_button::{MorphingButton, MorphingButtonStatus, MorphingButtonVariant};
pub use morphing_icon::MorphingIcon;
pub use neon_edge_button::NeonEdgeButton;
pub use nimbu_mirchi::NimbuMirchi;
pub use origin_dropdown::{DropdownSide, OriginDropdown, OriginDropdownItem};
pub use otp_input::OTPInput;
pub use press_button::{PressButton, PressButtonSize, PressButtonVariant};
pub use rainbow_button::{RainbowButton, RainbowButtonSize, RainbowButtonVariant};
pub use scrollvelocitytext::ScrollVelocityText;
pub use skeleton::{Skeleton, SkeletonAvatar, SkeletonReveal, SkeletonText};
pub use split_button::{SplitButton, SplitButtonOption, SplitButtonSize, SplitButtonVariant};
pub use spring_select::{SpringSelect, SpringSelectOption};
pub use stretch_switch::StretchSwitch;
pub use text_input::{TextInput, TextInputEvent};
pub use text_scramble_decoder::{ScrambleTrigger, TextScrambleDecoder};
pub use thinking_orb::{ThinkingOrb, ThinkingOrbState};
pub use torque_dial::TorqueDial;
pub use typewriter_button::{TypewriterButton, TypewriterButtonVariant};
pub use wave_transition::{WavePalette, WaveSource, WaveTransition, WaveType};
