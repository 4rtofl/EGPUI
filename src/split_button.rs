// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Split Button (<https://easyui.site/components/split-button>).
//!
//! ## Differences from EasyUI
//!
//! - It is an `Entity` ([`Render`]), for the focus and the keys (up and down, Home, End, Enter, Space, Escape and Tab
//!   in the menu). It is made with `cx.new(|cx| SplitButton::new("Deploy", cx).options(…))`.
//! - When Tab is pressed in the menu, in EasyUI the focus moves to the first item of the menu, which is closing, and is
//!   dropped when the menu disappears (the next Tab goes to the element after the Split Button). Here the focus goes to
//!   the element after the Split Button at once. Tab does not stop at the menu's items (GPUI draws the menu last, so
//!   the items would come last in the Tab order).
//! - The icons of the menu's items (`icon` is a ReactNode in EasyUI) are taken as an [`IconName`].
//! - The menu's `scale` (from 0.96, about its top right) is applied to the menu's ground, border and shadow, and the
//!   items keep their size. The vertical motion (`y`) moves the `top` of a `relative()`.
//! - The 0.98 scale of a press (`active:scale`) is applied to each button's ground and focus ring, and the content
//!   keeps its size.
//! - The buttons' shadows (`shadow-*`) are not drawn, as in EasyUI too they are cut off by the `overflow-hidden` around
//!   the buttons and can hardly be seen.
//! - `prefers-reduced-motion` is not followed.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Anchor, AnyElement, App, Bounds, BoxShadow, ClickEvent, Context, ElementId, FocusHandle, Focusable, FontWeight,
    Hsla, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Render, SharedString, Styled, Window,
    anchored, deferred, div, point, prelude::*, px, radians, relative, rgb, rgba,
};

use crate::focus;
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::{self, Easing, Spring, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, ACTIVE_KEYS, CLICK_KEYS, child_id};
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, Theme, shadow};

/// The size of a [`SplitButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SplitButtonSize {
    /// Extra-small text.
    Sm,
    /// Small text.
    #[default]
    Md,
    /// Base text.
    Lg,
}

/// The look of a [`SplitButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SplitButtonVariant {
    /// The light call to action (dark on a light theme).
    #[default]
    Primary,
    /// The raised control.
    Secondary,
    /// Red.
    Danger,
    /// Blue.
    Info,
    /// A pill with a 1px edge in one color and a line before the ▾, with no ground until the pointer is over a half.
    /// EasyUI has no such variant. Its sizes are fixed: see [`SplitButtonMetrics`].
    Outline,
}

/// Which side of the button a [`SplitButton`]'s menu opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SplitButtonMenuSide {
    /// Below, or above when there is no room below.
    #[default]
    Auto,
    /// Below the button.
    Bottom,
    /// Above the button.
    Top,
}

/// The sizes of a [`SplitButton`] and its menu, in px, as [`SplitButton::metrics`] gets them: those of its size and
/// variant.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SplitButtonMetrics {
    /// The height of each half. `None` leaves it to the padding.
    pub height: Option<f32>,
    /// The room at either side of the primary action's label.
    pub padding_x: f32,
    /// The room above and below the label, when `height` is `None`.
    pub padding_y: f32,
    /// The ▾ half's width. `None` leaves it to `chevron_padding_x`.
    pub chevron_width: Option<f32>,
    /// The room at either side of the ▾, when `chevron_width` is `None`.
    pub chevron_padding_x: f32,
    /// The corners of the button's two ends.
    pub radius: f32,
    /// The scale of a pressed half's ground.
    pub press_scale: f32,
    /// The opacity of a disabled button.
    pub disabled_opacity: f32,
    /// The narrowest the menu gets.
    pub menu_min_width: f32,
    /// The widest the menu gets.
    pub menu_max_width: Option<f32>,
    /// The room inside the menu's edge.
    pub menu_padding: f32,
    /// How far from the button the menu opens.
    pub menu_offset: f32,
    /// Keeps the menu this far inside the window. `None` lets it run over.
    pub window_margin: Option<f32>,
    /// The room at either side of an item.
    pub item_padding_x: f32,
    /// The room above and below an item.
    pub item_padding_y: f32,
    /// Between an item's icon and its label.
    pub item_gap: f32,
    /// The weight of the items' labels.
    pub item_weight: FontWeight,
}

