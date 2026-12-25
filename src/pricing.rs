// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Pricing (<https://easyui.site/components/pricing>): a free and a pro tier, side by side.
//!
//! ## Differences from EasyUI
//!
//! - The pro button's sheen, which fades in to its middle and out, is two gradients; the beam that crosses it on
//!   hover is clipped to its box, not to its rounded corners.
//! - In the light theme the pro button is `#1A1A1A`, turning `#2A2A2D` on hover, as EasyUI's comment describes:
//!   its classes give it `bg-surface`, a white surface under white text.
//! - The buttons scale by their width and height; their text keeps its size.
//! - The letter-spacing of the eyebrow, the heading and the price is drawn by `text::TrackedText`, which paints each
//!   glyph after the spacing of the characters before it.
//! - `className` and `prefers-reduced-motion` are not taken. As in EasyUI, a feature's `description` is not drawn.
//! - A tier's price and its cadence sit on one baseline (`items-baseline`) by the top margins
//!   `text::baseline_margins` gives: GPUI's text gives taffy no baseline, and `items_baseline()` lines the bottoms up.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative, rgb,
};

use crate::focus::{is_focus_visible, keyed_focus, outline_with_border};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Transition, Tween};
use crate::pointer::Pointer;
use crate::showcase::child_id;
use crate::tailwind::WHITE;
use crate::tailwind::{BREAKPOINT_MD, BREAKPOINT_SM, TailwindText};
use crate::text::{self, TrackedText};
use crate::theme::{ActiveTheme, Theme, shadow};

/// A line of a tier's features.
#[derive(Clone, Debug)]
pub struct PricingFeature {
    /// The feature.
    pub label: SharedString,
    /// A line under it, which EasyUI does not draw.
    pub description: Option<SharedString>,
}

impl PricingFeature {
    /// The feature `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            description: None,
        }
    }

    /// A line under it.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl From<&'static str> for PricingFeature {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}

impl From<String> for PricingFeature {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A tier: its name, price and features, and a button.
#[derive(Clone)]
pub struct PricingTier {
    /// Its name, as `Free` or `Pro`.
    pub name: SharedString,
    /// A line under the name.
    pub tagline: Option<SharedString>,
    /// The price, as written.
    pub price: SharedString,
    /// How often it is paid, as `Forever`.
    pub cadence: SharedString,
    /// What it gives.
    pub features: Vec<PricingFeature>,
    /// The button's text.
    pub cta_label: SharedString,
    on_cta_click: Option<OnClick>,
}

impl PricingTier {
    /// A tier called `name` at `price` each `cadence`, with a button reading `cta_label`.
    pub fn new(
        name: impl Into<SharedString>,
        price: impl Into<SharedString>,
        cadence: impl Into<SharedString>,
        cta_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            name: name.into(),
            tagline: None,
            price: price.into(),
            cadence: cadence.into(),
            features: Vec::new(),
            cta_label: cta_label.into(),
            on_cta_click: None,
        }
    }

    /// A line under the name.
    pub fn tagline(mut self, tagline: impl Into<SharedString>) -> Self {
        self.tagline = Some(tagline.into());
        self
    }

    /// What it gives.
    pub fn features(mut self, features: impl IntoIterator<Item = impl Into<PricingFeature>>) -> Self {
        self.features = features.into_iter().map(Into::into).collect();
        self
    }

    /// Runs `handler` when the button is clicked.
    pub fn on_cta_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_cta_click = Some(Rc::new(handler));
        self
    }
}

/// How many columns the tiers take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PricingColumns {
    /// One above the other.
    One,
    /// Side by side.
    Two,
    /// Side by side on windows from 768px wide (Tailwind's `md`), else one above the other.
    #[default]
    Auto,
}

/// EasyUI's free tier.
pub fn default_free_tier() -> PricingTier {
    PricingTier::new("Free", "$0", "Forever", "Get started")
        .tagline("For personal & open-source projects")
        .features(["All components", "Copy & paste", "React + Tailwind", "MIT licensed"])
}

