// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Magnetic Button (<https://easyui.site/components/magnetic-button>).
//!
//! ## Differences from EasyUI
//!
//! - The pull toward the pointer (`x`, `y`) moves the `left` and `top` of `relative()`.
//! - The 0.96 scale when pressed applies to the background, border, shadow and focus ring, resizing them about the
//!   center; the size of the contents does not change.
//! - The hover glow (a three-color gradient with `blur-sm`) is not blurred, and is drawn as 2 two-color gradients side
//!   by side.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled,
    Window, div, linear_color_stop, linear_gradient, prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::layout::Measured;
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::pointer::Pointer;
use crate::pressable::{self, OutlineTransition, TAP_KEYS, child_id};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, Theme};

/// The look of a [`MagneticButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MagneticButtonVariant {
    /// Light and filled: the main action.
    #[default]
    Primary,
    /// On a surface, with a border.
    Secondary,
    /// Only a border.
    Outline,
    /// No ground until hovered.
    Ghost,
}

/// The size of a [`MagneticButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MagneticButtonSize {
    /// Extra-small text.
    Sm,
    /// Small text.
    #[default]
    Md,
    /// Base text.
    Lg,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A button that leans toward the pointer while the pointer is over it, and springs back when it leaves.
///
/// ```no_run
/// use egpui::{MagneticButton, MagneticButtonSize};
/// use gpui::ParentElement as _;
/// # fn view() -> impl gpui::IntoElement {
/// MagneticButton::new("magnetic").size(MagneticButtonSize::Lg).strength(0.4).child("Magnetic Button")
/// # }
/// ```
#[derive(IntoElement)]
pub struct MagneticButton {
    id: ElementId,
    strength: f32,
    variant: MagneticButtonVariant,
    size: MagneticButtonSize,
    glow: bool,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl MagneticButton {
    /// A primary, medium button with a pull of 0.35 and a glow.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            strength: 0.35,
            variant: MagneticButtonVariant::default(),
            size: MagneticButtonSize::default(),
            glow: true,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// How far the button leans: the part of the pointer's distance from its center that it moves.
    pub fn strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }

    /// The look of the button.
    pub fn variant(mut self, variant: MagneticButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The size of the button.
    pub fn size(mut self, size: MagneticButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Whether a faint light crosses the button while it is hovered.
    pub fn glow(mut self, glow: bool) -> Self {
        self.glow = glow;
        self
    }

    /// Runs `handler` when the button is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for MagneticButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// EasyUI's `useSpring(0, { stiffness: 280, damping: 20 })`.
const PULL_SPRING: Spring = Spring::new(280., 20., 1.);

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors of a variant at rest and hovered: ground, border, text.
struct Colors {
    bg: (Hsla, Hsla),
    border: Option<(Hsla, Hsla)>,
    text: (Hsla, Hsla),
}

impl Colors {
    fn of(variant: MagneticButtonVariant, theme: &Theme) -> Self {
        let clear = gpui::transparent_black();
        match variant {
            MagneticButtonVariant::Primary => Colors {
                bg: (hsla(0xfafafa), hsla(WHITE)),
                border: None,
                text: (hsla(0x050505), hsla(0x050505)),
            },
            MagneticButtonVariant::Secondary => Colors {
                bg: (theme.surface, theme.surface_raised),
                border: Some((theme.border, theme.border_hover)),
                text: (theme.text_primary, theme.text_primary),
            },
            MagneticButtonVariant::Outline => Colors {
                bg: (clear, theme.surface),
                border: Some((theme.border, theme.border_hover)),
                text: (theme.text_primary, theme.text_primary),
            },
            MagneticButtonVariant::Ghost => Colors {
                bg: (clear, theme.surface),
                border: None,
                text: (theme.text_secondary, theme.text_primary),
            },
        }
    }
}

/// The pointer's pull: where the springs head.
#[derive(Clone, Copy, Default)]
struct Pull {
    x: f32,
    y: f32,
}

impl RenderOnce for MagneticButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let pointer = Pointer::of(window, cx, &id);
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let key_press = pressable::key_press(window, cx, &id, "key-press", &focus);
        let mut now = pointer.clone();
        now.pressed |= *key_press.read(cx);
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let bounds = Measured::new(window, cx, pressable::child_id(&id, "bounds"));
        let pull = window.use_keyed_state(child_id(&id, "pull"), cx, |_, _| Pull::default());
        let target = if now.hovered { *pull.read(cx) } else { Pull::default() };

        let x = motion::animate(window, cx, child_id(&id, "x"), target.x, PULL_SPRING);
        let y = motion::animate(window, cx, child_id(&id, "y"), target.y, PULL_SPRING);
        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if now.pressed { 0.96 } else { 1. },
            Spring::SNAPPY,
        );
        let hover = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if now.hovered { 1. } else { 0. },
            Tween::TAILWIND,
        );