impl SplitButtonMetrics {
    fn of(size: SplitButtonSize, variant: SplitButtonVariant) -> Self {
        let outline = variant == SplitButtonVariant::Outline;
        let (padding_x, padding_y, chevron_padding_x, height) = match (size, outline) {
            (SplitButtonSize::Sm, false) => (14., 6., 8., None),
            (SplitButtonSize::Md, false) => (20., 10., 10., None),
            (SplitButtonSize::Lg, false) => (28., 14., 12., None),
            (SplitButtonSize::Sm, true) => (12., 0., 0., Some(32.)),
            (SplitButtonSize::Md, true) => (16., 0., 0., Some(36.)),
            (SplitButtonSize::Lg, true) => (20., 0., 0., Some(44.)),
        };
        let radius = if outline {
            height.unwrap_or(0.) / 2. + 1.
        } else if size == SplitButtonSize::Lg {
            10.
        } else {
            8.
        };
        Self {
            height,
            padding_x,
            padding_y,
            chevron_width: height,
            chevron_padding_x,
            radius,
            press_scale: if outline { 1. } else { 0.98 },
            disabled_opacity: if outline { 0.5 } else { 0.3 },
            menu_min_width: 160.,
            menu_max_width: None,
            menu_padding: 5.,
            menu_offset: 8.,
            window_margin: None,
            item_padding_x: 12.,
            item_padding_y: 8.,
            item_gap: 8.,
            item_weight: FontWeight::MEDIUM,
        }
    }
}

/// The colors of a [`SplitButton`] and its menu, as [`SplitButton::colors`] gets them: those of its variant.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SplitButtonColors {
    /// The ground.
    pub background: Hsla,
    /// The ground of the half under the pointer.
    pub background_hover: Hsla,
    /// The edge, and with [`SplitButtonVariant::Outline`] the line before the ▾ too. `None` draws none.
    pub border: Option<Hsla>,
    /// The edge of the half under the pointer. [`SplitButtonVariant::Outline`] keeps `border`.
    pub border_hover: Option<Hsla>,
    /// The label and the ▾.
    pub text: Hsla,
    /// The line between the halves, but with [`SplitButtonVariant::Outline`].
    pub divider: Hsla,
    /// The ring around a half that a key has the focus on.
    pub focus_ring: Hsla,
    /// The menu's ground.
    pub menu_background: Hsla,
    /// The menu's edge.
    pub menu_border: Hsla,
    /// The menu's shadows.
    pub menu_shadow: Vec<BoxShadow>,
    /// An item.
    pub item_text: Hsla,
    /// The item the pointer or the keys are on.
    pub item_text_active: Hsla,
    /// The ground of the item the pointer or the keys are on.
    pub item_background_active: Hsla,
    /// A disabled item.
    pub item_text_disabled: Hsla,
    /// An item of [`SplitButtonOption::danger`].
    pub item_text_danger: Hsla,
}

impl SplitButtonColors {
    fn of(variant: SplitButtonVariant, theme: &Theme) -> Self {
        let base = Colors::of(variant, theme);
        Self {
            background: base.bg.0,
            background_hover: base.bg.1,
            border: base.border.map(|border| border.0),
            border_hover: base.border.map(|border| border.1),
            text: base.text,
            divider: if variant == SplitButtonVariant::Primary {
                hsla(0x000000).opacity(0.1)
            } else {
                theme.border
            },
            focus_ring: theme.accent_ring,
            menu_background: theme.surface_raised,
            menu_border: theme.border,
            menu_shadow: vec![
                shadow(0., 12., 30., -10., rgba(0x000000cc).into()),
                shadow(0., 0., 0., 1., rgba(0xffffff0f).into()),
            ],
            item_text: theme.text_secondary,
            item_text_active: theme.text_primary,
            item_background_active: theme.surface_hover,
            item_text_disabled: theme.text_muted,
            item_text_danger: theme.destructive,
        }
    }
}

/// How a [`SplitButton`] moves, as [`SplitButton::motion`] gets it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SplitButtonMotion {
    /// The ▾ turning over.
    pub chevron: Spring,
    /// The halves' ground coming in under the pointer and shrinking as it is pressed.
    pub hover: Tween,
    /// The menu coming in.
    pub enter: motion::Transition,
    /// The menu going. `None` takes it away at once.
    pub exit: Option<motion::Transition>,
    /// The scale the menu comes in from.
    pub enter_scale: f32,
    /// The scale the menu goes to.
    pub exit_scale: f32,
    /// How far the menu moves away from the button as it comes in, in px.
    pub enter_shift: f32,
    /// Whether the menu scales about its middle, not about its corner over the ▾.
    pub scale_from_center: bool,
}

impl Default for SplitButtonMotion {
    fn default() -> Self {
        Self {
            chevron: SPRING_SNAPPY,
            hover: BUTTON_TRANSITION,
            enter: SPRING_SNAPPY.into(),
            exit: Some(Tween::ease_in_out(0.12).into()),
            enter_scale: 0.96,
            exit_scale: 0.97,
            enter_shift: 4.,
            scale_from_center: false,
        }
    }
}

type SelectHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type MetricsEdit = Box<dyn Fn(&mut SplitButtonMetrics)>;
type ColorsEdit = Box<dyn Fn(&mut SplitButtonColors)>;
type MotionEdit = Box<dyn Fn(&mut SplitButtonMotion)>;

/// An action in a [`SplitButton`]'s menu.
#[derive(Clone)]
pub struct SplitButtonOption {
    value: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    danger: bool,
    on_select: Option<SelectHandler>,
}

impl SplitButtonOption {
    /// An action named `value`, shown as `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            danger: false,
            on_select: None,
        }
    }

    /// The name of the action.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Dims the action and stops it from being chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the action in the color of a dangerous one.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Runs `handler` when the action is chosen.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// Where the menu opens: below the button, or above it when there is no room below.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    Bottom,
    Top,
}

/// A primary action fused with a chevron that opens a menu of other actions.
///
/// ```no_run
/// use egpui::{SplitButton, SplitButtonOption};
/// # fn view(cx: &mut gpui::App) -> gpui::Entity<SplitButton> {
/// use gpui::AppContext as _;
/// cx.new(|cx| {
///     SplitButton::new("Deploy", cx).options([
///         SplitButtonOption::new("preview", "Deploy Preview"),
///         SplitButtonOption::new("staging", "Deploy Staging"),
///     ])
/// })
/// # }
/// ```
pub struct SplitButton {
    /// The primary action's and the chevron's `<button>`s, tab stops unless disabled, and the menu
    /// (`tabIndex={-1}`), which takes the focus when it opens.
    primary_focus: FocusHandle,
    chevron_focus: FocusHandle,
    menu_focus: FocusHandle,
    label: SharedString,
    options: Vec<SplitButtonOption>,
    size: SplitButtonSize,
    variant: SplitButtonVariant,
    disabled: bool,
    on_click: Option<ClickHandler>,
    open: bool,
    placement: Placement,
    /// The highlighted row of the menu.
    active_index: Option<usize>,
    /// Where the chevron and the menu were last drawn: to place the menu and to tell a click outside.
    chevron: Bounds<Pixels>,
    menu: Bounds<Pixels>,
    on_open_change: Option<OpenHandler>,
    menu_side: SplitButtonMenuSide,
    open_on_press: bool,
    highlight_on_pointer_open: bool,
    metrics: Option<MetricsEdit>,
    colors: Option<ColorsEdit>,
    motion: Option<MotionEdit>,
}

