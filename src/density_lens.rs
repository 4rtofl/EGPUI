//! EasyUI's Density Lens (<https://easyui.site/components/density-lens>).
//!
//! ## EasyUI との違い
//!
//! - The content is built by a function, which the lens calls again for its magnified copy, where EasyUI renders
//!   the same children twice.
//! - The copy is magnified by drawing it with a rem size `zoom_scale` times the window's: what is sized in rems
//!   (GPUI's `p_4`, `text_xs`…) grows, and what is sized in pixels (borders, `px(…)`) keeps its size, where CSS's
//!   `scale()` magnifies everything. The copy is laid out as wide as the content, magnified, where EasyUI lets the
//!   browser size its absolutely positioned copy.
//! - The lens's round edge clips the copy in 2px-high bands, each cut to the width of the lens at its height: GPUI
//!   clips only to rectangles.
//! - The lens's `scale: 0.8` when entering and leaving shrinks its box about its center and draws its content with
//!   a rem size as much smaller.
//! - `backdrop-blur-sm` is drawn as the lens's 90% opaque ground.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    MouseMoveEvent, ParentElement, Pixels, Point, RenderOnce, Styled, Window, canvas, div, linear_color_stop,
    linear_gradient, prelude::*, px, rgb,
};

use crate::motion::{self, Spring};
use crate::showcase::child_id;
use crate::theme::{ActiveTheme, shadow};

/// The shape of a [`DensityLens`]'s lens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum LensShape {
    /// A circle.
    #[default]
    Circle,
    /// A square with 40px corners.
    Oval,
    /// A square with `rounded-2xl` corners.
    Square,
}

/// Where the lens is, for [`DensityLens::render_lens_content`]: the pointer's position in the content, and the
/// magnification.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LensPosition {
    /// Pixels from the content's left edge.
    pub x: Pixels,
    /// Pixels from the content's top edge.
    pub y: Pixels,
    /// The magnification.
    pub scale: f32,
}

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;
type LensContent = Rc<dyn Fn(LensPosition, &mut Window, &mut App) -> AnyElement + 'static>;

/// Content with a lens that follows the pointer and shows the content under it magnified.
///
/// ```no_run
/// use egpui::DensityLens;
/// use gpui::{ParentElement, Styled, div};
/// # fn view() -> impl gpui::IntoElement {
/// DensityLens::new("lens", |_, _| div().p_4().child("Dense telemetry").into_any_element())
/// # }
/// # use gpui::IntoElement;
/// ```
#[derive(IntoElement)]
pub struct DensityLens {
    id: ElementId,
    content: Content,
    render_lens_content: Option<LensContent>,
    lens_size: f32,
    lens_shape: LensShape,
    show_border: bool,
    zoom_scale: f32,
}

impl DensityLens {
    /// A lens over the content `content` builds. `id` keeps the lens's motion between frames.
    pub fn new(id: impl Into<ElementId>, content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        Self {
            id: id.into(),
            content: Rc::new(content),
            render_lens_content: None,
            lens_size: 150.,
            lens_shape: LensShape::default(),
            show_border: true,
            zoom_scale: 2.,
        }
    }

