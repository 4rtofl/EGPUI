// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Rainbow Button (<https://easyui.site/components/rainbow-button>).
//!
//! ## Differences from EasyUI
//!
//! - The gradient of 5 colors that flows along the edge (a moving `background-position` with `background-size: 200%`)
//!   is drawn with `canvas`: the edge is cut into small pieces, and each is painted in the color of its place.
//! - The glow below (a gradient with `blur(12px)`) is drawn as the shadows of 16 bands side by side. The value of
//!   `filter: blur` is the standard deviation of a Gaussian, so the same value is passed to `theme::gaussian_shadow`.
//! - In EasyUI the glow below has `z-index: -1`, so it is drawn behind a parent that has a ground color (the box of
//!   easyui.site's demo) and cannot be seen. GPUI cannot draw a child behind its parent's background, so the glow is
//!   seen over the parent's ground.
//! - The `brightness-110` on hover multiplies the brightness of the colors drawn by 1.1.
//! - The 0.98 scale of a pressed button (`active:scale`) is applied to the ground, the edge, the glow, and the focus
//!   ring and outline, which change size about their center. The content keeps its size.
//! - `asChild` (which gives the button's look to a child element) is not offered, as the type of a child element is not
//!   fixed in GPUI.
//! - `prefers-reduced-motion` is not followed.

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels,
    RenderOnce, Rgba, Styled, Window, canvas, div, fill, prelude::*, px, relative, rgb,
};

use crate::canvas_2d::{Mix, gradient_at};
use crate::focus::{self, keyed_focus};
use crate::motion::{self, Easing, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, ACTIVE_KEYS, OutlineTransition, child_id};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::{SKY_400, SLATE_100, WHITE};
use crate::theme::{ActiveTheme, gaussian_shadow};

/// The look of a [`RainbowButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum RainbowButtonVariant {
    /// Near black, with the colors showing through a 2px border, brightest along the bottom.
    #[default]
    Default,
    /// Dark gray with a plain 1px border whose bottom shows the colors.
    Outline,
}

/// The size of a [`RainbowButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum RainbowButtonSize {
    /// 40px high.
    #[default]
    Default,
    /// 32px high.
    Sm,
    /// 48px high.
    Lg,
    /// A 40px square, for a button with only an icon.
    Icon,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A dark button with five colors flowing along its border and a soft glow of them beneath it.