/// EasyUI's pro tier.
pub fn default_pro_tier() -> PricingTier {
    PricingTier::new("Pro", "$129", "One-time payment", "Get Pro")
        .tagline("For production teams")
        .features([
            "Everything in Free",
            "Premium components",
            "Advanced animations",
            "Future updates",
        ])
}

/// Two pricing cards, the pro one raised, under an optional eyebrow, heading and subheading. The cards rise into place
/// when shown, and the pro button's beam crosses it on hover.
///
/// ```no_run
/// use egpui::Pricing;
/// # fn view() -> impl gpui::IntoElement {
/// Pricing::new("pricing").heading("Simple pricing")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Pricing {
    id: ElementId,
    free_tier: PricingTier,
    pro_tier: PricingTier,
    reverse: bool,
    columns: PricingColumns,
    eyebrow: Option<SharedString>,
    heading: Option<SharedString>,
    subheading: Option<SharedString>,
}

impl Pricing {
    /// EasyUI's free and pro tiers.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            free_tier: default_free_tier(),
            pro_tier: default_pro_tier(),
            reverse: false,
            columns: PricingColumns::Auto,
            eyebrow: None,
            heading: None,
            subheading: None,
        }
    }

    /// The free (left) tier.
    pub fn free_tier(mut self, tier: PricingTier) -> Self {
        self.free_tier = tier;
        self
    }

    /// The pro (right, raised) tier.
    pub fn pro_tier(mut self, tier: PricingTier) -> Self {
        self.pro_tier = tier;
        self
    }

    /// Puts the pro tier on the left.
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// How many columns the tiers take.
    pub fn columns(mut self, columns: PricingColumns) -> Self {
        self.columns = columns;
        self
    }

    /// A small line in capitals above the heading.
    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    /// A heading above the cards.
    pub fn heading(mut self, heading: impl Into<SharedString>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    /// A line under the heading.
    pub fn subheading(mut self, subheading: impl Into<SharedString>) -> Self {
        self.subheading = Some(subheading.into());
        self
    }
}

/// Tailwind's breakpoints that the cards follow.
struct Breakpoints {
    sm: bool,
    md: bool,
}

impl Breakpoints {
    fn pick(&self, base: f32, sm: f32, md: f32) -> Pixels {
        px(if self.md {
            md
        } else if self.sm {
            sm
        } else {
            base
        })
    }
}

impl RenderOnce for Pricing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let width = window.viewport_size().width;
        let at = Breakpoints {
            sm: width >= BREAKPOINT_SM,
            md: width >= BREAKPOINT_MD,
        };
        let dark = theme.is_dark();
        let strong = if dark { rgb(WHITE).into() } else { theme.text_primary };

        let intro = (self.eyebrow.is_some() || self.heading.is_some() || self.subheading.is_some()).then(|| {
            div()
                .mx_auto()
                .mb(px(if at.sm { 48. } else { 32. }))
                .max_w(px(672.))
                .text_center()
                .children(self.eyebrow.as_ref().map(|eyebrow| {
                    div()
                        .mb_3()
                        .flex()
                        .justify_center()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_muted)
                        .child(TrackedText::new(eyebrow.to_uppercase(), 0.18))
                }))
                .children(self.heading.clone().map(|heading| {
                    div()
                        .text_size(px(if at.sm { 30. } else { 24. }))
                        .line_height(px(if at.sm { 36. } else { 32. }))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(strong)
                        .child(TrackedText::new(heading, -0.035).wrap())
                }))
                .children(self.subheading.clone().map(|subheading| {
                    div()
                        .mt_3()
                        .text_size(px(if at.sm { 16. } else { 14. }))
                        .line_height(relative(1.625))
                        .text_color(theme.text_secondary)
                        .child(subheading)
                }))
        });

        let (left, right) = if self.reverse {
            ((&self.pro_tier, true), (&self.free_tier, false))
        } else {
            ((&self.free_tier, false), (&self.pro_tier, true))
        };
        let two = match self.columns {
            PricingColumns::One => false,
            PricingColumns::Two => true,
            _ => at.md,
        };
        let cards = [left, right]
            .into_iter()
            .enumerate()
            .map(|(index, (tier, featured))| {
                card(
                    window,
                    cx,
                    child_id(&self.id, format!("card-{index}")),
                    tier,
                    featured,
                    &at,
                    &theme,
                )
            })
            .collect::<Vec<_>>();

        div().w_full().children(intro).child(
            div()
                .mx_auto()
                .grid()
                .grid_cols(if two { 2 } else { 1 })
                .w_full()
                .max_w(px(896.))
                .min_w_0()
                .gap(at.pick(20., 24., 32.))
                .children(cards),
        )
    }
}

