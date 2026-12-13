//! EasyUI's Spotlight Card (<https://easyui.site/components/spotlight-card>).
//!
//! ## Differences from EasyUI
//!
//! - The two `radial-gradient` layers that follow the pointer are painted on a `canvas` as rings of their colors,
//!   cut to the card's rounded corners, since GPUI has no radial gradient.
//! - `className` is the component's own [`Styled`] methods: they change the card's root, after its own styles.

use gpui::{
    AnyElement, App, ElementId, IntoElement, MouseMoveEvent, ParentElement, Point, Refineable, RenderOnce, Rgba,
    StyleRefinement, Styled, Window, canvas, div, prelude::*, px,
};

use crate::card_canvas::{self, key, rounded_rect};
use crate::motion::{self, Easing, Tween};
use crate::theme::ActiveTheme;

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
const FADE: Tween = Tween::new(0.3, Easing::CubicBezier(0.4, 0., 0.2, 1.));

impl RenderOnce for SpotlightCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let pointer = window.use_keyed_state(key(&self.id, "pointer"), cx, |_, _| None::<Point<f32>>);
        let hovered = pointer.read(cx).is_some();
        let lit = motion::animate(window, cx, key(&self.id, "lit"), if hovered { 1. } else { 0. }, FADE);
        let at = *pointer.read(cx);
        let radius = f32::from(theme.rounded_xl());
        let color = self.spotlight_color;
        let size = self.spotlight_size;

        let mut card = div()
            .id(self.id.clone())
            .relative()
            .overflow_hidden()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(motion::mix(theme.border, theme.border_hover, lit))
            .bg(theme.surface)
            .p_6();
        card.style().refine(&self.style);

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
                    let Some(at) = at else { return };
                    if lit <= 0.001 {
                        return;
                    }
                    let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    let outline = rounded_rect(x, y, w, h, [radius; 4]);
                    let center = (at.x, at.y);
                    // The ring of light on the edge first, then the colored glow over it.
                    card_canvas::paint_glow(
                        window,
                        center,
                        220.,
                        gpui::hsla(0., 0., 1., 0.18 * lit),
                        0.8,
                        &[&outline],
                    );
                    let glow: gpui::Hsla = color.into();
                    card_canvas::paint_glow(window, center, size, glow.opacity(lit), 0.8, &[&outline]);
                },
            )
            .absolute()
            .top(px(-1.))
            .left(px(-1.))
            .right(px(-1.))
            .bottom(px(-1.)),
        )
        .child(div().relative().children(self.children))
    }
}
