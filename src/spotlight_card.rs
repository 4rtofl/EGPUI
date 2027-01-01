// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Spotlight Card (<https://easyui.site/components/spotlight-card>).
//!
//! ## Differences from EasyUI
//!
//! - The two `radial-gradient` layers that follow the pointer are painted on a `canvas` as rings of their colors,
//!   cut to the card's rounded corners, since GPUI has no radial gradient.
//! - `className` is the component's own [`Styled`] methods: they change the card's root, after its own styles.

use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, MouseMoveEvent, ParentElement, Pixels, Point, Refineable,
    RenderOnce, Rgba, StyleRefinement, Styled, Window, canvas, div, fill, point, prelude::*, px, size as area,
    transparent_black,
};

use crate::card_canvas::{self, key, rounded_rect};
use crate::motion::{self, Tween};
use crate::theme::{ActiveTheme, Theme};

type MetricsEdit = Box<dyn Fn(&mut SpotlightCardMetrics)>;
type ColorsEdit = Box<dyn Fn(&mut SpotlightCardColors)>;
type StyleEdit = Box<dyn Fn(StyleRefinement) -> StyleRefinement>;

/// The sizes of a [`SpotlightCard`]'s corners and lights, as [`SpotlightCard::metrics`] gets them.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpotlightCardMetrics {
    /// The card's corners.
    pub radius: Pixels,
    /// The corners of the face inside the 1px edge, with [`SpotlightCard::light_on_border`].
    pub face_radius: Pixels,
    /// The radius of the light on the edge, in px.
    pub border_light_size: f32,
    /// How far of its radius each light has faded out.
    pub fade: f32,
}

/// The colors of a [`SpotlightCard`], as [`SpotlightCard::colors`] gets them. The glow's is
/// [`SpotlightCard::spotlight_color`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpotlightCardColors {
    /// The card's ground.
    pub background: Hsla,
    /// The 1px edge.
    pub border: Hsla,
    /// The edge while the pointer is over the card. With [`SpotlightCard::light_on_border`], the edge keeps
    /// [`SpotlightCardColors::border`].
    pub border_hover: Hsla,
    /// The light on the edge at its middle.
    pub border_light: Hsla,
}

/// A card with a soft light under the pointer: a glow of [`SpotlightCard::spotlight_color`] and a fainter white
/// one.
///
/// ```no_run
/// use egpui::SpotlightCard;
/// use gpui::ParentElement;
/// # fn view() -> impl gpui::IntoElement {
/// SpotlightCard::new("card").child("Pointer-aware illumination")
/// # }
/// ```
#[derive(IntoElement)]
pub struct SpotlightCard {
    id: ElementId,
    spotlight_color: Rgba,
    spotlight_size: f32,
    light_on_border: bool,
    content_style: Option<StyleEdit>,
    metrics: Option<MetricsEdit>,
    colors: Option<ColorsEdit>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SpotlightCard {
    /// A card with EasyUI's sky-blue spotlight, 350px across. `id` tells it apart from the other elements of its
    /// parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            spotlight_color: Rgba {
                r: 56. / 255.,
                g: 189. / 255.,
                b: 248. / 255.,
                a: 0.08,
            },
            spotlight_size: 350.,
            light_on_border: false,
            content_style: None,
            metrics: None,
            colors: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The color at the middle of the glow under the pointer (`spotlightColor`).
    pub fn spotlight_color(mut self, color: impl Into<Rgba>) -> Self {
        self.spotlight_color = color.into();
        self
    }

    /// The radius of the glow in px (`spotlightSize`).
    pub fn spotlight_size(mut self, size: f32) -> Self {
        self.spotlight_size = size;
        self
    }

    /// Lights the 1px edge alone with the edge's light, and the face inside it alone with the glow. By default both
    /// lights cover the whole card.
    pub fn light_on_border(mut self, light_on_border: bool) -> Self {
        self.light_on_border = light_on_border;
        self
    }

    /// Styles the box the children are in: to fill the card, for one.
    pub fn content_style(mut self, style: impl Fn(StyleRefinement) -> StyleRefinement + 'static) -> Self {
        self.content_style = Some(Box::new(style));
        self
    }

    /// Changes the corners and the lights' sizes.
    pub fn metrics(mut self, edit: impl Fn(&mut SpotlightCardMetrics) + 'static) -> Self {
        self.metrics = Some(Box::new(edit));
        self
    }

    /// Changes the theme's colors of the card.
    pub fn colors(mut self, edit: impl Fn(&mut SpotlightCardColors) + 'static) -> Self {
        self.colors = Some(Box::new(edit));
        self
    }

