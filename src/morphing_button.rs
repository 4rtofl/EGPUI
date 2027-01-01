// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Morphing Button (<https://easyui.site/components/morphing-button>).
//!
//! ## Differences from EasyUI
//!
//! - The 0.97 scale when pressed applies to the background, border, shadow and focus ring, resizing them about the
//!   center; the size of the contents does not change.
//! - The `scale` (from 0.8) with which the success and error contents come and go is left out, so that the button's
//!   width does not move, and they come and go with opacity alone.
//! - The vertical movement of the contents (`y`) moves the `top` of `relative()`.
//! - When the focused button starts loading (disabled), the browser drops the focus. Here the button keeps the focus
//!   but hides the ring, and no longer takes keys. The next Tab moves on to what follows the button, as in the browser.

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px, radians, rgb,
};
use std::sync::Arc;

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, OutlineTransition, TAP_KEYS, child_id};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::{EMERALD_400, ROSE_400, ROSE_500, WHITE};
use crate::theme::{ActiveTheme, Theme};

/// What a [`MorphingButton`] shows: its action, or how the action went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MorphingButtonStatus {
    /// The action, ready to run.
    #[default]
    Idle,
    /// A spinner: the action is running. The button takes no clicks.
    Loading,
    /// A green check: the action worked.
    Success,
    /// A red alert: the action failed.
    Error,
}

/// The look of a [`MorphingButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MorphingButtonVariant {
    /// Light and filled.
    #[default]
    Primary,
    /// On a surface, with a border.
    Secondary,
    /// Red: removes or stops something.
    Danger,
    /// No ground until hovered.
    Ghost,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A button that keeps its shape while its label and icon change with an asynchronous action's status.
