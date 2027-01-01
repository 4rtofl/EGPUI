// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! Money Card's own drawings: its stroked icons (`Ico`, `HexIcon`), the ball of Dribbble (`BallIcon`), the spinner,
//! the check of a sent payment, and the faces of people and transactions (`Face`, `TxIcon`).

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, Hsla, IntoElement, ParentElement, Pixels, SharedUri, Styled,
    Window, canvas, div, img, prelude::*, px, rgb,
};

use crate::canvas_2d;
use crate::icon::Icon;
use crate::photo;
use crate::vector::{self, Affine, Linear, P, Paint};

use super::Avatar;

/// `P`: the paths of `Ico`, in a 24px box.
pub(crate) const UP: &str = "M12 20V5M6 11l6-6 6 6";
pub(crate) const DOWN: &str = "M12 4v15M6 13l6 6 6-6";
pub(crate) const SWAP: &str = "M7 20V5M3.5 8.5 7 5l3.5 3.5M17 4v15M13.5 15.5 17 19l3.5-3.5";
pub(crate) const CLOSE: &str = "M6 6l12 12M18 6 6 18";
/// `back` with each `a1 1 0 0 1 …` corner as its quarter circle in a cubic.
pub(crate) const BACK: &str =
    "M9 5h11C20.552 5 21 5.448 21 6v12C21 18.552 20.552 19 20 19H9L3 12ZM12.5 9.5l5 5M17.5 9.5l-5 5";
pub(crate) const COPY: &str = "M9 9h10v10H9zM5 15V5h10";
const HEX: &str = "M12 2.6 20.2 7.3v9.4L12 21.4 3.8 16.7V7.3Z";
const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";

/// The transform from a `view` box drawn at `bounds` (its center kept) at `scale`.
fn view_transform(bounds: Bounds<Pixels>, view: f32, scale: f32) -> Affine {
    let size = f32::from(bounds.size.width).min(f32::from(bounds.size.height));
    let unit = size / view * scale;
    let (x, y) = vector::origin_of(bounds);
    let (w, h) = vector::size_of(bounds);
    let (left, top) = (x + (w - view * unit) / 2., y + (h - view * unit) / 2.);
    Affine::scale(unit, unit).then(Affine::translate(left, top))
}

/// Strokes the SVG path `data` of a `view` box with round ends.
fn stroke_path(window: &mut Window, transform: &Affine, data: &str, width: f32, color: Hsla, round: bool) {
    let width = width * transform.scale_factor();
    for contour in crate::svg_path::contours(data) {
        let points = transform.apply_all(&contour.points);
        if contour.closed || !round {
            vector::stroke(window, &points, contour.closed, width, Paint::Solid(color), 1.);
        } else {
            vector::stroke_round(window, &points, width, Paint::Solid(color), 1.);
        }
    }
}

/// `Ico`: the path `data` of a 24px box, stroked `stroke_width` wide with round ends, `size` square.
pub(crate) fn ico(data: &'static str, size: Pixels, stroke_width: f32, color: Hsla) -> impl IntoElement {
    ico_scaled(data, size, stroke_width, color, 1.)
}

/// [`ico`] scaled about its center.
pub(crate) fn ico_scaled(
    data: &'static str,
    size: Pixels,
    stroke_width: f32,
    color: Hsla,
    scale: f32,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let transform = view_transform(bounds, 24., scale);
            stroke_path(window, &transform, data, stroke_width, color, true);
        },
    )
    .flex_none()
    .size(size)
}

/// `HexIcon`: a hexagon around a ring, 22px.
pub(crate) fn hex_icon(color: Hsla, scale: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let transform = view_transform(bounds, 24., scale);
            stroke_path(window, &transform, HEX, 1.7, color, false);
            let ring = transform.apply_all(&canvas_2d::ellipse((12., 12.), 3.2, 3.2, 0., 48));
            let width = 1.7 * transform.scale_factor();
            vector::stroke(window, &ring, true, width, Paint::Solid(color), 1.);
        },
    )
    .flex_none()
    .size(px(22.))
}

/// `BallIcon`: Dribbble's ball, filling its parent.
pub(crate) fn ball_icon() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |bounds, _, window, _| {
            let transform = view_transform(bounds, 48., 1.);
            let stops = [
                (0., rgb(0xd9c4f6).into()),
                (0.55, rgb(0xb98be8).into()),
                (1., rgb(0xf0a7c8).into()),
            ];
            // `x1="0" y1="0" x2="1" y2="1"` of the circle's box.
            let gradient = Linear {
                from: (5., 5.),
                to: (43., 43.),
                stops: &stops,
            };
            vector::fill_linear(
                window,
                &canvas_2d::ellipse((24., 24.), 19., 19., 0., 96),
                gradient,
                &transform,
                1.,
            );
            let white = gpui::white().opacity(0.6);
            for data in ["M7 19c10 4 23 4 34-3", "M9 35c9-8 20-9 31-2", "M19 5.5c5 10 5 27-1 37"] {
                stroke_path(window, &transform, data, 2., white, true);
            }
        },
    )
    .size_full()
}

