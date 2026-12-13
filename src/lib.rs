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
mod catalog;
mod hanging;
pub mod icon;
mod icon_names;
pub mod motion;
mod overlay;
mod path_icon;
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
pub mod chat;
pub mod circular_orbit;
pub mod code_snippet_deck;
pub mod combobox;
pub mod command_menu;
pub mod cursor_follower;
pub mod dialog;
pub mod directional_tooltip;
pub mod drag_to_confirm;
pub mod draw_checkbox;
pub mod evil_eye;
pub mod expandable_search;
pub mod faq;
mod focus;
pub mod focus_mode;
pub mod form;
pub mod glitch_text;
pub mod interactive_timeline;
pub mod intro_loader;
pub mod ios_search_bar;
pub mod liquid_ripple_button;
pub mod liquid_toggle;
pub mod loader;
pub mod lock_input;
pub mod magnetic_button;
pub mod meteors;
pub mod model_picker;
pub mod morphing_blob;
pub mod morphing_button;
pub mod morphing_dialog;
pub mod morphing_icon;
pub mod morphing_shape_loader;
pub mod neon_edge_button;
pub mod nimbu_mirchi;
pub mod notification_bell;
pub mod notification_stack;
pub mod orbital_loading_ring;
pub mod origin_dropdown;
pub mod otp_input;
pub mod payment_status;
pub mod peek_card;
pub mod press_button;
pub mod prompt_input;
pub mod rainbow_button;
pub mod scrollvelocitytext;
pub mod settle_modal;
pub mod sheet;
pub mod skeleton;
pub mod smart_comparison;
pub mod smooth_accordion;
pub mod split_button;
pub mod spotlight_search;
pub mod spring_select;
pub mod stack_unfold_panel;
pub mod stretch_switch;
pub mod text_input;
pub mod text_scramble_decoder;
pub mod thinking_orb;
pub mod torque_dial;
pub mod typewriter_button;
pub mod undo_toast;
pub mod unfold_accordion;
pub mod velocity_toast;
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
pub use chat::{
    Chat, ChatAttachment, ChatAttachmentKind, ChatConversationThread, ChatMessageItem, MessageRole, MessageStatus,
};
pub use circular_orbit::{CircularOrbit, OrbitItem};
pub use code_snippet_deck::{
    CodeSnippetDeck, SnippetItem, SnippetParameter, SnippetParameterType, SnippetParams, SnippetValue,
};
pub use combobox::{Combobox, ComboboxAlign, ComboboxOption};
pub use command_menu::CommandMenu;
pub use cursor_follower::CursorFollower;
pub use dialog::{Dialog, DialogPlacement};
pub use directional_tooltip::{DirectionalTooltip, TooltipAlign, TooltipSide};
pub use drag_to_confirm::{DragConfirmActionType, DragConfirmSize, DragConfirmVariant, DragToConfirm};
pub use draw_checkbox::DrawCheckbox;
pub use evil_eye::EvilEye;
pub use expandable_search::ExpandableSearch;
pub use faq::{FAQ, FAQIconStyle, FAQItem, FAQVariant};
pub use focus_mode::{FocusMode, FocusModeItem};
pub use form::{Form, FormControl, FormDescription, FormItem, FormLabel, FormMessage};
pub use glitch_text::{GlitchIntensity, GlitchText, GlitchTrigger, GlitchVariant};
pub use interactive_timeline::InteractiveTimeline;
pub use intro_loader::{GreetingItem, IntroLoader};
pub use ios_search_bar::IOSSearchBar;
pub use liquid_ripple_button::{LiquidRippleButton, LiquidRippleButtonVariant};
pub use liquid_toggle::LiquidToggle;
pub use loader::{Loader, LoaderVariant};
pub use lock_input::LockInput;
pub use magnetic_button::{MagneticButton, MagneticButtonSize, MagneticButtonVariant};
pub use meteors::Meteors;
pub use model_picker::{AIModel, ModelBrand, ModelPicker, ModelPickerVariant};
pub use morphing_blob::MorphingBlob;
pub use morphing_button::{MorphingButton, MorphingButtonStatus, MorphingButtonVariant};
pub use morphing_dialog::{MorphingDialog, OpenDialog};
pub use morphing_icon::MorphingIcon;
pub use morphing_shape_loader::{MorphingShapeLoader, ShapeKind};
pub use neon_edge_button::NeonEdgeButton;
pub use nimbu_mirchi::NimbuMirchi;
pub use notification_bell::NotificationBell;
pub use notification_stack::NotificationStack;
pub use orbital_loading_ring::{OrbitalLoadingRing, OrbitalVariant};
pub use origin_dropdown::{DropdownSide, OriginDropdown, OriginDropdownItem};
pub use otp_input::OTPInput;
pub use payment_status::{PaymentLifecycleStatus, PaymentStatus};
pub use peek_card::{PeekCard, PeekPlacement};
pub use press_button::{PressButton, PressButtonSize, PressButtonVariant};
pub use prompt_input::{PromptInput, PromptModel, PromptSubmit};
pub use rainbow_button::{RainbowButton, RainbowButtonSize, RainbowButtonVariant};
pub use scrollvelocitytext::ScrollVelocityText;
pub use settle_modal::{SettleModal, SettleModalSize};
pub use sheet::{Sheet, SheetSide};
pub use skeleton::{Skeleton, SkeletonAvatar, SkeletonReveal, SkeletonText};
pub use smart_comparison::{ComparisonCategory, ComparisonFeature, ComparisonPlan, ComparisonValue, SmartComparison};
pub use smooth_accordion::SmoothAccordion;
pub use split_button::{SplitButton, SplitButtonOption, SplitButtonSize, SplitButtonVariant};
pub use spotlight_search::{SpotlightSearch, SpotlightSearchItem};
pub use spring_select::{SpringSelect, SpringSelectOption};
pub use stack_unfold_panel::{StackUnfoldPanel, StackUnfoldVariant};
pub use stretch_switch::StretchSwitch;
pub use text_input::{TextInput, TextInputEvent};
pub use text_scramble_decoder::{ScrambleTrigger, TextScrambleDecoder};
pub use thinking_orb::{ThinkingOrb, ThinkingOrbState};
pub use torque_dial::TorqueDial;
pub use typewriter_button::{TypewriterButton, TypewriterButtonVariant};
pub use undo_toast::{UndoToast, UndoToastPosition, UndoToastVariant};
pub use unfold_accordion::UnfoldAccordion;
pub use velocity_toast::{VelocityToast, VelocityToastPosition, VelocityToastVariant};
pub use wave_transition::{WavePalette, WaveSource, WaveTransition, WaveType};
