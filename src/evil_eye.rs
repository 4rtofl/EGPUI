// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Evil Eye (<https://easyui.site/components/evil-eye>).
//!
//! ## Differences from EasyUI
//!
//! - The SVG is drawn on a `canvas`. A `linearGradient` of three or more colors is painted in separate bands, one
//!   between each two colors, and a `radialGradient` as rings of one color each laid over one another.
//! - The round ends of the cord's dashes (`strokeDasharray="3 3"` with `strokeLinecap="round"`) are replaced by dashes
//!   made longer by the roundness of the ends (4.6 and 1.4).
//! - The centers the layers turn about are the values measured on easyui.site (framer-motion puts them at the center of
//!   each layer's bounds).
//! - `caption` is for screen readers, off the screen, and is not used, since GPUI has no screen reader support.
//! - The motion does not stop under `prefers-reduced-motion`.

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};

use crate::canvas_2d;
use crate::hanging::{self, SwingProps, bounding_radial, hex};
use crate::tailwind;
use crate::theme::ActiveTheme;
use crate::vector::{self, Affine, Linear, P, Paint, Radial};

const ANCHOR_X: f32 = hanging::VIEW_BOX.0 / 2.;
const DISC_CX: f32 = ANCHOR_X;
const DISC_CY: f32 = 280.;
const DISC_R: f32 = 118.;
// The centers of the layers' bounds, where framer-motion turns them (measured on easyui.site).
const CORD_PIVOT: P = (179.97, 46.);
const CAP_PIVOT: P = (180., 169.);

/// A hanging evil eye amulet: a navy disc with white, sky blue and navy rings on a braided cord, that swings with
/// weight as the pointer moves across it.
///
/// ```no_run
/// use egpui::EvilEye;
/// # fn view() -> impl gpui::IntoElement {
/// EvilEye::new("amulet").max_rotation(10.)
/// # }
/// ```
#[derive(IntoElement)]
pub struct EvilEye {
    id: ElementId,
    props: SwingProps,
}

impl EvilEye {
    /// An amulet that turns up to 13 degrees. `id` keeps its springs from one frame to the next.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            props: SwingProps::default(),
        }
    }

    /// The rotation, in degrees, with the pointer at the container's edge.
    pub fn max_rotation(mut self, degrees: f32) -> Self {
        self.props.max_rotation = degrees;
        self
    }

    /// The horizontal spring's stiffness: higher follows the pointer more snappily.
    pub fn stiffness_x(mut self, stiffness: f32) -> Self {
        self.props.stiffness_x = stiffness;
        self
    }

    /// The vertical spring's stiffness.
    pub fn stiffness_y(mut self, stiffness: f32) -> Self {
        self.props.stiffness_y = stiffness;
        self
    }

    /// The springs' damping: higher swings past less.
    pub fn damping(mut self, damping: f32) -> Self {
        self.props.damping = damping;
        self
    }

    /// EasyUI's text for screen readers. GPUI has no screen reader support, so it is not shown.
    pub fn caption(self, _caption: impl Into<SharedString>) -> Self {
        self
    }
}

