// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Nimbu Mirchi (<https://easyui.site/components/nimbu-mirchi>).
//!
//! ## Differences from EasyUI
//!
//! - The SVG is drawn on a `canvas`. A `linearGradient` of 3 or more colors is painted in bands, one between each two
//!   colors, and a `radialGradient` as rings of one color each, laid over each other.
//! - The centers the layers turn about are the values measured on easyui.site (framer-motion puts them at the center of
//!   each layer's bounds).
//! - `caption` is for screen readers and is off the screen. It is not used, as GPUI has nothing that reads aloud.
//! - The motion does not stop under `prefers-reduced-motion`.

use gpui::{App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window};

use crate::canvas_2d;
use crate::hanging::{self, SwingProps, bounding_radial, hex};
use crate::tailwind;
use crate::theme::ActiveTheme;
use crate::vector::{self, Affine, Linear, P, Paint};

const ANCHOR_X: f32 = hanging::VIEW_BOX.0 / 2.;
// The centers of the layers' bounds, where framer-motion turns them (measured on easyui.site).
const CLUSTER_PIVOT: P = (173.54, 147.83);
const LEMON_PIVOT: P = (184., 345.);
const STRINGS_PIVOT: P = (171., 483.);

struct Chilli {
    body: &'static str,
    shine: &'static str,
    stem: P,
    rotate: f32,
}

const CHILLIES: [Chilli; 4] = [
    Chilli {
        body: "M50 30 C 80 14, 220 16, 305 50 C 318 56, 318 70, 305 76 C 220 100, 90 96, 56 80 C 42 70, 38 42, 50 30 Z",
        shine: "M70 32 C 140 24, 230 26, 290 50",
        stem: (305., 60.),
        rotate: -3.,
    },
    Chilli {
        body: "M30 92 C 90 78, 260 82, 320 110 C 332 118, 330 130, 316 138 C 240 158, 90 156, 44 142 C 28 134, 18 102, 30 92 Z",
        shine: "M60 96 C 150 86, 250 88, 308 112",
        stem: (320., 120.),
        rotate: 2.,
    },
    Chilli {
        body: "M52 158 C 100 144, 250 146, 308 170 C 322 178, 320 192, 304 198 C 230 218, 90 216, 60 200 C 44 192, 40 168, 52 158 Z",
        shine: "M70 162 C 160 152, 240 154, 296 174",
        stem: (308., 180.),
        rotate: -2.,
    },
    Chilli {
        body: "M40 220 C 90 206, 260 208, 314 232 C 326 240, 322 254, 308 260 C 230 278, 100 276, 52 262 C 38 254, 28 230, 40 220 Z",
        shine: "M64 224 C 160 214, 250 216, 302 236",
        stem: (314., 240.),
        rotate: 4.,
    },
];

/// A hanging nimbu-mirchi charm: four green chillies over a lemon, a knot and three trailing strings, that swings
/// with weight as the pointer moves across it.
///
/// ```no_run
/// use egpui::NimbuMirchi;
/// # fn view() -> impl gpui::IntoElement {
/// NimbuMirchi::new("charm").damping(12.)
/// # }
/// ```
#[derive(IntoElement)]
pub struct NimbuMirchi {
    id: ElementId,
    props: SwingProps,
}

impl NimbuMirchi {
    /// A charm that turns up to 13 degrees. `id` keeps its springs from one frame to the next.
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

impl RenderOnce for NimbuMirchi {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let (ceiling, string) = if dark {
            (tailwind::NEUTRAL_700, tailwind::NEUTRAL_600)
        } else {
            (tailwind::NEUTRAL_300, tailwind::NEUTRAL_400)
        };
        let string: Hsla = gpui::rgb(string).into();
        hanging::hang(
            window,
            cx,
            &self.id,
            self.props,
            gpui::rgb(ceiling).into(),
            move |window, swing, whole| {
                // The suspending string: 1px wide and 56px tall, above the drawing, in CSS pixels.
                let scale = whole.scale_factor();
                let half = 0.5 / scale;
                let top = -56. / scale;
                let suspending = whole.apply_all(&[
                    (ANCHOR_X - half, top),
                    (ANCHOR_X + half, top),
                    (ANCHOR_X + half, 0.),
                    (ANCHOR_X - half, 0.),
                ]);
                vector::fill_contours(window, &[suspending], Paint::Solid(string), 1.);

                let cluster = Affine::rotate_about(swing.rotation(7.), CLUSTER_PIVOT.0, CLUSTER_PIVOT.1).then(*whole);
                for chilli in &CHILLIES {
                    paint_chilli(
                        window,
                        chilli,
                        &Affine::rotate_about(chilli.rotate, ANCHOR_X, 60.).then(cluster),
                    );
                }
                paint_lemon(
                    window,
                    &Affine::rotate_about(swing.rotation(3.), LEMON_PIVOT.0, LEMON_PIVOT.1).then(*whole),
                );
                paint_knot(window, whole);
                paint_strings(
                    window,
                    &Affine::rotate_about(swing.rotation(5.), STRINGS_PIVOT.0, STRINGS_PIVOT.1).then(*whole),
                );
            },
        )
    }
}

/// The top and bottom of `points`.
fn vertical_extent(points: &[P]) -> (f32, f32) {
    points
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &(_, y)| (lo.min(y), hi.max(y)))
}

