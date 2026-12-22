// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! What the hanging charms of the group (Evil Eye, Nimbu Mirchi) share: reading the pointer, the two springs that
//! swing the charm, and the hanging layout.

use gpui::{
    App, ElementId, Hsla, MouseExitEvent, MouseMoveEvent, ParentElement, Styled, Window, canvas, div, px, relative,
};

use crate::motion::{self, Spring};
use crate::vector::{self, Affine};

/// The width and height of the charms' drawings.
pub(crate) const VIEW_BOX: (f32, f32) = (360., 520.);

/// How a charm swings: the props both charms take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SwingProps {
    pub(crate) max_rotation: f32,
    pub(crate) stiffness_x: f32,
    pub(crate) stiffness_y: f32,
    pub(crate) damping: f32,
}

impl Default for SwingProps {
    fn default() -> Self {
        Self {
            max_rotation: 13.,
            stiffness_x: 55.,
            stiffness_y: 45.,
            damping: 9.,
        }
    }
}

/// Where the swing is: the horizontal spring (-1 to 1), from which each layer takes its own rotation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Swing {
    pub(crate) x: f32,
}

impl Swing {
    /// A layer's rotation: `range` degrees at the spring's full offset.
    pub(crate) fn rotation(self, range: f32) -> f32 {
        self.x * range
    }
}

/// The pointer's offset from the container's center, in halves of its size, clamped to -1 to 1.
#[derive(Default)]
struct Pointer {
    target: (f32, f32),
    inside: bool,
}

/// The hanging layout: a 600px tall container with a ceiling line, and a 360px wide drawing that swings from its top
/// center. `paint` paints the drawing, given the swing and the transform from the drawing's coordinates to the
/// window.
pub(crate) fn hang(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    props: SwingProps,
    ceiling: Hsla,
    paint: impl Fn(&mut Window, Swing, &Affine) + 'static,
) -> gpui::Div {
    let pointer = window.with_id(id.clone(), |window| {
        window.use_keyed_state("pointer", cx, |_, _| Pointer::default())
    });
    let (tx, ty) = pointer.read(cx).target;
    let (x, y) = window.with_id(id.clone(), |window| {
        (
            motion::animate(
                window,
                cx,
                "swing-x",
                tx,
                Spring::new(props.stiffness_x, props.damping, 1.8),
            ),
            motion::animate(
                window,
                cx,
                "swing-y",
                ty,
                Spring::new(props.stiffness_y, props.damping + 1., 1.6),
            ),
        )
    });
    let rotate = x * props.max_rotation;
    let lift = y * 5.;

    let reader = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let move_pointer = pointer.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if !phase.bubble() {
                    return;
                }
                let inside = bounds.contains(&event.position);
                move_pointer.update(cx, |pointer, cx| {
                    if inside {
                        let (x0, y0) = vector::origin_of(bounds);
                        let (w, h) = vector::size_of(bounds);
                        if w == 0. || h == 0. {
                            return;
                        }
                        let x = (f32::from(event.position.x) - (x0 + w / 2.)) / (w / 2.);
                        let y = (f32::from(event.position.y) - (y0 + h / 2.)) / (h / 2.);
                        pointer.target = (x.clamp(-1., 1.), y.clamp(-1., 1.));
                        pointer.inside = true;
                        cx.notify();
                    } else if pointer.inside {
                        // Leaving: the springs ease back to rest.
                        *pointer = Pointer::default();
                        cx.notify();
                    }
                });
            });
            let exit_pointer = pointer.clone();
            window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
                exit_pointer.update(cx, |pointer, cx| {
                    if pointer.inside {
                        *pointer = Pointer::default();
                        cx.notify();
                    }
                });
            });
        },
    )
    .absolute()
    .inset_0();

    let drawing = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (x0, y0) = vector::origin_of(bounds);
            let (w, _) = vector::size_of(bounds);
            let scale = w / VIEW_BOX.0;
            if scale <= 0. {
                return;
            }
            // `rotate` and `y` about the top center (`origin-top`), in the drawing's units.
            let to_window = Affine::rotate_about(rotate, VIEW_BOX.0 / 2., 0.)
                .then(Affine::translate(0., lift / scale))
                .then(Affine::scale(scale, scale))
                .then(Affine::translate(x0, y0));
            paint(window, Swing { x }, &to_window);
        },
    )
    .size_full();

    let mut swinging = div().relative().mt(gpui::rems(3.5)).w(px(VIEW_BOX.0)).max_w_full();
    swinging.style().aspect_ratio = Some(VIEW_BOX.0 / VIEW_BOX.1);

    div()
        .relative()
        .flex()
        .w_full()
        .min_h(px(600.))
        .items_start()
        .justify_center()
        .overflow_hidden()
        .child(reader)
        .child(
            div()
                .absolute()
                .left(relative(0.5))
                .ml(px(-0.5))
                .top_0()
                .h_16()
                .w(px(1.))
                .bg(ceiling),
        )
        .child(swinging.child(drawing))
}

/// SVG's `radialGradient` in `objectBoundingBox` units (`cx`, `cy` and `r` as shares of the shape's bounds), for a
/// shape whose bounds start at `(x, y)` and are `w` by `h`.
pub(crate) fn bounding_radial(
    (x, y, w, h): (f32, f32, f32, f32),
    (cx, cy, r): (f32, f32, f32),
    stops: &[(f32, Hsla)],
) -> vector::Radial<'_> {
    vector::Radial {
        center: (x + cx * w, y + cy * h),
        radius: (r * w, r * h),
        stops,
    }
}

/// An sRGB color `0xrrggbb` with `alpha`.
pub(crate) use crate::canvas_2d::hexa as hex;