    /// Shows what `render` builds in the lens, instead of the magnified content.
    pub fn render_lens_content(
        mut self,
        render: impl Fn(LensPosition, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.render_lens_content = Some(Rc::new(render));
        self
    }

    /// The lens's width and height in pixels (150 by default).
    pub fn lens_size(mut self, lens_size: f32) -> Self {
        self.lens_size = lens_size;
        self
    }

    /// The lens's shape.
    pub fn lens_shape(mut self, lens_shape: LensShape) -> Self {
        self.lens_shape = lens_shape;
        self
    }

    /// Draws a border and a ring around the lens (on by default).
    pub fn show_border(mut self, show_border: bool) -> Self {
        self.show_border = show_border;
        self
    }

    /// How many times the lens magnifies (2 by default).
    pub fn zoom_scale(mut self, zoom_scale: f32) -> Self {
        self.zoom_scale = zoom_scale;
        self
    }
}

#[derive(Default)]
struct LensState {
    hovered: bool,
    pointer: Point<Pixels>,
    bounds: Bounds<Pixels>,
}

/// The lens's spring: `stiffness: 450, damping: 28, mass: 0.2`.
const LENS_SPRING: Spring = Spring::new(450., 28., 0.2);
/// The height of the bands the lens's round edge clips its copy in.
const BAND: f32 = 2.;

/// How far in from the sides a box of `width` × `height` with corners of `radius` is at `y` from its top.
pub fn rounded_inset(width: f32, height: f32, radius: f32, y: f32) -> f32 {
    let radius = radius.min(width / 2.).min(height / 2.).max(0.);
    let from_edge = if y < radius {
        radius - y
    } else if y > height - radius {
        y - (height - radius)
    } else {
        return 0.;
    };
    radius - (radius * radius - from_edge.min(radius).powi(2)).max(0.).sqrt()
}

impl RenderOnce for DensityLens {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| LensState::default());
        let (hovered, pointer, bounds) = {
            let state = state.read(cx);
            (state.hovered, state.pointer, state.bounds)
        };
        let size = self.lens_size;
        let lens = motion::presence(window, cx, child_id(&self.id, "lens"), hovered, LENS_SPRING).map(|progress| {
            // framer-motion's `x` and `y` start at 0 when the lens mounts, so it flies in from the top left.
            let x = motion::animate_from(
                window,
                cx,
                child_id(&self.id, "x"),
                0.,
                f32::from(pointer.x) - size / 2.,
                LENS_SPRING,
            );
            let y = motion::animate_from(
                window,
                cx,
                child_id(&self.id, "y"),
                0.,
                f32::from(pointer.y) - size / 2.,
                LENS_SPRING,
            );
            let scale = motion::lerp(0.8, 1., progress);
            let shown = size * scale;
            let radius = match self.lens_shape {
                LensShape::Circle => size / 2.,
                LensShape::Oval => 40.,
                LensShape::Square => f32::from(theme.rounded_2xl()),
            } * scale;
            let border = if self.show_border { 1. } else { 0. };
            let inner = shown - border * 2.;
            let inner_radius = (radius - border).max(0.);
            let rem = window.rem_size();

            let bands = bands(inner, inner_radius)
                .into_iter()
                .enumerate()
                .map(|(index, (top, height, inset))| {
                    let content = match &self.render_lens_content {
                        Some(render) => {
                            let position = LensPosition {
                                x: pointer.x,
                                y: pointer.y,
                                scale: self.zoom_scale,
                            };
                            let content = render(position, window, cx);
                            RemScaled {
                                rem: rem * scale,
                                child: div()
                                    .absolute()
                                    .left(px(-inset))
                                    .top(px(-top))
                                    .w(px(inner))
                                    .h(px(inner))
                                    .child(content)
                                    .into_any_element(),
                            }
                        }
                        None => {
                            let zoom = self.zoom_scale * scale;
                            let left = (-f32::from(pointer.x) * self.zoom_scale + size / 2.) * scale;
                            let top_offset = (-f32::from(pointer.y) * self.zoom_scale + size / 2.) * scale;
                            RemScaled {
                                rem: rem * zoom,
                                child: div()
                                    .absolute()
                                    .left(px(left - inset))
                                    .top(px(top_offset - top))
                                    .w(bounds.size.width * zoom)
                                    .child((self.content)(window, cx))
                                    .into_any_element(),
                            }
                        }
                    };
                    div()
                        .id(index)
                        .absolute()
                        .left(px(inset))
                        .top(px(top))
                        .w(px(inner - inset * 2.))
                        .h(px(height))
                        .overflow_hidden()
                        .child(content)
                });

            let mut shadows = vec![shadow(0., 8., 32., 0., gpui::black().opacity(0.6))];
            if self.show_border {
                shadows.push(shadow(0., 0., 0., 1., rgb(0x4a4a4a).into()));
            }
            div()
                .absolute()
                .left(px(x + (size - shown) / 2.))
                .top(px(y + (size - shown) / 2.))
                .w(px(shown))
                .h(px(shown))
                .opacity(progress.clamp(0., 1.))
                .rounded(px(radius))
                .bg(theme.surface_raised.opacity(0.9))
                .shadow(shadows)
                .child(
                    div()
                        .absolute()
                        .left(px(border))
                        .top(px(border))
                        .w(px(inner))
                        .h(px(inner))
                        .children(bands),
                )
                // A glass reflection: white at 10% in the bottom left, fading to the top right.
                .child(div().absolute().inset_0().rounded(px(radius)).bg(linear_gradient(
                    45.,
                    linear_color_stop(gpui::white().opacity(0.1), 0.),
                    linear_color_stop(gpui::white().opacity(0.), 1.),
                )))
                .when(self.show_border, |lens| {
                    lens.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(radius))
                            .border_1()
                            .border_color(theme.border),
                    )
                })
        });

        let (hover, track, measure) = (state.clone(), state.clone(), state.clone());
        div()
            .id(self.id.clone())
            .relative()
            .overflow_hidden()
            .cursor_crosshair()
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |state, cx| {
                    state.hovered = *hovered;
                    cx.notify();
                })
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                track.update(cx, |state, cx| {
                    state.pointer = event.position - state.bounds.origin;
                    cx.notify();
                })
            })
            .child(div().id("content").w_full().h_full().child((self.content)(window, cx)))
            .child(
                canvas(
                    move |bounds, _, cx| measure.update(cx, |state, _| state.bounds = bounds),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .children(lens)
    }
}