fn paint_chilli(window: &mut Window, chilli: &Chilli, transform: &Affine) {
    let body = [
        (0., hex(0x3f8b2a, 1.)),
        (0.55, hex(0x2e6b1e, 1.)),
        (1., hex(0x234f18, 1.)),
    ];
    let dark = [(0., hex(0x1e3f14, 1.)), (1., hex(0x0f2409, 1.))];
    for contour in crate::svg_path::contours(chilli.body) {
        let (top, bottom) = vertical_extent(&contour.points);
        for (stops, opacity) in [(&body[..], 1.), (&dark[..], 0.35)] {
            vector::fill_linear(
                window,
                &contour.points,
                Linear {
                    from: (0., top),
                    to: (0., bottom),
                    stops,
                },
                transform,
                opacity,
            );
        }
    }

    let shine = [(0., hex(0x9bd86a, 0.85)), (1., hex(0x9bd86a, 0.))];
    for contour in crate::svg_path::contours(chilli.shine) {
        let (top, bottom) = vertical_extent(&contour.points);
        vector::stroke_round(
            window,
            &transform.apply_all(&contour.points),
            3.5 * transform.scale_factor(),
            Paint::Linear {
                from: transform.apply((0., top)),
                to: transform.apply((0., bottom)),
                stops: &shine,
            },
            0.9,
        );
    }

    let (x, y) = chilli.stem;
    let stem = transform.apply_all(&canvas_2d::ellipse((x, y), 5., 3.4, 0., 24));
    vector::fill_contours(window, &[stem], Paint::Solid(hex(0x1b3a11, 1.)), 1.);
    let tip = transform.apply_all(&canvas_2d::ellipse((x - 1.5, y - 1.), 2., 1.2, 0., 16));
    vector::fill_contours(window, &[tip], Paint::Solid(hex(0x2e5a1f, 1.)), 0.8);
}

fn paint_lemon(window: &mut Window, transform: &Affine) {
    let (cx, cy, rx, ry) = (ANCHOR_X, 340., 92., 86.);
    let ellipse = |x: f32, y: f32, rx: f32, ry: f32| {
        (
            canvas_2d::ellipse((x, y), rx, ry, 0., 96),
            (x - rx, y - ry, rx * 2., ry * 2.),
        )
    };

    let body = [
        (0., hex(0xffe36b, 1.)),
        (0.6, hex(0xf2c72f, 1.)),
        (1., hex(0xc2901a, 1.)),
    ];
    let (shape, bounds) = ellipse(cx, cy, rx, ry);
    vector::fill_radial(
        window,
        &shape,
        bounding_radial(bounds, (0.4, 0.35, 0.75), &body),
        transform,
        1.,
    );
    let shadow = [(0., hex(0x7a5a0e, 0.45)), (1., hex(0x7a5a0e, 0.))];
    let (shape, bounds) = ellipse(cx + 8., cy + 10., rx, ry);
    vector::fill_radial(
        window,
        &shape,
        bounding_radial(bounds, (0.65, 0.8, 0.55), &shadow),
        transform,
        1.,
    );
    let highlight = [(0., hex(0xfffbe0, 0.9)), (1., hex(0xfffbe0, 0.))];
    let (shape, bounds) = ellipse(cx - 22., cy - 28., 36., 22.);
    vector::fill_radial(
        window,
        &shape,
        bounding_radial(bounds, (0.35, 0.3, 0.22), &highlight),
        transform,
        1.,
    );

    for contour in crate::svg_path::contours("M254 332 q 6 -2 10 4 q -2 8 -10 6 z") {
        let nipple = transform.apply_all(&contour.points);
        vector::fill_contours(window, &[nipple], Paint::Solid(hex(0xc28a12, 1.)), 0.85);
    }
    let pores = [
        (cx - 38., cy - 8., 1.6, 0.55),
        (cx + 28., cy - 18., 1.4, 0.55),
        (cx - 12., cy + 30., 1.6, 0.5),
        (cx + 36., cy + 22., 1.4, 0.5),
        (cx - 42., cy + 16., 1.2, 0.45),
        (cx + 4., cy - 2., 1.2, 0.4),
    ];
    for (x, y, r, opacity) in pores {
        let pore = transform.apply_all(&canvas_2d::ellipse((x, y), r, r, 0., 16));
        vector::fill_contours(window, &[pore], Paint::Solid(hex(0xe0a91a, 1.)), opacity);
    }
}

fn paint_knot(window: &mut Window, transform: &Affine) {
    let knot = [(0., hex(0x3a3a3a, 1.)), (1., hex(0x161616, 1.))];
    vector::fill_linear(
        window,
        &canvas_2d::rounded_rect(ANCHOR_X - 28., 418., 56., 28., [6.; 4]),
        Linear {
            from: (0., 418.),
            to: (0., 446.),
            stops: &knot,
        },
        transform,
        1.,
    );
    let rect = |x: f32, w: f32| transform.apply_all(&[(x, 418.), (x + w, 418.), (x + w, 446.), (x, 446.)]);
    vector::fill_contours(window, &[rect(ANCHOR_X - 1., 2.)], Paint::Solid(hex(0x0a0a0a, 1.)), 0.7);
    vector::fill_contours(
        window,
        &[rect(ANCHOR_X - 16., 1.)],
        Paint::Solid(hex(0x2a2a2a, 1.)),
        0.6,
    );
}

fn paint_strings(window: &mut Window, transform: &Affine) {
    let strings = [
        (
            "M168 446 C 162 466, 174 482, 158 500 C 152 506, 156 514, 150 520",
            0x5a5a5a,
            1.4,
        ),
        (
            "M180 446 C 188 466, 172 482, 188 500 C 196 508, 192 514, 200 520",
            0x777777,
            1.1,
        ),
        ("M156 446 C 144 462, 156 478, 142 494", 0x8c8c8c, 1.),
    ];
    let scale = transform.scale_factor();
    for (path, color, width) in strings {
        for contour in crate::svg_path::contours(path) {
            vector::stroke_round(
                window,
                &transform.apply_all(&contour.points),
                width * scale,
                Paint::Solid(hex(color, 1.)),
                1.,
            );
        }
    }
}