///
/// ```no_run
/// use egpui::RainbowButton;
/// use gpui::ParentElement as _;
/// # fn view() -> impl gpui::IntoElement {
/// RainbowButton::new("access").child("Get Unlimited Access")
/// # }
/// ```
#[derive(IntoElement)]
pub struct RainbowButton {
    id: ElementId,
    variant: RainbowButtonVariant,
    size: RainbowButtonSize,
    colors: [Hsla; 5],
    speed: f32,
    glow: bool,
    disabled: bool,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl RainbowButton {
    /// A default button whose colors go around in 3 seconds, with the glow.
    pub fn new(id: impl Into<ElementId>) -> Self {
        let hue = |degrees: f32| gpui::hsla(degrees / 360., 1., 0.63, 1.);
        Self {
            id: id.into(),
            variant: RainbowButtonVariant::default(),
            size: RainbowButtonSize::default(),
            colors: [hue(0.), hue(270.), hue(210.), hue(195.), hue(90.)],
            speed: 3.,
            glow: true,
            disabled: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// The look of the button.
    pub fn variant(mut self, variant: RainbowButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The size of the button.
    pub fn size(mut self, size: RainbowButtonSize) -> Self {
        self.size = size;
        self
    }

    /// The first color (EasyUI's `color1`, `hsl(0 100% 63%)`).
    pub fn color1(mut self, color: impl Into<Hsla>) -> Self {
        self.colors[0] = color.into();
        self
    }

    /// The second color (`color2`, `hsl(270 100% 63%)`).
    pub fn color2(mut self, color: impl Into<Hsla>) -> Self {
        self.colors[1] = color.into();
        self
    }

    /// The third color (`color3`, `hsl(210 100% 63%)`).
    pub fn color3(mut self, color: impl Into<Hsla>) -> Self {
        self.colors[2] = color.into();
        self
    }

    /// The fourth color (`color4`, `hsl(195 100% 63%)`).
    pub fn color4(mut self, color: impl Into<Hsla>) -> Self {
        self.colors[3] = color.into();
        self
    }

    /// The fifth color (`color5`, `hsl(90 100% 63%)`).
    pub fn color5(mut self, color: impl Into<Hsla>) -> Self {
        self.colors[4] = color.into();
        self
    }

    /// Seconds the colors take to go around once.
    pub fn speed(mut self, seconds: f32) -> Self {
        self.speed = seconds;
        self
    }

    /// Whether the blurred glow of the colors is beneath the button.
    pub fn glow(mut self, glow: bool) -> Self {
        self.glow = glow;
        self
    }

    /// Dims the button to half and stops it from being clicked.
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

impl ParentElement for RainbowButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// CSS's `brightness()`: each channel times `factor`.
fn brighten(color: Hsla, factor: f32) -> Hsla {
    let c: Rgba = color.into();
    Rgba {
        r: (c.r * factor).min(1.),
        g: (c.g * factor).min(1.),
        b: (c.b * factor).min(1.),
        a: c.a,
    }
    .into()
}

/// `a` over `b` with `a`'s alpha `t`, in sRGB as CSS layers blend.
fn over(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.into(), b.into());
    Rgba {
        r: b.r + (a.r - b.r) * t,
        g: b.g + (a.g - b.g) * t,
        b: b.b + (a.b - b.b) * t,
        a: 1.,
    }
    .into()
}

/// EasyUI's `linear-gradient(90deg, color1, color5, color3, color4, color2)` at `t` (0 to 1 across it), mixed in sRGB.
fn gradient(colors: &[Hsla; 5], t: f32) -> Hsla {
    let stops = [
        (0., colors[0]),
        (0.25, colors[4]),
        (0.5, colors[2]),
        (0.75, colors[3]),
        (1., colors[1]),
    ];
    let color = Hsla::from(gradient_at(&stops, t.rem_euclid(1.), Mix::Straight));
    Hsla { a: 1., ..color }
}

/// The gradient's color at `x` (0 to 1 across an element) when its `background-size: 200%` image has moved by
/// `cycle` (0 to 1) of EasyUI's `background-position` animation from `0%` to `200%`.
fn flowing(colors: &[Hsla; 5], x: f32, cycle: f32) -> Hsla {
    gradient(colors, x / 2. + cycle)
}

/// How much of the button's ground covers the border at `y` (0 at the top, 1 at the bottom): EasyUI's
/// `linear-gradient(ground 50%, ground/60% 80%, transparent)` between the ground and the colors.
fn cover(y: f32) -> f32 {
    if y <= 0.5 {
        1.
    } else if y <= 0.8 {
        motion::lerp(1., 0.6, (y - 0.5) / 0.3)
    } else {
        motion::lerp(0.6, 0., ((y - 0.8) / 0.2).min(1.))
    }
}

const GLOW_SLICES: usize = 16;

impl RenderOnce for RainbowButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let enabled = !self.disabled;
        let pointer = Pointer::of(window, cx, &id);
        let now = pointer.clone();
        // A `<button>`: a tab stop unless disabled, and `:active` while Space is held on it.
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), enabled);
        let key_press = pressable::key_press(window, cx, &id, "key-press", &focus);
        let active = (now.pressed || *key_press.read(cx)) && enabled;
        let focus_visible = enabled && focus::is_focus_visible(&focus, window, cx);
        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if active { 0.98 } else { 1. },
            Tween::tailwind(0.2),
        );
        let hover_target = if now.hovered && enabled { 1. } else { 0. };
        let hover = motion::animate(window, cx, child_id(&id, "hover"), hover_target, Tween::tailwind(0.2));
        // The glow's own `transition: opacity 0.3s ease, filter 0.3s ease`.
        let glow_hover = motion::animate(window, cx, child_id(&id, "glow"), hover_target, Tween::css(0.3));

        let theme = cx.theme();
        let outline = self.variant == RainbowButtonVariant::Outline;
        let (ground, text) = if outline {
            (hsla(0x18191c), hsla(SLATE_100))
        } else {
            (hsla(0x0c0d0e), hsla(WHITE))
        };
        let edge = theme.border;
        let brightness = motion::lerp(1., 1.1, hover);
        let border_width = if outline { 1. } else { 2. };
        let radius: Pixels = match self.size {
            RainbowButtonSize::Sm => theme.rounded_lg(),
            RainbowButtonSize::Lg => theme.rounded_2xl(),
            RainbowButtonSize::Default | RainbowButtonSize::Icon => theme.rounded_xl(),
        };
        let radius_f = f32::from(radius);
        let colors = self.colors;
        let glow = self.glow;
        let seconds = self.speed.max(0.01);

