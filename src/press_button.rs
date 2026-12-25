// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's PressButton (<https://easyui.site/components/press-button>).
//!
//! ## Differences from EasyUI
//!
//! - The motion of a press, which shrinks the button by different factors across and down (`scaleX`, `scaleY` and the
//!   `scale: 0.97` of `whileTap`), is applied to the ground, the border and the focus ring, which change size about
//!   their center. The content keeps its size.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled,
    Window, div, prelude::*, px,
};

use crate::focus::{self, keyed_focus};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::pointer::Pointer;
use crate::pressable::{self, OutlineTransition, TAP_KEYS, child_id};
use crate::tailwind::TailwindText;
use crate::theme::{ActiveTheme, Theme};

/// The look of a [`PressButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PressButtonVariant {
    /// Filled with the text color: the main action.
    #[default]
    Primary,
    /// On a surface, with a border.
    Secondary,
    /// Only a border.
    Outline,
    /// No ground until hovered, and no [`PressButtonSize`] (EasyUI gives a ghost button no size's height, padding
    /// or radius).
    Ghost,
}

/// The size of a [`PressButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PressButtonSize {
    /// 32px high.
    Sm,
    /// 40px high.
    #[default]
    Md,
    /// 48px high.
    Lg,
    /// A 40px square, for a button with only an icon.
    Icon,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A button that squashes a little while pressed, more down than across, and settles back with a slight overshoot.
///
/// ```no_run
/// use egpui::{PressButton, PressButtonVariant};
/// use gpui::ParentElement as _;
/// # fn view() -> impl gpui::IntoElement {
/// PressButton::new("save").variant(PressButtonVariant::Primary).child("Save changes")
/// # }
/// ```
#[derive(IntoElement)]
pub struct PressButton {
    id: ElementId,
    variant: PressButtonVariant,
    size: PressButtonSize,
    press_strength: f32,
    full_width: bool,
    disabled: bool,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl PressButton {
    /// A primary, medium button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: PressButtonVariant::default(),
            size: PressButtonSize::default(),
            press_strength: 0.04,
            full_width: false,
            disabled: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// The look of the button.
    pub fn variant(mut self, variant: PressButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The size of the button. A [`PressButtonVariant::Ghost`] button takes none.
    pub fn size(mut self, size: PressButtonSize) -> Self {
        self.size = size;
        self
    }

    /// How much a press squashes the button, from 0.01 to 0.06 (values outside are taken as the nearest end).
    pub fn press_strength(mut self, strength: f32) -> Self {
        self.press_strength = strength;
        self
    }

    /// Makes the button as wide as its parent.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Dims the button and stops it from being pressed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` when the button is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for PressButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// The colors of a variant at rest and hovered: ground, border, text.
struct Colors {
    bg: (Hsla, Hsla),
    border: (Hsla, Hsla),
    text: (Hsla, Hsla),
}

impl Colors {
    fn of(variant: PressButtonVariant, theme: &Theme) -> Self {
        let clear = gpui::transparent_black();
        match variant {
            PressButtonVariant::Primary => Colors {
                bg: (theme.text_primary, theme.text_primary),
                border: (clear, clear),
                text: (theme.bg, theme.bg),
            },
            PressButtonVariant::Secondary => Colors {
                bg: (theme.surface, theme.surface_hover),
                border: (theme.border, theme.border_hover),
                text: (theme.text_primary, theme.text_primary),
            },
            PressButtonVariant::Outline => Colors {
                bg: (clear, theme.surface),
                border: (theme.border, theme.border_hover),
                text: (theme.text_primary, theme.text_primary),
            },
            PressButtonVariant::Ghost => Colors {
                bg: (clear, theme.surface),
                border: (clear, clear),
                text: (theme.text_secondary, theme.text_primary),
            },
        }
    }
}

impl RenderOnce for PressButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let enabled = !self.disabled;
        let pointer = Pointer::of(window, cx, &id);
        let now = pointer.clone();
        // A `<button>`: a tab stop unless disabled. framer-motion's `onTapStart` and `whileTap` follow Enter too.
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), enabled);
        let key_press = pressable::key_press(window, cx, &id, "key-press", &focus);
        let pressed = (now.pressed || *key_press.read(cx)) && enabled;
        let focus_visible = enabled && focus::is_focus_visible(&focus, window, cx);
        let compression = self.press_strength.clamp(0.01, 0.06);

        let squash_x = motion::animate(
            window,
            cx,
            child_id(&id, "scale-x"),
            if pressed { 1. - compression } else { 1. },
            Spring::SNAPPY,
        );
        let squash_y = motion::animate(
            window,
            cx,
            child_id(&id, "scale-y"),
            if pressed { 1. - compression * 1.6 } else { 1. },
            Spring::SNAPPY,
        );
        let tap = motion::animate(
            window,
            cx,
            child_id(&id, "tap"),
            if pressed { 0.97 } else { 1. },
            Spring::SNAPPY,
        );
        let hover = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if now.hovered && enabled { 1. } else { 0. },
            Tween::TAILWIND,
        );

        let theme = cx.theme();
        let colors = Colors::of(self.variant, theme);
        let pick = |(rest, hovered): (Hsla, Hsla)| motion::mix_css(rest, hovered, hover);
        let accent_ring = theme.accent_ring;
        let sized = self.variant != PressButtonVariant::Ghost;
        let radius: Pixels = if !sized {
            px(0.)
        } else if self.size == PressButtonSize::Sm {
            theme.rounded_md()
        } else {
            theme.rounded_lg()
        };

        let text = pick(colors.text);
        // `.focus-ring`, its color moved by `transition-colors duration-150`.
        let outline = pressable::css_outline(
            window,
            cx,
            child_id(&id, "outline"),
            focus_visible,
            radius,
            1.,
            1.,
            accent_ring,
            OutlineTransition::Colors(Tween::TAILWIND, text),
        );
        // The 1px border is drawn by the ground below; the padding makes room for it.
        let mut element = div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .p(px(1.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(text);
        if sized {
            element = match self.size {
                PressButtonSize::Sm => element.h_8().px(px(15.)).tw_text_xs().gap_1p5(),
                PressButtonSize::Md => element.h_10().px(px(19.)).tw_text_sm().gap_2(),
                PressButtonSize::Lg => element.h_12().px(px(25.)).tw_text_base().gap_2p5(),
                PressButtonSize::Icon => element.size_10().flex_none(),
            };
        }
        if self.variant == PressButtonVariant::Primary {
            element = element.opacity(motion::lerp(1., 0.9, hover));
        }
        if self.full_width {
            element = element.w_full();
        }
        let element = if enabled {
            let element = pointer.track(element).cursor_pointer();
            let element = pressable::track_key_press(element, &key_press, TAP_KEYS).track_focus(&focus);
            match self.on_click {
                Some(on_click) => element.on_click(on_click),
                None => element,
            }
        } else {
            element.opacity(0.3)
        };

        element
            .child(
                pressable::scaled_xy(squash_x * tap, squash_y * tap)
                    .rounded(radius)
                    .bg(pick(colors.bg))
                    .border_1()
                    .border_color(pick(colors.border)),
            )
            .child(div().relative().flex().items_center().gap_2().children(self.children))
            .children(outline.map(|outline| pressable::scaled_xy(squash_x * tap, squash_y * tap).child(outline)))
    }
}
