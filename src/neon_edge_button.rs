//! EasyUI's Neon Edge Button (<https://easyui.site/components/neon-edge-button>).
//!
//! ## EasyUI との違い
//!
//! - 縁を回る光（回転する `conic-gradient`）は、`canvas` で 1px の角丸の枠を細かく分け、それぞれをボタンの中心から
//!   見た角度の色で塗って描いています
//! - 押したときの 0.98 倍（`active:scale`）は、縁と地に掛けて中心を保って大きさを変え、中身の大きさは変えていません
//! - `prefers-reduced-motion`（光を止めて薄くする）はありません

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use gpui::{
    AnimationExt, AnyElement, App, Bounds, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    PathBuilder, Pixels, Point, RenderOnce, Styled, Window, canvas, div, point, prelude::*, px, rgb, rgba,
};

use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Tween};
use crate::pressable::{self, child_id, css_transition};
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, shadow};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A dark button with a beam of light running around its 1px edge.
///
/// ```no_run
/// use egpui::NeonEdgeButton;
/// use gpui::ParentElement as _;
/// # fn view() -> impl gpui::IntoElement {
/// NeonEdgeButton::new("deploy").child("Deploy preview")
/// # }
/// ```
#[derive(IntoElement)]
pub struct NeonEdgeButton {
    id: ElementId,
    speed: f32,
    glow: bool,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl NeonEdgeButton {
    /// A button labeled "Deploy preview" until a child is given, whose beam goes around once in 3 seconds.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            speed: 1.,
            glow: true,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// How fast the beam goes around: once in `3 / speed` seconds.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Whether a faint white glow surrounds the button.
    pub fn glow(mut self, glow: bool) -> Self {
        self.glow = glow;
        self
    }

    /// Runs `handler` when the button is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for NeonEdgeButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

const RADIUS: f32 = 10.;

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl RenderOnce for NeonEdgeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let pointer = pressable::pointer(window, cx, &id);
        let now = *pointer.read(cx);
        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if now.pressed { 0.98 } else { 1. },
            css_transition(0.15),
        );
        let hover = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if now.hovered { 1. } else { 0. },
            css_transition(0.3),
        );
        let theme = cx.theme();
        let label: Vec<AnyElement> = if self.children.is_empty() {
            vec!["Deploy preview".into_any_element()]
        } else {
            self.children
        };
        let seconds = 3. / self.speed.max(0.01);

        let element = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_none()
            .p(px(1.))
            .rounded(px(RADIUS))
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text_primary)
            .cursor_pointer()
            .when(self.glow, |button| {
                button.shadow(vec![shadow(0., 0., 24., -10., rgba(0xffffff66).into())])
            });
        let element = pressable::track_pointer(element, &pointer);
        let element = match self.on_click {
            Some(on_click) => element.on_click(on_click),
            None => element,
        };
        element
            .child(
                pressable::scaled(scale)
                    .child(div().absolute().size_full().with_animation(
                        child_id(&id, "beam"),
                        Tween::new(seconds, Easing::Linear).animation().repeat(),
                        |layer, delta| layer.child(beam(delta * TAU)),
                    ))
                    .child(div().absolute().inset(px(1.)).rounded(px(RADIUS - 1.)).bg(theme.bg)),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h(px(42.))
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .px_5()
                    .py_2p5()
                    .child(
                        Icon::new(IconName::Zap)
                            .color(hsla(0xe5e5e5))
                            .scale(motion::lerp(1., 1.1, hover)),
                    )
                    .child(div().flex().items_center().children(label)),
            )
    }
}

/// The beam's color at `angle` radians clockwise from the top, as EasyUI's
/// `conic-gradient(transparent 0deg, transparent 280deg, rgba(255,255,255,0.85) 340deg, transparent 360deg)`.
fn beam_color(angle: f32) -> Hsla {
    let degrees = angle.rem_euclid(TAU).to_degrees();
    let alpha = if degrees < 280. {
        0.
    } else if degrees < 340. {
        0.85 * (degrees - 280.) / 60.
    } else {
        0.85 * (360. - degrees) / 20.
    };
    hsla(WHITE).opacity(alpha)
}