        let text = brighten(text, brightness);
        // `focus-visible:ring-2 focus-visible:ring-sky-400/50`, and the page's `:focus-visible` outline, which the
        // button's `outline-none` comes before; `transition-all duration-200` moves both.
        let ring = pressable::css_ring(
            window,
            cx,
            child_id(&id, "ring"),
            focus_visible,
            radius,
            2.,
            hsla(SKY_400).opacity(0.5),
            Some(Tween::tailwind(0.2)),
        );
        let indicator_active = cx.theme().indicator_active;
        let focus_outline = pressable::css_outline(
            window,
            cx,
            child_id(&id, "outline"),
            focus_visible,
            radius,
            2.,
            2.,
            indicator_active,
            OutlineTransition::All(Tween::tailwind(0.2), text),
        );
        let mut element = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .tw_text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(text);
        // The border is drawn by the canvas below; the padding makes room for it.
        let (height, padding) = match self.size {
            RainbowButtonSize::Default => (40., 20.),
            RainbowButtonSize::Sm => (32., 14.),
            RainbowButtonSize::Lg => (48., 32.),
            RainbowButtonSize::Icon => (40., 0.),
        };
        element = element.h(px(height)).px(px(padding + border_width));
        element = match self.size {
            RainbowButtonSize::Sm => element.tw_text_xs().gap_1p5(),
            RainbowButtonSize::Lg => element.tw_text_base().gap_2p5(),
            RainbowButtonSize::Icon => element.w(px(height)).gap_2(),
            RainbowButtonSize::Default => element.gap_2(),
        };
        let element = if enabled {
            let element = pointer.track(element).cursor_pointer();
            let element = pressable::track_key_press(element, &key_press, ACTIVE_KEYS).track_focus(&focus);
            match self.on_click {
                Some(on_click) => element.on_click(on_click),
                None => element,
            }
        } else {
            element.opacity(0.5)
        };

        let drawn = div().absolute().inset_0().with_animation(
            child_id(&id, "flow"),
            Tween::new(seconds, Easing::Linear).animation().repeat(),
            move |layer, cycle| {
                let glow_layer = glow.then(|| {
                    let blur = motion::lerp(12., 16., glow_hover);
                    div()
                        .absolute()
                        .top(relative(0.92))
                        .h(relative(0.3))
                        .left(relative(0.125))
                        .w(relative(0.75))
                        .flex()
                        .opacity(motion::lerp(0.85, 1., glow_hover))
                        .children((0..GLOW_SLICES).map(|slice| {
                            let x = (slice as f32 + 0.5) / GLOW_SLICES as f32;
                            div().flex_1().h_full().shadow(vec![gaussian_shadow(
                                0.,
                                0.,
                                blur,
                                0.,
                                brighten(flowing(&colors, x, cycle), brightness),
                            )])
                        }))
                });
                layer.children(glow_layer).child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let (left, top) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                            window.paint_quad(fill(bounds, brighten(ground, brightness)).corner_radii(px(radius_f)));
                            let bottom_line = top + height - 0.293 * radius_f;
                            pressable::paint_ring(window, bounds, radius_f, border_width, 48, |middle| {
                                let colors = brighten(flowing(&colors, (middle.x - left) / width, cycle), brightness);
                                let below =
                                    over(brighten(ground, brightness), colors, cover((middle.y - top) / height));
                                // Outline's border is plain but for its transparent bottom (split from the sides
                                // along the corners' diagonals, as CSS draws a border's corners).
                                Some(if outline && middle.y < bottom_line {
                                    brighten(edge, brightness)
                                } else {
                                    below
                                })
                            });
                        },
                    )
                    .size_full(),
                )
            },
        );

        element
            .child(pressable::scaled(scale).rounded(radius).tw_shadow_sm().child(drawn))
            .child(div().relative().flex().items_center().gap_2().children(self.children))
            .when(ring.is_some() || focus_outline.is_some(), |element| {
                element.child(pressable::scaled(scale).children(ring).children(focus_outline))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gradient_passes_its_stops_in_easyui_order() {
        let red = gpui::hsla(0., 1., 0.5, 1.);
        let green = gpui::hsla(1. / 3., 1., 0.5, 1.);
        let blue = gpui::hsla(2. / 3., 1., 0.5, 1.);
        let colors = [red, blue, green, red, green];
        // color1, color5, color3, color4, color2 at 0, ¼, ½, ¾, 1.
        let at = |t: f32| Rgba::from(gradient(&colors, t));
        assert!((at(0.).r - 1.).abs() < 1e-3);
        assert!((at(0.25).g - 1.).abs() < 1e-3);
        assert!((at(0.5).g - 1.).abs() < 1e-3);
        assert!((at(0.75).r - 1.).abs() < 1e-3);
    }

    #[test]
    fn the_ground_covers_the_top_half_of_the_border() {
        assert_eq!(cover(0.3), 1.);
        assert!((cover(0.8) - 0.6).abs() < 1e-4);
        assert!(cover(1.).abs() < 1e-4);
    }
}
