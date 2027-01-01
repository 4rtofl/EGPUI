// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Neon Edge Button (<https://easyui.site/components/neon-edge-button>).
//!
//! ## Differences from EasyUI
//!
//! - The light that runs around the edge (a rotating `conic-gradient`) is drawn with `canvas`: the 1px border with
//!   rounded corners is cut into small pieces, and each is painted in the color of its angle seen from the button's
//!   center.
//! - The 0.98 scale of a pressed button (`active:scale`) is applied to the edge, the ground and the focus ring, which
//!   change size about their center. The content keeps its size.
//! - `prefers-reduced-motion` (which stops the light and makes it fainter) is not followed.

use std::f32::consts::TAU;

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce,
    Styled, Window, canvas, div, prelude::*, px, rgb, rgba,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, ACTIVE_KEYS, OutlineTransition, child_id};
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, shadow};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A dark button with a beam of light running around its 1px edge.
///
/// ```no_run
/// use egpui::NeonEdgeButton;
/// use gpui::ParentElement as _;
/// # fn view() -> impl gpui::IntoElement {
/// NeonEdgeButton::new("deploy").child("Deploy preview")
/// # }
/// ```
#[derive(IntoElement)]
pub struct NeonEdgeButton {
    id: ElementId,
    speed: f32,
    glow: bool,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl NeonEdgeButton {
    /// A button labeled "Deploy preview" until a child is given, whose beam goes around once in 3 seconds.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            speed: 1.,
            glow: true,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// How fast the beam goes around: once in `3 / speed` seconds.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Whether a faint white glow surrounds the button.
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

impl ParentElement for NeonEdgeButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

const RADIUS: f32 = 10.;

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl RenderOnce for NeonEdgeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let pointer = Pointer::of(window, cx, &id);
        let now = pointer.clone();
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let key_press = pressable::key_press(window, cx, &id, "key-press", &focus);
        let active = now.pressed || *key_press.read(cx);
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if active { 0.98 } else { 1. },
            Tween::TAILWIND,
        );
        // `.focus-ring`, moved by `transition-all`.
        let (accent_ring, text) = (cx.theme().accent_ring, cx.theme().text_primary);
        let outline = pressable::css_outline(
            window,
            cx,
            child_id(&id, "outline"),
            focus_visible,
            px(RADIUS),
            1.,
            1.,
            accent_ring,
            OutlineTransition::All(Tween::TAILWIND, text),
        );
        let hover = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if now.hovered { 1. } else { 0. },
            Tween::tailwind(0.3),
        );
        let theme = cx.theme();
        let label: Vec<AnyElement> = if self.children.is_empty() {
            vec!["Deploy preview".into_any_element()]
        } else {
            self.children
        };
        let seconds = 3. / self.speed.max(0.01);

        let element = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_none()
            .p(px(1.))
            .rounded(px(RADIUS))
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text_primary)
            .cursor_pointer()
            .when(self.glow, |button| {
                button.shadow(vec![shadow(0., 0., 24., -10., rgba(0xffffff66).into())])
            });
        let element = pressable::track_key_press(pointer.track(element), &key_press, ACTIVE_KEYS).track_focus(&focus);
        let element = match self.on_click {
            Some(on_click) => element.on_click(on_click),
            None => element,
        };
        element
            .child(
                pressable::scaled(scale)
                    .child(div().absolute().inset_0().with_animation(
                        child_id(&id, "beam"),
                        Tween::new(seconds, Easing::Linear).animation().repeat(),
                        |layer, delta| layer.child(beam(delta * TAU)),
                    ))
                    .child(div().absolute().inset(px(1.)).rounded(px(RADIUS - 1.)).bg(theme.bg)),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h(px(42.))
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .px_5()
                    .py_2p5()
                    .child(
                        Icon::new(IconName::Zap)
                            .color(hsla(0xe5e5e5))
                            .scale(motion::lerp(1., 1.1, hover)),
                    )
                    .child(div().flex().items_center().children(label)),
            )
            .children(outline.map(|outline| pressable::scaled(scale).child(outline)))
    }
}

/// The beam's color at `angle` radians clockwise from the top, as EasyUI's
/// `conic-gradient(transparent 0deg, transparent 280deg, rgba(255,255,255,0.85) 340deg, transparent 360deg)`.
fn beam_color(angle: f32) -> Hsla {
    let degrees = angle.rem_euclid(TAU).to_degrees();
    let alpha = if degrees < 280. {
        0.
    } else if degrees < 340. {
        0.85 * (degrees - 280.) / 60.
    } else {
        0.85 * (360. - degrees) / 20.
    };
    hsla(WHITE).opacity(alpha)
}

/// The 1px rounded edge, each piece in the color of the beam turned `turn` radians at its angle from the center.
fn beam(turn: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let center = bounds.center();
            let (cx, cy) = (f32::from(center.x), f32::from(center.y));
            pressable::paint_ring(window, bounds, RADIUS, 1., 24, |middle| {
                // Clockwise from the top, as CSS's conic gradients measure.
                let angle = (middle.x - cx).atan2(cy - middle.y);
                Some(beam_color(angle - turn))
            });
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beam_is_brightest_at_340_degrees() {
        assert!((beam_color(340f32.to_radians()).a - 0.85).abs() < 1e-3);
        assert_eq!(beam_color(90f32.to_radians()).a, 0.);
    }
}