/// `count + 1` points along the arc of radius `radius` about `center`, from `from` to `to` radians clockwise from
/// the right.
fn arc(center: Point<f32>, radius: f32, from: f32, to: f32, count: usize, points: &mut Vec<Point<f32>>) {
    for step in 0..=count {
        let angle = from + (to - from) * step as f32 / count as f32;
        points.push(point(center.x + radius * angle.cos(), center.y + radius * angle.sin()));
    }
}

/// Points around a rounded rectangle, clockwise from its top left corner: the same number of points, at the same
/// places of its corners and sides, for any size and radius.
fn outline(bounds: Bounds<f32>, radius: f32) -> Vec<Point<f32>> {
    const CORNER: usize = 8;
    const SIDE: usize = 24;
    let (left, top) = (bounds.origin.x, bounds.origin.y);
    let (right, bottom) = (left + bounds.size.width, top + bounds.size.height);
    let r = radius;
    let mut points = Vec::new();
    let side = |from: Point<f32>, to: Point<f32>, points: &mut Vec<Point<f32>>| {
        for step in 1..SIDE {
            let t = step as f32 / SIDE as f32;
            points.push(point(motion::lerp(from.x, to.x, t), motion::lerp(from.y, to.y, t)));
        }
    };
    arc(point(left + r, top + r), r, PI, PI + FRAC_PI_2, CORNER, &mut points);
    side(point(left + r, top), point(right - r, top), &mut points);
    arc(point(right - r, top + r), r, -FRAC_PI_2, 0., CORNER, &mut points);
    side(point(right, top + r), point(right, bottom - r), &mut points);
    arc(point(right - r, bottom - r), r, 0., FRAC_PI_2, CORNER, &mut points);
    side(point(right - r, bottom), point(left + r, bottom), &mut points);
    arc(point(left + r, bottom - r), r, FRAC_PI_2, PI, CORNER, &mut points);
    side(point(left, bottom - r), point(left, top + r), &mut points);
    points
}

/// The 1px rounded edge, each piece in the color of the beam turned `turn` radians at its angle from the center.
fn beam(turn: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let float = |bounds: Bounds<Pixels>| Bounds {
                origin: point(f32::from(bounds.origin.x), f32::from(bounds.origin.y)),
                size: gpui::size(f32::from(bounds.size.width), f32::from(bounds.size.height)),
            };
            let outer_bounds = float(bounds);
            let inner_bounds = Bounds {
                origin: point(outer_bounds.origin.x + 1., outer_bounds.origin.y + 1.),
                size: gpui::size(outer_bounds.size.width - 2., outer_bounds.size.height - 2.),
            };
            let outer = outline(outer_bounds, RADIUS);
            let inner = outline(inner_bounds, RADIUS - 1.);
            let center = outer_bounds.center();
            let pixels = |p: Point<f32>| point(px(p.x), px(p.y));
            for index in 0..outer.len() {
                let next = (index + 1) % outer.len();
                let middle = point(
                    (outer[index].x + outer[next].x) / 2.,
                    (outer[index].y + outer[next].y) / 2.,
                );
                // Clockwise from the top, as CSS's conic gradients measure.
                let angle = (middle.x - center.x).atan2(center.y - middle.y);
                let color = beam_color(angle - turn);
                if color.a <= 0. {
                    continue;
                }
                let mut piece = PathBuilder::fill();
                piece.add_polygon(
                    &[
                        pixels(outer[index]),
                        pixels(outer[next]),
                        pixels(inner[next]),
                        pixels(inner[index]),
                    ],
                    true,
                );
                if let Ok(path) = piece.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The edge's pieces join an outer and an inner point of the same index; both outlines must match in count.
    #[test]
    fn outlines_of_any_size_have_the_same_points() {
        let a = outline(Bounds::new(point(0., 0.), gpui::size(200., 44.)), 10.);
        let b = outline(Bounds::new(point(1., 1.), gpui::size(198., 42.)), 9.);
        assert_eq!(a.len(), b.len());
        assert!((a[0].x - 0.).abs() < 1e-4 && (a[0].y - 10.).abs() < 1e-4);
    }

    #[test]
    fn the_beam_is_brightest_at_340_degrees() {
        assert!((beam_color(340f32.to_radians()).a - 0.85).abs() < 1e-3);
        assert_eq!(beam_color(90f32.to_radians()).a, 0.);
    }
}