impl SplitButton {
    /// A primary, medium button whose primary action is labeled `label`, with no options yet.
    pub fn new(label: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            primary_focus: cx.focus_handle(),
            chevron_focus: cx.focus_handle(),
            menu_focus: cx.focus_handle(),
            label: label.into(),
            options: Vec::new(),
            size: SplitButtonSize::default(),
            variant: SplitButtonVariant::default(),
            disabled: false,
            on_click: None,
            open: false,
            placement: Placement::Bottom,
            active_index: None,
            highlight_on_pointer_open: true,
            chevron: Bounds::default(),
            menu: Bounds::default(),
            on_open_change: None,
            menu_side: SplitButtonMenuSide::default(),
            open_on_press: false,
            metrics: None,
            colors: None,
            motion: None,
        }
    }

    /// The actions in the menu.
    pub fn options(mut self, options: impl IntoIterator<Item = SplitButtonOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// The size of the button.
    pub fn size(mut self, size: SplitButtonSize) -> Self {
        self.size = size;
        self
    }

    /// The look of the button.
    pub fn variant(mut self, variant: SplitButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Dims the button and stops both halves from being clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` when the primary action is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when the button opens or closes its menu itself; [`SplitButton::set_open`] does not run it.
    /// It runs after the button's update, so it may update the button.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Which side of the button the menu opens on.
    pub fn menu_side(mut self, side: SplitButtonMenuSide) -> Self {
        self.menu_side = side;
        self
    }

    /// Whether the ▾ opens and closes the menu as the mouse button goes down on it, not as it is let go.
    pub fn open_on_press(mut self, open_on_press: bool) -> Self {
        self.open_on_press = open_on_press;
        self
    }

    /// Whether the menu highlights its first row when a pointer opens it (it does by default). Without it, no row is
    /// highlighted until the pointer is over one or a key picks one (↓ the first, ↑ the last), as in Radix's
    /// `DropdownMenu`. A menu a key or [`SplitButton::set_open`] opens highlights the first either way.
    pub fn highlight_on_pointer_open(mut self, highlight: bool) -> Self {
        self.highlight_on_pointer_open = highlight;
        self
    }

    /// Changes the sizes of the button's size and variant.
    pub fn metrics(mut self, edit: impl Fn(&mut SplitButtonMetrics) + 'static) -> Self {
        self.metrics = Some(Box::new(edit));
        self
    }

    /// Changes the colors of the button's variant.
    pub fn colors(mut self, edit: impl Fn(&mut SplitButtonColors) + 'static) -> Self {
        self.colors = Some(Box::new(edit));
        self
    }

    /// Changes how the button and its menu move.
    pub fn motion(mut self, edit: impl Fn(&mut SplitButtonMotion) + 'static) -> Self {
        self.motion = Some(Box::new(edit));
        self
    }

    /// Opens or closes the menu from outside, without moving the focus or running [`SplitButton::on_open_change`].
    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open == self.open {
            return;
        }
        if open {
            self.prepare_open(false, window);
        } else {
            self.open = false;
        }
        cx.notify();
    }

    /// Changes the primary action's label.
    pub fn set_label(&mut self, label: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.label = label.into();
        cx.notify();
    }

    /// Changes the actions in the menu.
    pub fn set_options(&mut self, options: impl IntoIterator<Item = SplitButtonOption>, cx: &mut Context<Self>) {
        self.options = options.into_iter().collect();
        cx.notify();
    }

    /// Disables or enables the button.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        cx.notify();
    }

    /// Changes what [`SplitButton::colors`] changes.
    pub fn set_colors(&mut self, edit: impl Fn(&mut SplitButtonColors) + 'static, cx: &mut Context<Self>) {
        self.colors = Some(Box::new(edit));
        cx.notify();
    }

    fn resolved_metrics(&self) -> SplitButtonMetrics {
        let mut metrics = SplitButtonMetrics::of(self.size, self.variant);
        if let Some(edit) = &self.metrics {
            edit(&mut metrics);
        }
        metrics
    }

    fn resolved_colors(&self, theme: &Theme) -> SplitButtonColors {
        let mut colors = SplitButtonColors::of(self.variant, theme);
        if let Some(edit) = &self.colors {
            edit(&mut colors);
        }
        colors
    }

    fn resolved_motion(&self) -> SplitButtonMotion {
        let mut motions = SplitButtonMotion::default();
        if let Some(edit) = &self.motion {
            edit(&mut motions);
        }
        motions
    }

    fn prepare_open(&mut self, by_pointer: bool, window: &Window) {
        self.open = true;
        // EasyUI's estimate of the menu's height: 36px an option and 16px of padding.
        let height = px(self.options.len() as f32 * 36. + 16.);
        let below = window.viewport_size().height - self.chevron.bottom();
        let above = self.chevron.top();
        self.placement = placement(self.menu_side, height, below, above);
        let first = self.enabled_indices().first().copied();
        self.active_index = highlighted_on_open(by_pointer, self.highlight_on_pointer_open, first);
    }

    fn opened_by_user(&self, open: bool, window: &mut Window, cx: &mut App) {
        if let Some(handler) = self.on_open_change.clone() {
            window.defer(cx, move |window, cx| handler(&open, window, cx));
        }
    }

    /// Whether the menu is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn enabled_indices(&self) -> Vec<usize> {
        (0..self.options.len())
            .filter(|&index| !self.options[index].disabled)
            .collect()
    }

    /// Moves the focus to `handle`: from a key, it shows its `:focus-visible` outline, as in a browser.
    fn focus(handle: &FocusHandle, from_key: bool, window: &mut Window, cx: &mut App) {
        if from_key {
            focus::focus_from_key(handle, window, cx);
        } else {
            window.focus(handle, cx);
        }
    }

    fn toggle(&mut self, from_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
        } else {
            self.prepare_open(!from_key, window);
            Self::focus(&self.menu_focus, from_key, window, cx);
        }
        self.opened_by_user(self.open, window, cx);
        cx.notify();
    }

    /// EasyUI's `closeMenu`: the focus goes back to the chevron.
    fn close(&mut self, from_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.opened_by_user(false, window, cx);
        Self::focus(&self.chevron_focus, from_key, window, cx);
        cx.notify();
    }

    fn select(&mut self, index: usize, from_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(option) = self.options.get(index) else {
            return;
        };
        if option.disabled {
            return;
        }
        if let Some(on_select) = option.on_select.clone() {
            on_select(window, cx);
        }
        self.close(from_key, window, cx);
    }

    /// Tab on the open menu closes it and goes on from the chevron (see the module's notes); Shift+Tab goes back to
    /// the chevron, the element before the menu.
    fn tab_out(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.opened_by_user(false, window, cx);
        if event.keystroke.modifiers.shift {
            focus::focus_from_key(&self.chevron_focus, window, cx);
            cx.stop_propagation();
        } else {
            window.focus(&self.chevron_focus, cx);
            focus::tab(event, window, cx);
        }
        cx.notify();
    }

    /// EasyUI's `handleMenuKeyDown`, on the focused menu.
    fn menu_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open || event.keystroke.modifiers.control || event.keystroke.modifiers.alt {
            return;
        }
        if focus::modified_move(&event.keystroke) {
            return;
        }
        let enabled = self.enabled_indices();
        let key = event.keystroke.key.as_str();
        if enabled.is_empty() {
            match key {
                "escape" => self.close(true, window, cx),
                // `preventDefault`: the focus stays on the menu, which then leaves.
                "tab" => {
                    self.open = false;
                    self.opened_by_user(false, window, cx);
                    cx.notify();
                }
                _ => return,
            }
            cx.stop_propagation();
            return;
        }
        let position = enabled.iter().position(|&index| Some(index) == self.active_index);
        match key {
            "down" => {
                let next = position.map_or(0, |position| (position + 1) % enabled.len());
                self.active_index = Some(enabled[next]);
            }
            "up" => {
                let previous = position.map_or(enabled.len() - 1, |position| {
                    (position + enabled.len() - 1) % enabled.len()
                });
                self.active_index = Some(enabled[previous]);
            }
            "home" => self.active_index = Some(enabled[0]),
            "end" => self.active_index = Some(enabled[enabled.len() - 1]),
            "enter" | "space" => {
                if let Some(index) = self.active_index {
                    self.select(index, true, window, cx);
                }
                cx.stop_propagation();
                return;
            }
            "escape" => {
                self.close(true, window, cx);
                cx.stop_propagation();
                return;
            }
            "tab" => {
                self.tab_out(event, window, cx);
                return;
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Focusable for SplitButton {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.primary_focus.clone()
    }
}

/// The row a menu highlights as it opens, of `first`, its first row that can be picked.
fn highlighted_on_open(by_pointer: bool, highlight_on_pointer_open: bool, first: Option<usize>) -> Option<usize> {
    first.filter(|_| !by_pointer || highlight_on_pointer_open)
}

/// Tailwind's `ease-out` and `duration-200` of both buttons' `transition-[background-color,border-color,box-shadow,
/// transform]` (which `cn` keeps over their `transition-colors`): the hover's colors and `active:scale-[0.98]`.
/// Where a menu `height` tall opens with that much room below and above the ▾.
fn placement(side: SplitButtonMenuSide, height: Pixels, below: Pixels, above: Pixels) -> Placement {
    match side {
        SplitButtonMenuSide::Bottom => Placement::Bottom,
        SplitButtonMenuSide::Top => Placement::Top,
        SplitButtonMenuSide::Auto if below < height && above > height => Placement::Top,
        SplitButtonMenuSide::Auto => Placement::Bottom,
    }
}

const BUTTON_TRANSITION: Tween = Tween::new(0.2, Easing::CubicBezier(0., 0., 0.2, 1.));

/// EasyUI's own snappy spring for this component (not the shared `springSnappy`).
const SPRING_SNAPPY: Spring = Spring::new(400., 25., 0.5);

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors of a variant at rest and hovered: ground, border, text.
struct Colors {
    bg: (Hsla, Hsla),
    border: Option<(Hsla, Hsla)>,
    text: Hsla,
}

impl Colors {
    fn of(variant: SplitButtonVariant, theme: &Theme) -> Self {
        let dark = theme.is_dark();
        match variant {
            SplitButtonVariant::Outline => Colors {
                bg: (theme.surface_raised.opacity(0.), theme.surface_raised),
                border: Some((theme.border_hover, theme.border_hover)),
                text: theme.text_primary,
            },
            SplitButtonVariant::Primary if dark => Colors {
                bg: (hsla(0xf5f5f5), hsla(WHITE)),
                border: None,
                text: hsla(0x050505),
            },
            SplitButtonVariant::Primary => Colors {
                bg: (theme.bg, hsla(0x000000)),
                border: None,
                text: theme.text_primary,
            },
            SplitButtonVariant::Secondary if dark => Colors {
                bg: (theme.surface_raised, theme.surface_hover),
                border: Some((theme.border, theme.border_hover)),
                text: theme.text_primary,
            },
            SplitButtonVariant::Secondary => Colors {
                bg: (hsla(0xf4f4f9), hsla(0xececf2)),
                border: Some((hsla(0xe3e3e8), hsla(0xd2d2d8))),
                text: hsla(0x151515),
            },
            SplitButtonVariant::Danger => Colors {
                bg: if dark {
                    (hsla(0xdc2626).opacity(0.9), hsla(0xef4444))
                } else {
                    (hsla(0xdc2626), hsla(0xe23f3f))
                },
                border: None,
                text: hsla(WHITE),
            },
            SplitButtonVariant::Info => Colors {
                bg: if dark {
                    (hsla(0x3b82f6).opacity(0.9), hsla(0x60a5fa))
                } else {
                    (hsla(0x3b82f6), hsla(0x529bf8))
                },
                border: None,
                text: hsla(WHITE),
            },
        }
    }
}

/// Which half of the button: the primary action or the chevron.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Half {
    Primary,
    Chevron,
}

impl Render for SplitButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id: ElementId = ("split-button", cx.entity_id()).into();
        let theme = cx.theme().clone();
        let colors = self.resolved_colors(&theme);
        let metrics = self.resolved_metrics();
        let motions = self.resolved_motion();
        let outlined = self.variant == SplitButtonVariant::Outline;
        let size = self.size;
        let radius = px(metrics.radius);
        let enabled = !self.disabled;

        let rotation = motion::animate(
            window,
            cx,
            child_id(&id, "chevron"),
            if self.open { 180. } else { 0. },
            motions.chevron,
        );
        let menu_transition = match motions.exit {
            Some(exit) if !self.open => exit,
            _ => motions.enter,
        };
        let presence = motion::presence(window, cx, child_id(&id, "menu"), self.open, menu_transition)
            .filter(|_| self.open || motions.exit.is_some());

        let half = |which: Half, window: &mut Window, cx: &mut Context<Self>| -> AnyElement {
            let key = child_id(&id, if which == Half::Primary { "primary" } else { "toggle" });
            let focus = match which {
                Half::Primary => self.primary_focus.clone(),
                Half::Chevron => self.chevron_focus.clone(),
            }
            .tab_stop(enabled);
            let pointer = Pointer::of(window, cx, &key);
            let now = pointer.clone();
            let active_key = pressable::key_press(window, cx, &key, "active-key", &focus);
            let click_key = pressable::key_press(window, cx, &key, "click-key", &focus);
            let active = now.pressed || *active_key.read(cx);
            let scale = motion::animate(
                window,
                cx,
                child_id(&key, "scale"),
                if active && enabled { metrics.press_scale } else { 1. },
                motions.hover,
            );
            let hover = motion::animate(
                window,
                cx,
                child_id(&key, "hover"),
                if now.hovered && enabled { 1. } else { 0. },
                motions.hover,
            );
            // `.focus-ring`: its color does not move, as `outline-color` is not in the transition. The buttons'
            // group clips it (`overflow-hidden`): only the side next to the other button shows.
            let outline = (enabled && focus::is_focus_visible(&focus, window, cx))
                .then(|| pressable::scaled(scale).child(focus::focus_ring(px(0.), colors.focus_ring)));
            let pick = |rest: Hsla, hovered: Hsla| motion::mix_css(rest, hovered, hover);
            // The outlined button's edge is the group's, not each half's.
            let edge = if colors.border.is_some() && !outlined { 1. } else { 0. };
            let (width, padding_x) = match which {
                Half::Primary => (None, metrics.padding_x),
                Half::Chevron => (metrics.chevron_width, metrics.chevron_padding_x),
            };
            let padding_y = if metrics.height.is_some() {
                0.
            } else {
                metrics.padding_y
            };
            let ground = pressable::scaled(scale)
                .bg(pick(colors.background, colors.background_hover))
                .when_some(colors.border.filter(|_| !outlined), |ground, border| {
                    let hovered = colors.border_hover.unwrap_or(border);
                    ground.border_1().border_color(pick(border, hovered))
                })
                .map(|ground| match which {
                    Half::Primary => ground.rounded_l(radius),
                    Half::Chevron => ground.rounded_r(radius),
                });
            let mut button = div()
                .id(key)
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .px(px(padding_x + edge))
                .py(px(padding_y + edge))
                .when_some(metrics.height, |button, height| button.h(px(height)))
                .when_some(width, |button, width| button.w(px(width)).px(px(0.)))
                .when(outlined && which == Half::Chevron, |button| {
                    button
                        .border_l_1()
                        .when_some(colors.border, |button, border| button.border_color(border))
                })
                .text_color(colors.text)
                .child(ground);
            button = pointer.track(button);
            if enabled {
                button = pressable::track_key_press(button, &active_key, ACTIVE_KEYS);
                button = pressable::track_key_press(button, &click_key, CLICK_KEYS);
                button = button.cursor_pointer().track_focus(&focus);
            }
            let button = button.children(outline);
            match which {
                Half::Primary => {
                    let on_click = self.on_click.clone();
                    let mut content = div().relative().flex().items_center().font_weight(FontWeight::MEDIUM);
                    content = match size {
                        SplitButtonSize::Sm => content.gap_1p5().tw_text_xs(),
                        SplitButtonSize::Md => content.gap_2().tw_text_sm(),
                        SplitButtonSize::Lg => content.gap_2p5().tw_text_base(),
                    };
                    button
                        .when(enabled, |button| {
                            button.on_click(move |event, window, cx| {
                                // A key that went down on the menu (which moved the focus here) does not click.
                                if event.is_keyboard() && !*click_key.read(cx) {
                                    return;
                                }
                                if let Some(on_click) = &on_click {
                                    on_click(event, window, cx);
                                }
                            })
                        })
                        .child(content.child(self.label.clone()))
                        .into_any_element()
                }
                Half::Chevron => button
                    .when(enabled && self.open_on_press, |button| {
                        button.on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, window, cx| this.toggle(false, window, cx)),
                        )
                    })
                    .when(enabled, |button| {
                        button.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                            // A key that went down on the menu (which moved the focus here) does not click.
                            if event.is_keyboard() && !*click_key.read(cx) {
                                return;
                            }
                            // A press of the mouse already did it.
                            if this.open_on_press && !event.is_keyboard() {
                                return;
                            }
                            this.toggle(event.is_keyboard(), window, cx)
                        }))
                    })
                    .child(
                        div().relative().child(
                            Icon::new(IconName::ChevronDown)
                                .color(colors.text)
                                .rotate(radians(rotation.to_radians())),
                        ),
                    )
                    .child({
                        let this = cx.entity().downgrade();
                        layout::on_bounds(move |bounds, _, cx| {
                            this.update(cx, |this, _| this.chevron = bounds).ok();
                        })
                    })
                    .into_any_element(),
            }
        };

        let primary = half(Half::Primary, window, cx);
        let chevron = half(Half::Chevron, window, cx);
        let divider = (!outlined).then(|| div().my_1p5().w(px(1.)).flex_none().bg(colors.divider));

        // The menu matches `:where([tabindex]):focus-visible` after a key opened it.
        let menu_outline = focus::is_focus_visible(&self.menu_focus, window, cx);
        let menu = presence.map(|progress| {
            let entering = self.open;
            let from = if entering {
                motions.enter_scale
            } else {
                motions.exit_scale
            };
            let scale = motion::lerp(from, 1., progress);
            let shift = if entering {
                let from = motions.enter_shift;
                motion::lerp(
                    if self.placement == Placement::Bottom {
                        -from
                    } else {
                        from
                    },
                    0.,
                    progress,
                )
            } else {
                0.
            };
            let menu_text_xs = size == SplitButtonSize::Sm;
            let items = self.options.iter().enumerate().map(|(index, option)| {
                let active = self.active_index == Some(index) && !option.disabled;
                let disabled = option.disabled;
                let text = if disabled {
                    colors.item_text_disabled
                } else if option.danger {
                    colors.item_text_danger
                } else if active {
                    colors.item_text_active
                } else {
                    colors.item_text
                };
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(child_id(&id, "option")),
                        index.to_string().into(),
                    ))
                    .flex()
                    .w_full()
                    .items_center()
                    .gap(px(metrics.item_gap))
                    .rounded(theme.rounded_lg())
                    .px(px(metrics.item_padding_x))
                    .py(px(metrics.item_padding_y))
                    .font_weight(metrics.item_weight)
                    .map(|item| {
                        if menu_text_xs {
                            item.tw_text_xs()
                        } else {
                            item.tw_text_sm()
                        }
                    })
                    .text_color(text)
                    .when(active, |item| item.bg(colors.item_background_active))
                    .when(!disabled, |item| {
                        item.cursor_pointer()
                            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                if *hovered && this.active_index != Some(index) {
                                    this.active_index = Some(index);
                                    cx.notify();
                                }
                            }))
                            .on_click(cx.listener(move |this, _, window, cx| this.select(index, false, window, cx)))
                    })
                    .children(option.icon.map(|icon| Icon::new(icon).size(px(14.)).color(text)))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(option.label.clone()),
                    )
            });
            let this = cx.entity().downgrade();
            let face = if motions.scale_from_center {
                div().absolute().inset(relative((1. - scale) / 2.))
            } else {
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .left(relative(1. - scale))
                    .bottom(relative(1. - scale))
            };
            let boxed = div()
                .id(child_id(&id, "menu-box"))
                .track_focus(&self.menu_focus)
                .on_key_down(cx.listener(Self::menu_key_down))
                .min_w(px(metrics.menu_min_width))
                .when_some(metrics.menu_max_width, |menu, width| menu.max_w(px(width)))
                // `p-1` and the 1px border, which the ground below draws out of the flow.
                .p(px(metrics.menu_padding))
                .opacity(progress.clamp(0., 1.))
                .child(
                    // `origin-top-right`: the ground grows from the menu's top right corner.
                    face.rounded(theme.rounded_xl())
                        .border_1()
                        .border_color(colors.menu_border)
                        .bg(colors.menu_background)
                        .shadow(colors.menu_shadow.clone())
                        .when(menu_outline, |ground| {
                            ground.child(
                                pressable::border_box(1.)
                                    .child(focus::focus_visible(theme.rounded_xl(), theme.indicator_active)),
                            )
                        }),
                )
                .child(div().relative().flex().flex_col().children(items))
                .child(layout::on_bounds(move |bounds, _, cx| {
                    this.update(cx, |this, _| this.menu = bounds).ok();
                }));
            let top = self.placement == Placement::Top;
            let offset = metrics.menu_offset;
            match metrics.window_margin {
                None => {
                    let placed = boxed.absolute().right_0().map(|menu| {
                        if top {
                            menu.bottom(relative(1.)).mb(px(offset - shift))
                        } else {
                            menu.top(relative(1.)).mt(px(offset + shift))
                        }
                    });
                    deferred(placed).with_priority(1).into_any_element()
                }
                Some(margin) => {
                    let (corner, y) = if top {
                        (Anchor::BottomRight, shift - offset)
                    } else {
                        (Anchor::TopRight, offset + shift)
                    };
                    let anchor = div().absolute().right_0();
                    let anchor = if top { anchor.top_0() } else { anchor.bottom_0() };
                    anchor
                        .child(
                            deferred(
                                anchored()
                                    .anchor(corner)
                                    .offset(point(px(0.), px(y)))
                                    .snap_to_window_with_margin(px(margin))
                                    .child(boxed),
                            )
                            .with_priority(1),
                        )
                        .into_any_element()
                }
            }
        });

        div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_none()
            .on_mouse_down_out(cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                if this.open && !this.menu.contains(&event.position) {
                    this.open = false;
                    this.opened_by_user(false, window, cx);
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .overflow_hidden()
                    .when(outlined, |group| {
                        group
                            .rounded(radius)
                            .border_1()
                            .border_color(colors.border.unwrap_or(gpui::transparent_black()))
                    })
                    .when(!enabled, |group| group.opacity(metrics.disabled_opacity))
                    .child(primary)
                    .children(divider)
                    .child(chevron),
            )
            .children(menu)
    }
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::{
        Placement, SplitButtonMenuSide, SplitButtonMetrics, SplitButtonSize, SplitButtonVariant, highlighted_on_open,
        placement,
    };

    #[test]
    fn the_menu_opens_on_the_side_asked_or_where_there_is_room() {
        let at = |side, below: f32, above: f32| placement(side, px(100.), px(below), px(above)) == Placement::Top;
        assert!(!at(SplitButtonMenuSide::Auto, 200., 200.));
        assert!(at(SplitButtonMenuSide::Auto, 50., 200.));
        assert!(!at(SplitButtonMenuSide::Auto, 50., 50.));
        assert!(at(SplitButtonMenuSide::Top, 200., 0.));
        assert!(!at(SplitButtonMenuSide::Bottom, 0., 200.));
    }

    #[test]
    fn the_outlined_button_has_fixed_halves_and_the_others_their_padding() {
        let outline = SplitButtonMetrics::of(SplitButtonSize::Md, SplitButtonVariant::Outline);
        assert_eq!(
            (outline.height, outline.chevron_width, outline.padding_x),
            (Some(36.), Some(36.), 16.)
        );
        let primary = SplitButtonMetrics::of(SplitButtonSize::Md, SplitButtonVariant::Primary);
        assert_eq!((primary.height, primary.padding_x, primary.padding_y), (None, 20., 10.));
        assert_eq!((primary.press_scale, primary.disabled_opacity), (0.98, 0.3));
    }

    #[test]
    fn only_a_pointer_opens_a_menu_with_no_row_highlighted() {
        assert_eq!(highlighted_on_open(true, false, Some(1)), None);
        assert_eq!(highlighted_on_open(false, false, Some(1)), Some(1));
        assert_eq!(highlighted_on_open(true, true, Some(1)), Some(1));
        assert_eq!(highlighted_on_open(false, false, None), None);
    }
}