/// Tailwind's `ease-out`.
const EASE_OUT: Easing = Easing::CubicBezier(0., 0., 0.2, 1.);

fn card(
    window: &mut Window,
    cx: &mut App,
    key: ElementId,
    tier: &PricingTier,
    featured: bool,
    at: &Breakpoints,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let dark = theme.is_dark();
    let hex = |value: u32| Hsla::from(rgb(value));
    let shown = motion::animate_from(
        window,
        cx,
        child_id(&key, "shown"),
        0.,
        1.,
        Transition::from(Spring::SMOOTH).delay(if featured { 0.05 } else { 0. }),
    );
    let pointer = Pointer::new(window, cx, child_id(&key, "pointer"));
    let hovered = motion::animate(
        window,
        cx,
        child_id(&key, "hovered"),
        if pointer.hovered { 1. } else { 0. },
        Tween::new(0.3, EASE_OUT),
    );
    // `focus-within:ring-2 ring-[var(--indicator-active)]/40 ring-offset-2 ring-offset-bg`, which the card's
    // `transition-[…,box-shadow] duration-300 ease-out` fades in and out: the card's only focusable is its button.
    let cta_focus = keyed_focus(window, cx, child_id(&key, "cta-focus"), true);
    let ring = motion::animate(
        window,
        cx,
        child_id(&key, "ring"),
        if cta_focus.is_focused(window) { 1. } else { 0. },
        Tween::new(0.3, EASE_OUT),
    );
    let (bg, text, border, border_hover, shadows) = if featured {
        if dark {
            (
                theme.surface_raised,
                theme.text_primary,
                hex(0x2a2a2a),
                hex(0x3f3f46),
                vec![
                    shadow(0., 1., 2., 0., gpui::rgba(0x00000066).into()),
                    shadow(0., 12., 28., -12., gpui::rgba(0x00000099).into()),
                ],
            )
        } else {
            (
                hex(WHITE),
                hex(0x0a0a0a),
                hex(0xd4d4d8),
                hex(0xa1a1aa),
                vec![
                    shadow(0., 1., 2., 0., gpui::rgba(0x0f0f140f).into()),
                    shadow(0., 8., 24., -12., gpui::rgba(0x0f0f142e).into()),
                ],
            )
        }
    } else {
        let alpha = |light: u32, dark_alpha: u32| gpui::rgba(if dark { dark_alpha } else { light }).into();
        (
            theme.surface,
            theme.text_primary,
            theme.border,
            theme.border_hover,
            vec![
                shadow(0., 0.5, 1., 0., alpha(0x0000000d, 0x00000066)),
                shadow(0., 1., 3., 0., alpha(0x00000014, 0x00000080)),
            ],
        )
    };
    let strong = if dark { hex(WHITE) } else { theme.text_primary };
    let check = if !featured {
        theme.text_secondary
    } else if dark {
        hex(WHITE)
    } else {
        hex(0x0a0a0a)
    };
    let small = |base: f32, sm: f32| px(if at.sm { sm } else { base });
    // The price (`text-4xl sm:text-5xl`) and its cadence (`text-xs sm:text-sm`) on one baseline (`items-baseline`):
    // GPUI aligns the bottoms, so they are aligned at the top with these margins.
    let ((price_size, price_line), (cadence_size, cadence_line)) = if at.sm {
        ((48., 48.), (14., 20.))
    } else {
        ((36., 40.), (12., 16.))
    };
    let [price_top, cadence_top] = text::baseline_margins([
        text::baseline(price_size, price_line),
        text::baseline(cadence_size, cadence_line),
    ]);
    let card =
        div()
            .id(key.clone())
            .relative()
            .top(px(8. * (1. - shown)))
            .opacity(shown.clamp(0., 1.))
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(motion::mix_css(border, border_hover, hovered))
            .bg(bg)
            .text_color(text)
            .shadow(shadows)
            .p(at.pick(24., 32., 40.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .tw_text_base()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(strong)
                            .child(tier.name.clone()),
                    )
                    .children(tier.tagline.clone().map(|tagline| {
                        div()
                            .text_size(small(12., 14.))
                            .line_height(relative(1.625))
                            .text_color(theme.text_muted)
                            .child(tagline)
                    })),
            )
            .child(
                div()
                    .mt(small(24., 32.))
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_2()
                    .child(
                        div()
                            .mt(price_top)
                            .text_size(px(price_size))
                            .line_height(px(price_line))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(strong)
                            .child(TrackedText::new(tier.price.clone(), -0.035)),
                    )
                    .child(
                        div()
                            .mt(cadence_top)
                            .text_size(px(cadence_size))
                            .line_height(px(cadence_line))
                            .text_color(theme.text_muted)
                            .child(tier.cadence.clone()),
                    ),
            )
            .child(div().mt(small(24., 32.)).h(px(1.)).w_full().bg(if dark {
                theme.surface_hover
            } else {
                hex(0xededef)
            }))
            .child(
                div()
                    .mt(small(20., 24.))
                    .flex()
                    .flex_col()
                    .gap(small(12., 14.))
                    .flex_1()
                    .children(tier.features.iter().map(|feature| {
                        div()
                            .flex()
                            .items_start()
                            .gap(small(10., 12.))
                            .text_size(small(12., 14.))
                            .text_color(theme.text_secondary)
                            .child(
                                div()
                                    .flex_none()
                                    .mt_0p5()
                                    .child(Icon::new(IconName::Check).size(px(16.)).stroke_width(2.25).color(check)),
                            )
                            .child(div().line_height(relative(1.625)).child(feature.label.clone()))
                    })),
            )
            .child(cta(window, cx, &key, &cta_focus, tier, featured, at, theme))
            .when(ring > 0., |card| {
                let radius = theme.rounded_2xl();
                card.children(ring_shadows(
                    radius,
                    1.,
                    ring,
                    theme.indicator_active.opacity(0.4),
                    theme,
                ))
            });
    pointer.track(card)
}