        let theme = cx.theme();
        let colors = Colors::of(self.variant, theme);
        let accent_ring = theme.accent_ring;
        let pick = |(rest, hovered): (Hsla, Hsla)| motion::mix_css(rest, hovered, hover);
        let radius: Pixels = match self.size {
            MagneticButtonSize::Sm => theme.rounded_md(),
            MagneticButtonSize::Md => px(8.),
            MagneticButtonSize::Lg => px(10.),
        };
        let strength = self.strength;

        let text = pick(colors.text);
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
        let mut button = div()
            .id(id)
            .relative()
            .left(px(x))
            .top(px(y))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_color(text)
            .when(self.variant == MagneticButtonVariant::Primary, |button| {
                button.font_weight(FontWeight::MEDIUM)
            });
        // The border is drawn by the ground below; the padding makes room for it.
        let edge = if colors.border.is_some() { 1. } else { 0. };
        let (padding_x, padding_y) = match self.size {
            MagneticButtonSize::Sm => (14., 6.),
            MagneticButtonSize::Md => (20., 10.),
            MagneticButtonSize::Lg => (28., 14.),
        };
        button = button.px(px(padding_x + edge)).py(px(padding_y + edge));
        button = match self.size {
            MagneticButtonSize::Sm => button.tw_text_xs().gap_1p5(),
            MagneticButtonSize::Md => button.tw_text_sm().gap_2(),
            MagneticButtonSize::Lg => button.tw_text_base().gap_2p5(),
        };
        let button = pressable::track_key_press(pointer.track(button), &key_press, TAP_KEYS)
            .track_focus(&focus)
            .on_mouse_move({
                let bounds = bounds.clone();
                move |event, _, cx| {
                    let bounds = bounds.bounds_or_default(cx);
                    let center = bounds.center();
                    let offset = event.position - center;
                    let next = Pull {
                        x: f32::from(offset.x) * strength,
                        y: f32::from(offset.y) * strength,
                    };
                    pull.update(cx, |pull, cx| {
                        *pull = next;
                        cx.notify();
                    });
                }
            });
        let button = match self.on_click {
            Some(on_click) => button.on_click(on_click),
            None => button,
        };

        let ground = pressable::scaled(scale)
            .rounded(radius)
            .bg(pick(colors.bg))
            .when_some(colors.border, |ground, border| {
                ground.border_1().border_color(pick(border))
            })
            .when(self.variant == MagneticButtonVariant::Primary, |ground| {
                ground.tw_shadow_xs()
            });

        let glow = (self.glow && now.hovered).then(|| {
            let light = hsla(WHITE).opacity(0.1);
            let clear = hsla(WHITE).opacity(0.);
            div()
                .absolute()
                .inset_0()
                .flex()
                .rounded(radius)
                .overflow_hidden()
                .opacity(0.4)
                .child(div().flex_1().bg(linear_gradient(
                    90.,
                    linear_color_stop(clear, 0.),
                    linear_color_stop(light, 1.),
                )))
                .child(div().flex_1().bg(linear_gradient(
                    90.,
                    linear_color_stop(light, 0.),
                    linear_color_stop(clear, 1.),
                )))
        });

        button
            .child(ground)
            .child(bounds.probe())
            .children(glow)
            .child(div().relative().flex().items_center().gap_2().children(self.children))
            // `.focus-ring`, its color moved by `transition-colors`.
            .children(outline.map(|outline| pressable::scaled(scale).child(outline)))
    }
}