    fn resolved(&self, theme: &Theme) -> (SpotlightCardMetrics, SpotlightCardColors) {
        let mut metrics = SpotlightCardMetrics {
            radius: theme.rounded_xl(),
            face_radius: theme.rounded_xl() - px(1.),
            border_light_size: 220.,
            fade: 0.8,
        };
        if let Some(edit) = &self.metrics {
            edit(&mut metrics);
        }
        let mut colors = SpotlightCardColors {
            background: theme.surface,
            border: theme.border,
            border_hover: theme.border_hover,
            border_light: gpui::hsla(0., 0., 1., 0.18),
        };
        if let Some(edit) = &self.colors {
            edit(&mut colors);
        }
        (metrics, colors)
    }
}

impl ParentElement for SpotlightCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SpotlightCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Tailwind's `transition-* duration-300`.
const FADE: Tween = Tween::tailwind(0.3);

impl RenderOnce for SpotlightCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (metrics, colors) = self.resolved(cx.theme());
        let pointer = window.use_keyed_state(key(&self.id, "pointer"), cx, |_, _| None::<Point<f32>>);
        let hovered = pointer.read(cx).is_some();
        let lit = motion::animate(window, cx, key(&self.id, "lit"), if hovered { 1. } else { 0. }, FADE);
        let at = *pointer.read(cx);
        let color = self.spotlight_color;
        let size = self.spotlight_size;
        let on_border = self.light_on_border;

        let edge = if on_border {
            transparent_black()
        } else {
            motion::mix_css(colors.border, colors.border_hover, lit)
        };
        let mut card = div()
            .id(self.id.clone())
            .relative()
            .overflow_hidden()
            .rounded(metrics.radius)
            .border_1()
            .border_color(edge)
            .bg(colors.background)
            .p_6();
        card.style().refine(&self.style);
        let mut content = div().relative();
        if let Some(style) = &self.content_style {
            content.style().refine(&style(StyleRefinement::default()));
        }

        let on_move = pointer.clone();
        card.on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
            let position = Point::new(f32::from(event.position.x), f32::from(event.position.y));
            on_move.update(cx, |pointer, cx| {
                *pointer = Some(position);
                cx.notify();
            });
        })
        .on_hover(move |hovered, _, cx| {
            if !hovered {
                pointer.update(cx, |pointer, cx| {
                    *pointer = None;
                    cx.notify();
                });
            }
        })
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let shown = at.filter(|_| lit > 0.001);
                    let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    let outline = rounded_rect(x, y, w, h, [f32::from(metrics.radius); 4]);
                    let glow: Hsla = color.into();
                    // The ring of light on the edge first, then the colored glow over it.
                    let border_light = |window: &mut Window, at: Point<f32>| {
                        card_canvas::paint_glow(
                            window,
                            (at.x, at.y),
                            metrics.border_light_size,
                            colors.border_light.opacity(lit),
                            metrics.fade,
                            &[&outline],
                        );
                    };
                    let spotlight = |window: &mut Window, at: Point<f32>, clip: &[card_canvas::P2]| {
                        card_canvas::paint_glow(window, (at.x, at.y), size, glow.opacity(lit), metrics.fade, &[clip]);
                    };
                    if !on_border {
                        let Some(at) = shown else { return };
                        border_light(window, at);
                        spotlight(window, at, &outline);
                        return;
                    }
                    // The edge and its light under the face, which covers all but 1px of them.
                    window.paint_quad(fill(bounds, colors.border).corner_radii(metrics.radius));
                    if let Some(at) = shown {
                        border_light(window, at);
                    }
                    let face = Bounds::new(
                        bounds.origin + point(px(1.), px(1.)),
                        area(bounds.size.width - px(2.), bounds.size.height - px(2.)),
                    );
                    window.paint_quad(fill(face, colors.background).corner_radii(metrics.face_radius));
                    if let Some(at) = shown {
                        let clip = rounded_rect(x + 1., y + 1., w - 2., h - 2., [f32::from(metrics.face_radius); 4]);
                        spotlight(window, at, &clip);
                    }
                },
            )
            .absolute()
            .top(px(-1.))
            .left(px(-1.))
            .right(px(-1.))
            .bottom(px(-1.)),
        )
        .child(content.children(self.children))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{px, red};

    use super::{SpotlightCard, Theme};

    #[test]
    fn corners_lights_and_colors_take_the_callers() {
        let theme = Theme::dark();
        let (metrics, colors) = SpotlightCard::new("c").resolved(&theme);
        assert_eq!(metrics.radius, theme.rounded_xl());
        assert_eq!(metrics.face_radius, theme.rounded_xl() - px(1.));
        assert_eq!(colors.background, theme.surface);
        let (metrics, colors) = SpotlightCard::new("c")
            .metrics(|metrics| metrics.border_light_size = 260.)
            .colors(|colors| colors.border_light = red())
            .resolved(&theme);
        assert_eq!(metrics.border_light_size, 260.);
        assert_eq!(metrics.fade, 0.8);
        assert_eq!(colors.border_light, red());
        assert_eq!(colors.border, theme.border);
    }
}