///
/// ```no_run
/// use egpui::{MorphingButton, MorphingButtonStatus};
/// # fn view(saving: bool) -> impl gpui::IntoElement {
/// MorphingButton::new("save").status(if saving {
///     MorphingButtonStatus::Loading
/// } else {
///     MorphingButtonStatus::Idle
/// })
/// # }
/// ```
#[derive(IntoElement)]
pub struct MorphingButton {
    id: ElementId,
    status: MorphingButtonStatus,
    idle_text: SharedString,
    loading_text: SharedString,
    success_text: SharedString,
    error_text: SharedString,
    variant: MorphingButtonVariant,
    idle_icon: Option<AnyElement>,
    success_icon: Option<AnyElement>,
    error_icon: Option<AnyElement>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl MorphingButton {
    /// An idle, primary button: "Save Changes" with a save icon.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            status: MorphingButtonStatus::default(),
            idle_text: "Save Changes".into(),
            loading_text: "Saving...".into(),
            success_text: "Saved".into(),
            error_text: "Failed".into(),
            variant: MorphingButtonVariant::default(),
            idle_icon: None,
            success_icon: None,
            error_icon: None,
            disabled: false,
            on_click: None,
        }
    }

    /// What the button shows.
    pub fn status(mut self, status: MorphingButtonStatus) -> Self {
        self.status = status;
        self
    }

    /// The label while idle.
    pub fn idle_text(mut self, text: impl Into<SharedString>) -> Self {
        self.idle_text = text.into();
        self
    }

    /// The label while loading.
    pub fn loading_text(mut self, text: impl Into<SharedString>) -> Self {
        self.loading_text = text.into();
        self
    }

    /// The label after a success.
    pub fn success_text(mut self, text: impl Into<SharedString>) -> Self {
        self.success_text = text.into();
        self
    }

    /// The label after an error.
    pub fn error_text(mut self, text: impl Into<SharedString>) -> Self {
        self.error_text = text.into();
        self
    }

    /// The look of the button.
    pub fn variant(mut self, variant: MorphingButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The icon while idle, in place of the save icon.
    pub fn idle_icon(mut self, icon: impl IntoElement) -> Self {
        self.idle_icon = Some(icon.into_any_element());
        self
    }

    /// The icon after a success, in place of the green check.
    pub fn success_icon(mut self, icon: impl IntoElement) -> Self {
        self.success_icon = Some(icon.into_any_element());
        self
    }

    /// The icon after an error, in place of the red alert.
    pub fn error_icon(mut self, icon: impl IntoElement) -> Self {
        self.error_icon = Some(icon.into_any_element());
        self
    }

    /// Dims the button and stops it from being clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` when the button is clicked (not while loading or disabled).
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors of a variant at rest and hovered: ground, border, text.
struct Colors {
    bg: (Hsla, Hsla),
    border: (Hsla, Hsla),
    text: (Hsla, Hsla),
}

impl Colors {
    fn of(variant: MorphingButtonVariant, theme: &Theme) -> Self {
        let clear = gpui::transparent_black();
        match variant {
            MorphingButtonVariant::Primary => Colors {
                bg: (hsla(0xfafafa), hsla(WHITE)),
                border: (clear, clear),
                text: (hsla(0x050505), hsla(0x050505)),
            },
            MorphingButtonVariant::Secondary => Colors {
                bg: (theme.surface, theme.surface_raised),
                border: (theme.border, theme.border_hover),
                text: (theme.text_primary, theme.text_primary),
            },
            MorphingButtonVariant::Danger => Colors {
                bg: (hsla(ROSE_500).opacity(0.1), hsla(ROSE_500)),
                border: (hsla(ROSE_500).opacity(0.3), hsla(ROSE_500).opacity(0.3)),
                text: (hsla(ROSE_400), hsla(WHITE)),
            },
            MorphingButtonVariant::Ghost => Colors {
                bg: (clear, theme.surface),
                border: (clear, clear),
                text: (theme.text_secondary, theme.text_primary),
            },
        }
    }
}

/// The status drawn now: the prop's, or the one before it while it leaves (`AnimatePresence mode="wait"`).
struct Shown {
    status: MorphingButtonStatus,
    /// Whether `status` is the one the button was first drawn with, which shows without entering
    /// (`initial={false}`).
    first: bool,
}

impl MorphingButtonStatus {
    fn index(self) -> usize {
        match self {
            MorphingButtonStatus::Idle => 0,
            MorphingButtonStatus::Loading => 1,
            MorphingButtonStatus::Success => 2,
            MorphingButtonStatus::Error => 3,
        }
    }

    /// How far up (negative) or down the content starts when it enters, and ends when it leaves.
    fn offsets(self) -> (f32, f32) {
        match self {
            MorphingButtonStatus::Idle => (-6., 6.),
            MorphingButtonStatus::Loading => (6., -6.),
            MorphingButtonStatus::Success | MorphingButtonStatus::Error => (0., 0.),
        }
    }
}

impl RenderOnce for MorphingButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let status = self.status;
        let blocked = self.disabled || status == MorphingButtonStatus::Loading;
        let pointer = Pointer::of(window, cx, &id);
        let now = pointer.clone();
        // A `<button>`: a tab stop unless disabled. A browser takes the focus away from a button that turns disabled;
        // GPUI would then send the keys to no element, so the button keeps the focus (Tab goes on from it) but is
        // `away`: no outline and no keys, until the focus leaves it.
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), !blocked);
        let focused = focus.is_focused(window);
        let away = window.use_keyed_state(child_id(&id, "away"), cx, |_, _| false);
        if *away.read(cx) != (focused && (blocked || *away.read(cx))) {
            away.update(cx, |away, _| *away = !*away);
        }
        let away = *away.read(cx);
        let key_press = pressable::key_press(window, cx, &id, "key-press", &focus);
        let key_pressed = *key_press.read(cx) && !away;
        let focus_visible = !away && focus::is_focus_visible(&focus, window, cx);
        let shown = window.use_keyed_state(child_id(&id, "shown"), cx, |_, _| Shown { status, first: true });

        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if (now.pressed || key_pressed) && !blocked {
                0.97
            } else {
                1.
            },
            Spring::SNAPPY,
        );
        let hover = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if now.hovered { 1. } else { 0. },
            Tween::tailwind(0.2),
        );

        // The status on screen leaves before the new one enters; each status has its own presence, so the new one
        // starts from 0 and the old one carries on from where it was.
        let presence_key = |status: MorphingButtonStatus| {
            gpui::ElementId::NamedChild(Arc::new(child_id(&id, "presence")), status.index().to_string().into())
        };
        let (mut drawn, first) = {
            let shown = shown.read(cx);
            (shown.status, shown.first)
        };
        let mut progress = if drawn == status {
            if first {
                motion::animate(window, cx, presence_key(drawn), 1., Spring::SNAPPY)
            } else {
                motion::animate_from(window, cx, presence_key(drawn), 0., 1., Spring::SNAPPY)
            }
        } else {
            motion::animate(window, cx, presence_key(drawn), 0., Spring::SNAPPY)
        };
        if drawn != status && progress == 0. {
            drawn = status;
            shown.update(cx, |shown, _| *shown = Shown { status, first: false });
            progress = motion::animate_from(window, cx, presence_key(drawn), 0., 1., Spring::SNAPPY);
        }
        let leaving = drawn != status;
        let (enter_y, exit_y) = drawn.offsets();
        let y = motion::lerp(if leaving { exit_y } else { enter_y }, 0., progress);

        let theme = cx.theme();
        let colors = Colors::of(self.variant, theme);
        let pick = |(rest, hovered): (Hsla, Hsla)| motion::mix_css(rest, hovered, hover);
        let text = pick(colors.text);
        let radius = theme.rounded_lg();
        let accent_ring = theme.accent_ring;

        let small = |name: IconName, color: Hsla| Icon::new(name).size(px(14.)).color(color);
        let (icon, label, color, weight): (AnyElement, SharedString, Hsla, FontWeight) = match drawn {
            MorphingButtonStatus::Idle => (
                self.idle_icon
                    .unwrap_or_else(|| small(IconName::Save, text).into_any_element()),
                self.idle_text,
                text,
                FontWeight::MEDIUM,
            ),
            MorphingButtonStatus::Loading => (
                small(IconName::LoaderCircle, text)
                    .with_animation(
                        child_id(&id, "spin"),
                        Tween::new(1., Easing::Linear).animation().repeat(),
                        |icon, delta| icon.rotate(radians(delta * std::f32::consts::TAU)),
                    )
                    .into_any_element(),
                self.loading_text,
                text,
                FontWeight::MEDIUM,
            ),
            MorphingButtonStatus::Success => (
                self.success_icon
                    .unwrap_or_else(|| small(IconName::Check, hsla(EMERALD_400)).into_any_element()),
                self.success_text,
                hsla(EMERALD_400),
                FontWeight::SEMIBOLD,
            ),
            MorphingButtonStatus::Error => (
                self.error_icon
                    .unwrap_or_else(|| small(IconName::CircleAlert, hsla(ROSE_400)).into_any_element()),
                self.error_text,
                hsla(ROSE_400),
                FontWeight::SEMIBOLD,
            ),
        };

        // `.focus-ring`, moved by `transition-all duration-200`.
        let outline = pressable::css_outline(
            window,
            cx,
            child_id(&id, "outline"),
            focus_visible,
            radius,
            1.,
            1.,
            accent_ring,
            OutlineTransition::All(Tween::tailwind(0.2), text),
        );
        let element = div().id(id).relative().flex().flex_none().track_focus(&focus);
        let element = pressable::track_key_press(pointer.track(element), &key_press, TAP_KEYS)
            .when(!blocked, |button| button.cursor_pointer())
            .when(self.disabled, |button| button.opacity(0.3));
        let element = match self.on_click {
            Some(on_click) if !blocked => element.on_click(move |event, window, cx| {
                if !(away && event.is_keyboard()) {
                    on_click(event, window, cx);
                }
            }),
            _ => element,
        };
        element
            .child(
                pressable::scaled(scale)
                    .rounded(radius)
                    .bg(pick(colors.bg))
                    .border_1()
                    .border_color(pick(colors.border))
                    .when(self.variant == MorphingButtonVariant::Primary, |ground| {
                        ground.tw_shadow_xs()
                    }),
            )
            .child(
                // The content's box, clipped as EasyUI's `overflow-hidden`; it keeps the button's padding (with 1px
                // for the border the ground draws) so the ground's shadow is not clipped.
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_w(px(120.))
                    .min_h(px(38.))
                    .px(px(17.))
                    .py(px(9.))
                    .overflow_hidden()
                    .rounded(radius)
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(
                        div()
                            .relative()
                            .top(px(y))
                            .flex()
                            .items_center()
                            .gap_2()
                            .opacity(progress.clamp(0., 1.))
                            .text_color(color)
                            .font_weight(weight)
                            .child(icon)
                            .child(label),
                    ),
            )
            .children(outline.map(|outline| pressable::scaled(scale).child(outline)))
    }
}