impl RenderOnce for EvilEye {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ceiling = gpui::rgb(if cx.theme().is_dark() {
            tailwind::NEUTRAL_500
        } else {
            tailwind::NEUTRAL_300
        });
        hanging::hang(
            window,
            cx,
            &self.id,
            self.props,
            ceiling.into(),
            |window, swing, whole| {
                paint_cord(
                    window,
                    &Affine::rotate_about(swing.rotation(9.), CORD_PIVOT.0, CORD_PIVOT.1).then(*whole),
                );
                paint_cap(
                    window,
                    &Affine::rotate_about(swing.rotation(7.), CAP_PIVOT.0, CAP_PIVOT.1).then(*whole),
                );
                paint_disc(
                    window,
                    &Affine::rotate_about(swing.rotation(5.), DISC_CX, DISC_CY).then(*whole),
                );
                let floor = [(0., hex(0x000000, 0.45)), (1., hex(0x000000, 0.))];
                let (cy, rx) = (DISC_CY + DISC_R + 60., DISC_R * 0.9);
                vector::fill_radial(
                    window,
                    &canvas_2d::ellipse((DISC_CX, cy), rx, 10., 0., 64),
                    Radial {
                        center: (DISC_CX, cy),
                        radius: (rx, 10.),
                        stops: &floor,
                    },
                    whole,
                    1.,
                );
            },
        )
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Vec<P> {
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

fn circle(cx: f32, cy: f32, r: f32) -> Vec<P> {
    canvas_2d::ellipse((cx, cy), r, r, 0., 96)
}

fn paint_cord(window: &mut Window, transform: &Affine) {
    let cord = [
        (0., hex(0x1f3fb0, 1.)),
        (0.5, hex(0x4f7ae8, 1.)),
        (1., hex(0x1f3fb0, 1.)),
    ];
    let scale = transform.scale_factor();
    for side in [-1., 1.] {
        let start = (ANCHOR_X + 14. * side, 0.);
        let mut points = vec![start];
        points.extend(crate::svg_path::cubic(
            start,
            (ANCHOR_X + 22. * side, 30.),
            (ANCHOR_X + 6. * side, 60.),
            (ANCHOR_X + 10. * side, 92.),
            16,
        ));
        // The gradient runs across the curve's own bounds, left to right.
        let (left, right) = points
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &(x, _)| (lo.min(x), hi.max(x)));
        for shape in vector::stroke_outline(&points, 7.) {
            vector::fill_linear(
                window,
                &shape,
                Linear {
                    from: (left, 0.),
                    to: (right, 0.),
                    stops: &cord,
                },
                transform,
                1.,
            );
        }
        vector::stroke_dashed(
            window,
            &transform.apply_all(&points),
            false,
            1.6 * scale,
            Paint::Solid(hex(0xa8c4f5, 1.)),
            0.85,
            Some(&[4.6 * scale, 1.4 * scale]),
        );
    }
}

fn paint_cap(window: &mut Window, transform: &Affine) {
    let (x, y) = (DISC_CX - 18., DISC_CY - DISC_R - 4.);
    let body = [
        (0., hex(0xd8d8e0, 1.)),
        (0.5, hex(0x9c9ca8, 1.)),
        (1., hex(0x6a6a78, 1.)),
    ];
    vector::fill_linear(
        window,
        &canvas_2d::rounded_rect(x, y, 36., 22., [6.; 4]),
        Linear {
            from: (x, y),
            to: (x, y + 22.),
            stops: &body,
        },
        transform,
        1.,
    );
    let rim = [
        (0., hex(0x5a5a66, 1.)),
        (0.5, hex(0xe8e8f0, 1.)),
        (1., hex(0x5a5a66, 1.)),
    ];
    let rim_y = DISC_CY - DISC_R + 14.;
    vector::fill_linear(
        window,
        &rect(x, rim_y, 36., 4.),
        Linear {
            from: (x, rim_y),
            to: (x + 36., rim_y),
            stops: &rim,
        },
        transform,
        0.7,
    );
    let pin = transform.apply_all(&rect(DISC_CX - 1.5, y, 3., 22.));
    vector::fill_contours(window, &[pin], Paint::Solid(hex(0x3a3a44, 1.)), 0.9);
    let highlight = transform.apply_all(&canvas_2d::ellipse(
        (DISC_CX - 8., DISC_CY - DISC_R + 4.),
        8.,
        2.,
        0.,
        32,
    ));
    vector::fill_contours(window, &[highlight], Paint::Solid(hex(0xffffff, 1.)), 0.4);
}

fn paint_disc(window: &mut Window, transform: &Affine) {
    let (cx, cy) = (DISC_CX, DISC_CY);
    let bounds_of = |r: f32| (cx - r, cy - r, r * 2., r * 2.);
    let disc = circle(cx, cy, DISC_R);
    let radial = |window: &mut Window, shape: &[P], gradient: Radial| {
        vector::fill_radial(window, shape, gradient, transform, 1.);
    };

    let body = [
        (0., hex(0x3a55b0, 1.)),
        (0.55, hex(0x1b2c73, 1.)),
        (1., hex(0x0a1340, 1.)),
    ];
    radial(
        window,
        &disc,
        bounding_radial(bounds_of(DISC_R), (0.38, 0.32, 0.78), &body),
    );
    let shadow = [(0., hex(0x04082a, 0.55)), (1., hex(0x04082a, 0.))];
    radial(
        window,
        &disc,
        bounding_radial(bounds_of(DISC_R), (0.65, 0.8, 0.55), &shadow),
    );
    let rim = [(0.92, hex(0x3a55b0, 0.)), (1., hex(0x3a55b0, 0.9))];
    radial(window, &disc, bounding_radial(bounds_of(DISC_R), (0.5, 0.5, 0.5), &rim));

    let highlight = [(0., hex(0xffffff, 0.45)), (1., hex(0xffffff, 0.))];
    let (hx, hy, hrx, hry) = (cx - 36., cy - 48., 36., 22.);
    radial(
        window,
        &canvas_2d::ellipse((hx, hy), hrx, hry, 0., 64),
        bounding_radial((hx - hrx, hy - hry, hrx * 2., hry * 2.), (0.32, 0.22, 0.22), &highlight),
    );

    let white = [(0., hex(0xffffff, 1.)), (1., hex(0xd8dcea, 1.))];
    let r = DISC_R * 0.72;
    radial(
        window,
        &circle(cx, cy, r),
        bounding_radial(bounds_of(r), (0.5, 0.5, 0.5), &white),
    );
    let blue = [(0., hex(0xa6d9f2, 1.)), (1., hex(0x5fa8da, 1.))];
    let r = DISC_R * 0.48;
    radial(
        window,
        &circle(cx, cy, r),
        bounding_radial(bounds_of(r), (0.4, 0.35, 0.6), &blue),
    );
    let pupil = [(0., hex(0x1b2c73, 1.)), (1., hex(0x04082a, 1.))];
    let r = DISC_R * 0.26;
    radial(
        window,
        &circle(cx, cy, r),
        bounding_radial(bounds_of(r), (0.4, 0.35, 0.65), &pupil),
    );

    let glint = transform.apply_all(&canvas_2d::ellipse(
        (cx - DISC_R * 0.08, cy - DISC_R * 0.1),
        6.,
        4.,
        0.,
        32,
    ));
    vector::fill_contours(window, &[glint], Paint::Solid(hex(0xffffff, 1.)), 0.9);
    let spark = transform.apply_all(&canvas_2d::ellipse(
        (cx + DISC_R * 0.1, cy + DISC_R * 0.08),
        1.6,
        1.6,
        0.,
        16,
    ));
    vector::fill_contours(window, &[spark], Paint::Solid(hex(0xffffff, 1.)), 0.7);
}