/// The spinner of a pending payment: a faint ring and a quarter of it turning once a second (`animate-spin`), 20px.
pub(crate) fn spinner(id: impl Into<gpui::ElementId>, color: Hsla) -> impl IntoElement {
    div().flex_none().size_5().with_animation(
        id,
        Animation::new(Duration::from_secs(1)).repeat(),
        move |element, t| {
            element.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let transform = view_transform(bounds, 24., 1.);
                        let width = 3. * transform.scale_factor();
                        let ring = transform.apply_all(&canvas_2d::ellipse((12., 12.), 9., 9., 0., 64));
                        vector::stroke(window, &ring, true, width, Paint::Solid(color.opacity(0.3)), 1.);
                        // `M21 12a9 9 0 0 0-9-9`: from 3 o'clock back to 12, turned by the spin.
                        let turn = t * std::f32::consts::TAU;
                        let arc: Vec<P> = (0..=24)
                            .map(|step| {
                                let angle = turn - std::f32::consts::FRAC_PI_2 * step as f32 / 24.;
                                (12. + 9. * angle.cos(), 12. + 9. * angle.sin())
                            })
                            .collect();
                        vector::stroke_round(window, &transform.apply_all(&arc), width, Paint::Solid(color), 1.);
                    },
                )
                .size_full(),
            )
        },
    )
}

/// The check of a sent payment, drawn up to `progress` of its length (`pathLength`), 40px.
pub(crate) fn check_mark(color: Hsla, progress: f32, scale: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if progress <= 0. {
                return;
            }
            let transform = view_transform(bounds, 24., scale);
            let points = crate::svg_path::contours(CHECK).remove(0).points;
            let lengths: Vec<f32> = points
                .windows(2)
                .map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1))
                .collect();
            let mut left = lengths.iter().sum::<f32>() * progress.min(1.);
            let mut drawn = vec![points[0]];
            for (pair, length) in points.windows(2).zip(&lengths) {
                if left >= *length {
                    drawn.push(pair[1]);
                    left -= length;
                } else {
                    let t = left / length;
                    drawn.push((
                        pair[0].0 + (pair[1].0 - pair[0].0) * t,
                        pair[0].1 + (pair[1].1 - pair[0].1) * t,
                    ));
                    break;
                }
            }
            let width = 2.4 * transform.scale_factor();
            vector::stroke_round(window, &transform.apply_all(&drawn), width, Paint::Solid(color), 1.);
        },
    )
    .flex_none()
    .size_10()
}

/// `isSrc`: whether the text is an image's address.
fn is_src(text: &str) -> bool {
    ["http:", "https:", "/", "data:", "blob:"]
        .iter()
        .any(|start| text.starts_with(start))
}

/// `Face`: an avatar filling its parent of `box_size` px; text (an emoji) is centered, in the parent's font size.
pub(crate) fn face(avatar: &Avatar, box_size: f32, window: &mut Window, cx: &mut App) -> AnyElement {
    let centered = || div().size_full().flex().items_center().justify_center();
    match avatar {
        // `object-cover` in the round avatar: the photo's middle square, drawn round.
        Avatar::Text(text) if is_src(text) => {
            let source = SharedUri::from(text.clone());
            let key = gpui::ElementId::Name(format!("money-card-face-{text}").into());
            match photo::square_photo(key, source.clone(), window, cx) {
                Some(photo) => img(photo).size_full().rounded_full().into_any_element(),
                None => img(source)
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover)
                    .into_any_element(),
            }
        }
        Avatar::Text(text) => centered()
            .line_height(gpui::relative(1.))
            .child(text.clone())
            .into_any_element(),
        Avatar::Icon {
            name,
            color,
            size,
            stroke_width,
        } => centered()
            .child(
                Icon::new(*name)
                    .size(px(box_size * size))
                    .color(*color)
                    .stroke_width(*stroke_width),
            )
            .into_any_element(),
        Avatar::Ball => centered().child(ball_icon()).into_any_element(),
        Avatar::Custom(build) => centered().child(build(window, cx)).into_any_element(),
    }
}

/// `TxIcon`: a white circle (`text-[1.3em]`) with the transaction's icon, or an arrow up for money out and down for
/// money in.
pub(crate) fn tx_icon(
    icon: Option<&Avatar>,
    amount: f64,
    box_size: f32,
    font_size: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let content = match icon {
        Some(icon) => face(icon, box_size, window, cx),
        None => div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div().size(gpui::relative(0.45)).child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let transform = view_transform(bounds, 24., 1.);
                            let data = if amount < 0. { UP } else { DOWN };
                            stroke_path(
                                window,
                                &transform,
                                data,
                                1.8,
                                rgb(crate::tailwind::NEUTRAL_600).into(),
                                true,
                            );
                        },
                    )
                    .size_full(),
                ),
            )
            .into_any_element(),
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_full()
        .bg(gpui::white())
        // `shadow-[inset_0_0_0_1px_rgba(0,0,0,0.06)]`
        .border_1()
        .border_color(gpui::black().opacity(0.06))
        .text_size(px(font_size * 1.3))
        .child(content)
        .into_any_element()
}