/// Tailwind's `ring-2 ring-offset-2 ring-offset-bg` around a box with corners of `radius`: 2px of the page's color
/// out of the box, then 2px of `color`. `shown` (0 to 1) grows them from nothing, as a transition of the shadows does.
/// `border` is the box's own.
fn ring_shadows(radius: gpui::Pixels, border: f32, shown: f32, color: Hsla, theme: &Theme) -> [gpui::Div; 2] {
    let width = 2. * shown;
    [
        outline_with_border(radius, border, width, 0., theme.bg.opacity(shown)),
        outline_with_border(radius, border, width, width, color.opacity(shown)),
    ]
}

/// A tier's button: the pro one with a sheen and a beam that crosses it on hover, the free one outlined.
#[allow(clippy::too_many_arguments)]
fn cta(
    window: &mut Window,
    cx: &mut App,
    key: &ElementId,
    focus: &gpui::FocusHandle,
    tier: &PricingTier,
    featured: bool,
    at: &Breakpoints,
    theme: &Theme,
) -> gpui::Div {
    let dark = theme.is_dark();
    let hex = |value: u32| Hsla::from(rgb(value));
    let pointer = Pointer::new(window, cx, child_id(key, "cta-pointer"));
    let focus_shown = is_focus_visible(focus, window, cx);
    let scale = pointer.scale(
        window,
        cx,
        child_id(key, "cta-scale"),
        1.015,
        0.98,
        Tween::tailwind(0.2),
    );
    let hovered = pointer.hovered;
    let (bg, text, border) = match (featured, dark) {
        (true, true) => (
            if hovered { hex(0xfafafa) } else { hex(WHITE) },
            hex(0x0a0a0a),
            if hovered { hex(0xa1a1aa) } else { hex(0xe4e4e7) },
        ),
        (true, false) => (
            if hovered { hex(0x2a2a2d) } else { hex(0x1a1a1a) },
            hex(WHITE),
            if hovered { hex(0x3f3f46) } else { theme.border },
        ),
        (false, true) => (
            if hovered {
                hex(0x1a1a1a)
            } else {
                gpui::transparent_black()
            },
            hex(WHITE),
            if hovered { theme.border_hover } else { theme.border },
        ),
        (false, false) => (
            if hovered {
                theme.surface_hover
            } else {
                gpui::transparent_black()
            },
            theme.text_primary,
            if hovered { theme.border_hover } else { theme.border },
        ),
    };
    let radius = theme.rounded_lg();
    let on_click = tier.on_cta_click.clone();
    let height = 44.;
    let grow = px(height * (scale - 1.) / 2.);
    let layers = featured.then(|| {
        let peak = Hsla::from(rgb(WHITE)).opacity(if dark { 0.5 } else { 0.04 });
        let clear = peak.opacity(0.);
        let sheen = div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .child(div().flex_1().rounded_t(radius).bg(linear_gradient(
                180.,
                linear_color_stop(clear, 0.),
                linear_color_stop(peak, 1.),
            )))
            .child(div().flex_1().rounded_b(radius).bg(linear_gradient(
                180.,
                linear_color_stop(peak, 0.),
                linear_color_stop(clear, 1.),
            )));
        let beam = hovered.then(|| {
            let color = Hsla::from(rgb(WHITE)).opacity(if dark { 0.7 } else { 0.45 });
            let clear = color.opacity(0.);
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w_full()
                .flex()
                .child(div().flex_1().bg(linear_gradient(
                    90.,
                    linear_color_stop(clear, 0.),
                    linear_color_stop(color, 1.),
                )))
                .child(div().flex_1().bg(linear_gradient(
                    90.,
                    linear_color_stop(color, 0.),
                    linear_color_stop(clear, 1.),
                )))
                .with_animation(
                    child_id(key, "beam"),
                    Animation::new(Duration::from_millis(1600)).with_easing(|t| Easing::EASE_OUT.apply(t)),
                    |beam, delta| beam.left(relative(motion::lerp(-1.1, 1.1, delta))),
                )
        });
        (sheen, beam)
    });
    let (sheen, beam) = match layers {
        Some((sheen, beam)) => (Some(sheen), beam),
        None => (None, None),
    };
    let button = div()
        .id(child_id(key, "cta"))
        .relative()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(radius)
        .px_5()
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .bg(bg)
        .text_color(text)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .track_focus(focus)
        .on_click(move |event, window, cx| {
            if let Some(on_click) = &on_click {
                on_click(event, window, cx);
            }
        })
        .children(sheen)
        .children(beam)
        .child(div().relative().child(tier.cta_label.clone()));
    // The button clips its sheen and beam; its focus ring is drawn around it, outside the clip.
    div()
        .relative()
        .mt(px(if at.sm { 40. } else { 32. }) - grow)
        .mb(-grow)
        .left(relative((1. - scale) / 2.))
        .w(relative(scale))
        .h(px(height * scale))
        .child(pointer.track(button))
        // `focus-visible:outline-none focus-visible:ring-2 ring-[var(--indicator-active)]/50 ring-offset-2`
        .when(focus_shown, |wrapper| {
            wrapper.children(ring_shadows(radius, 0., 1., theme.indicator_active.opacity(0.5), theme))
        })
}