/// The bands a box of `size` with corners of `radius` is clipped in: each band's top, height, and inset from the
/// sides. The straight middle is one band.
fn bands(size: f32, radius: f32) -> Vec<(f32, f32, f32)> {
    let radius = radius.min(size / 2.);
    let mut bands = Vec::new();
    let mut top = 0.;
    while top < radius {
        let height = BAND.min(radius - top);
        // The narrower end of the band, so that nothing shows outside the curve.
        bands.push((top, height, rounded_inset(size, size, radius, top)));
        top += height;
    }
    if size - radius * 2. > 0. {
        bands.push((radius, size - radius * 2., 0.));
    }
    let mut top = size - radius;
    while top < size {
        let height = BAND.min(size - top);
        bands.push((top, height, rounded_inset(size, size, radius, top + height)));
        top += height;
    }
    bands
}

/// Lays out and draws its child with a rem size of `rem`.
struct RemScaled {
    rem: Pixels,
    child: AnyElement,
}

impl IntoElement for RemScaled {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for RemScaled {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout = window.with_rem_size(Some(self.rem), |window| self.child.request_layout(window, cx));
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        window.with_rem_size(Some(self.rem), |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_rem_size(Some(self.rem), |window| self.child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insets_follow_the_rounded_corners() {
        assert_eq!(rounded_inset(100., 100., 50., 50.), 0.);
        assert!((rounded_inset(100., 100., 50., 0.) - 50.).abs() < 1e-4);
        assert!((rounded_inset(100., 100., 50., 100.) - 50.).abs() < 1e-4);
        // At 10 of a 50 radius: 50 - sqrt(50² - 40²) = 20.
        assert!((rounded_inset(100., 100., 50., 10.) - 20.).abs() < 1e-4);
        assert_eq!(rounded_inset(100., 100., 20., 50.), 0.);
    }

    #[test]
    fn bands_cover_the_lens_without_gaps() {
        for (size, radius) in [(138., 69.), (148., 39.), (100., 0.)] {
            let bands = bands(size, radius);
            let mut top = 0.;
            for (band_top, height, _) in &bands {
                assert!((band_top - top).abs() < 1e-3, "{size} {radius}: {band_top} after {top}");
                top = band_top + height;
            }
            assert!((top - size).abs() < 1e-3);
        }
    }
}
