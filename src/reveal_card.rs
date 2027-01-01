// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Reveal Card (<https://easyui.site/components/reveal-card>).
//!
//! ## Differences from EasyUI
//!
//! - GPUI cannot turn an element in 3D, so the card's ground, border and glare are a `canvas` drawing of the card
//!   turned by `rotateX` and `rotateY` and seen through the `perspective` of 1000px; the content inside stays flat.
//! - The glare's `radial-gradient` is painted as rings of its color, on the turned card.
//! - `className` is the component's own [`Styled`] methods. A background or border color given there colors the
//!   turned card.

use gpui::{
    AnyElement, App, Background, ElementId, Hsla, IntoElement, MouseMoveEvent, ParentElement, Point, Refineable,
    RenderOnce, StyleRefinement, Styled, Window, canvas, div, prelude::*, px,
};

use crate::card_canvas::{self, Camera, Face, Radial, Scene3, Transform3, key};
use crate::layout::measure;
use crate::motion::{self, Spring, Tween};
use crate::theme::ActiveTheme;

/// A card that tilts toward the pointer, lights up under it, and shows more content while hovered.
///
/// ```no_run
/// use egpui::RevealCard;
/// use gpui::ParentElement;
/// # fn view() -> impl gpui::IntoElement {
/// RevealCard::new("card")
///     .child("Interactive 3D Tilt")
///     .reveal_content("✓ Latency: 0.12ms")
/// # }
/// ```
#[derive(IntoElement)]
pub struct RevealCard {
    id: ElementId,
    reveal_content: Option<AnyElement>,
    max_tilt: f32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl RevealCard {
    /// A card that tilts up to 12°. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            reveal_content: None,
            max_tilt: 12.,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// What fades in under the content, past a line, while the card is hovered (`revealContent`).
    pub fn reveal_content(mut self, content: impl IntoElement) -> Self {
        self.reveal_content = Some(content.into_any_element());
        self
    }

    /// How far the card tilts at its edges, in degrees (`maxTilt`).
    pub fn max_tilt(mut self, degrees: f32) -> Self {
        self.max_tilt = degrees;
        self
    }
}

impl ParentElement for RevealCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for RevealCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `useSpring(0, { stiffness: 260, damping: 20 })`
const TILT: Spring = Spring::new(260., 20., 1.);

/// The pointer over the card: where (0 to 1 across and down), while it is there.
#[derive(Clone, Copy, Default)]
struct Pointer {
    hovered: bool,
    at: Point<f32>,
}

impl RenderOnce for RevealCard {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let pointer = window.use_keyed_state(key(&self.id, "pointer"), cx, |_, _| Pointer {
            hovered: false,
            at: Point::new(0.5, 0.5),
        });
        let (bounds, probe) = measure(window, cx, key(&self.id, "bounds"));
        let state = *pointer.read(cx);

        let (target_x, target_y) = if state.hovered {
            (
                (state.at.y * 2. - 1.) * -self.max_tilt,
                (state.at.x * 2. - 1.) * self.max_tilt,
            )
        } else {
            (0., 0.)
        };
        let rotate_x = motion::animate(window, cx, key(&self.id, "rotate-x"), target_x, TILT);
        let rotate_y = motion::animate(window, cx, key(&self.id, "rotate-y"), target_y, TILT);
        let border_hover = motion::animate(
            window,
            cx,
            key(&self.id, "border"),
            if state.hovered { 1. } else { 0. },
            Tween::tailwind(0.2),
        );
        let reveal = Tween::ease_in_out(0.2);
        let reveal_opacity = motion::animate_from(
            window,
            cx,
            key(&self.id, "reveal-opacity"),
            0.,
            if state.hovered { 1. } else { 0. },
            reveal,
        );
        let reveal_y = motion::animate_from(
            window,
            cx,
            key(&self.id, "reveal-y"),
            10.,
            if state.hovered { 0. } else { 10. },
            reveal,
        );

        // The card's ground and border are drawn turned; the div keeps only their room.
        let ground: Background = self
            .style
            .background
            .take()
            .and_then(|fill| fill.color())
            .unwrap_or(theme.surface.into());
        let border: Hsla = self.style.border_color.take().unwrap_or(theme.border);
        let border = motion::mix_css(border, theme.border_hover, border_hover);
        let radius = f32::from(theme.rounded_xl());

        let mut card = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(gpui::transparent_black())
            .p_6();
        card.style().refine(&self.style);

        let on_move = pointer.clone();
        card.on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
            let Some(bounds) = bounds else { return };
            let x = (f32::from(event.position.x - bounds.origin.x) / f32::from(bounds.size.width)).clamp(0., 1.);
            let y = (f32::from(event.position.y - bounds.origin.y) / f32::from(bounds.size.height)).clamp(0., 1.);
            on_move.update(cx, |pointer, cx| {
                *pointer = Pointer {
                    hovered: true,
                    at: Point::new(x, y),
                };
                cx.notify();
            });
        })
        .on_hover(move |hovered, _, cx| {
            pointer.update(cx, |pointer, cx| {
                pointer.hovered = *hovered;
                cx.notify();
            });
        })
        .child(probe)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, cx| {
                    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    let camera = Camera {
                        offset: (f32::from(bounds.origin.x), f32::from(bounds.origin.y)),
                        origin: (w / 2., h / 2.),
                        distance: 1000.,
                    };
                    let face = Face::new(
                        Transform3::IDENTITY
                            .translate(w / 2., h / 2., 0.)
                            .rotate_x(rotate_x)
                            .rotate_y(rotate_y)
                            .translate(-w / 2., -h / 2., 0.),
                        w,
                        h,
                    )
                    .radius(radius);
                    let mut scene = Scene3::new(camera);
                    let outline = scene.outline(&face);
                    let inner = scene.outline(&Face {
                        transform: face.transform.translate(1., 1., 0.),
                        w: w - 2.,
                        h: h - 2.,
                        radii: [radius - 1.; 4],
                    });
                    if let Some(group) = scene.face(&face, border, true) {
                        scene.decal_screen(group, inner.clone(), ground);
                    }
                    scene.paint(window, cx);

                    if state.hovered {
                        // `radial-gradient(circle at x% y%, rgba(255,255,255,0.4), transparent 60%)` at opacity 0.2:
                        // the circle reaches the corner farthest from its center.
                        let (gx, gy) = (state.at.x * w, state.at.y * h);
                        let far = [(0., 0.), (w, 0.), (0., h), (w, h)]
                            .into_iter()
                            .map(|(cx, cy): (f32, f32)| ((cx - gx).powi(2) + (cy - gy).powi(2)).sqrt())
                            .fold(0., f32::max);
                        let at = face.transform.apply(card_canvas::v3(gx, gy, 0.));
                        let center = camera.project(at);
                        let r = far * camera.scale_at(at);
                        let white = gpui::hsla(0., 0., 1., 0.4 * 0.2);
                        let stops = [(0., white), (0.6, white.alpha(0.))];
                        Radial {
                            center,
                            rx: r,
                            ry: r,
                            rotation: 0.,
                            stops: &stops,
                        }
                        .paint(window, &outline, &[], 28);
                    }
                },
            )
            .absolute()
            .top(px(-1.))
            .left(px(-1.))
            .right(px(-1.))
            .bottom(px(-1.)),
        )
        .child(div().relative().children(self.children))
        .children(self.reveal_content.map(|content| {
            div()
                .relative()
                .top(px(reveal_y))
                .opacity(reveal_opacity)
                .mt_4()
                .pt_4()
                .border_t_1()
                .border_color(theme.border)
                .child(content)
        }))
    }
}
