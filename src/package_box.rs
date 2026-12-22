// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Package Box (<https://easyui.site/components/package-box>).
//!
//! ## Differences from EasyUI
//!
//! - The box is CSS 3D in EasyUI. Here its faces are polygons on a `canvas`, put through the same transforms and
//!   perspective, and painted so that a face lying wholly behind another's plane goes first; faces that cut through
//!   each other's planes go farthest first instead of being split as a browser does.
//! - The cardboard's grain (an SVG `feTurbulence` noise) is not drawn. `inset` shadows are gradients along the
//!   face's edges.
//! - The packing slip is drawn on the canvas. GPUI cannot turn text, so while the paper is turned its lines of text
//!   are drawn as bars in its plane, and the text itself appears as the paper comes to face the viewer. Each piece
//!   of text is one line, cut short with "…" if it does not fit, with its `tracking`; `tabular-nums` is not drawn, as
//!   the canvas's text takes no font features. The stamp's turned word is a picture resvg draws, which finds only the
//!   system's fonts, so it is in the system's sans, not Geist.
//! - `ui-serif` is Georgia (macOS's New York cannot be asked for by name). The title is in the ink's color: on
//!   easyui.site the site's own `h3` color reaches it and makes it white on the white paper.
//! - The stamp's `mix-blend-mode: multiply` is its color multiplied by the paper's color.
//! - [`PackageBox::child`] replaces the slip as `children` does, but it is shown, unscaled, in a box the size the
//!   paper is drawn, as the paper comes to face the viewer; the paper is blank while it turns. `label` and
//!   `symbols` can be hidden ([`PackageBox::label`], [`PackageBox::symbols`]) and not replaced. `className`,
//!   `paperClassName` and `prefers-reduced-motion` are not offered.
//! - The hint button's `active:scale-[0.97]` is its text drawn 0.97 times as large.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, MouseButton, MouseMoveEvent, ParentElement, RenderOnce,
    SharedString, Styled, Subscription, Window, canvas, div, prelude::*, px, relative,
};

use crate::canvas_2d::{Mix, gradient_at};
use crate::card_canvas::{
    Align, Camera, Face, Lettering, P2, Radial, Scene3, Text, Transform3, V3, clip_convex, cubic, ellipse, flag,
    gradient_strips, hex, hexa, key, lettered_width, rounded_rect, shadow_layers, text_picture, text_width, truncate,
    truncate_lettered, v3,
};
use crate::focus::{focus_visible, is_focus_visible, keyed_focus, outline};
use crate::layout::measure;
use crate::motion::Spring;
use crate::motion::{self, Easing, Tween};
use crate::theme::ActiveTheme;

/// One line of a [`PackageSlip`]'s list.
#[derive(Clone, Debug, Default)]
pub struct PackageSlipItem {
    /// What it is.
    pub name: SharedString,
    /// How many; above 1 it is written before the name, as "2× Linen pouch".
    pub qty: Option<u32>,
    /// Its price, on the right.
    pub price: Option<SharedString>,
}

impl PackageSlipItem {
    /// One `name`, with `price`.
    pub fn new(name: impl Into<SharedString>, qty: u32, price: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            qty: Some(qty),
            price: Some(price.into()),
        }
    }
}

/// The text of the default packing slip (`PackageSlip`). [`Default`] is EasyUI's slip; set only what changes, as
/// `PackageSlip { title: "Hi, Sam.".into(), ..Default::default() }`.
#[derive(Clone, Debug)]
pub struct PackageSlip {
    /// The small label at the top-left.
    pub eyebrow: SharedString,
    /// The large line.
    pub title: SharedString,
    /// The line under the title.
    pub subtitle: SharedString,
    /// The top-right of the paper, as "№ 4821".
    pub reference: SharedString,
    /// The date on the right.
    pub date: SharedString,
    /// Who it is for.
    pub recipient: SharedString,
    /// Where it goes.
    pub address: SharedString,
    /// The list.
    pub items: Vec<PackageSlipItem>,
    /// The total at the bottom.
    pub total: SharedString,
    /// The round stamp at the bottom; empty hides it.
    pub stamp: SharedString,
}

impl Default for PackageSlip {
    fn default() -> Self {
        Self {
            eyebrow: "Packing slip".into(),
            title: "Thank you, Ana.".into(),
            subtitle: "Your order is packed and on its way.".into(),
            reference: "№ 4821".into(),
            date: "Oct 15, 2026".into(),
            recipient: "Ana Rivera".into(),
            address: "24 Linden Street, Lisbon".into(),
            items: vec![
                PackageSlipItem::new("Oak desk lamp", 1, "$89.00"),
                PackageSlipItem::new("Linen pouch", 2, "$36.00"),
                PackageSlipItem::new("Dotted notebook", 1, "$14.00"),
            ],
            total: "$139.00".into(),
            stamp: "Packed".into(),
        }
    }
}

/// The colors of a [`PackageBox`] (`PackageBoxColors`). [`Default`] is EasyUI's cardboard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PackageBoxColors {
    /// The cardboard (`box`): every face is shaded from it.
    pub box_color: Hsla,
    /// The packing tape.
    pub tape: Hsla,
    /// The paper.
    pub paper: Hsla,
    /// The paper's text.
    pub ink: Hsla,
    /// The stamp.
    pub accent: Hsla,
}

impl Default for PackageBoxColors {
    fn default() -> Self {
        Self {
            box_color: hex(0xb07b4a),
            tape: hex(0xd3c3aa),
            paper: hex(0xfbfaf6),
            ink: hex(0x1c1a17),
            accent: hex(0xc2552b),
        }
    }
}

type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// A cardboard box: a click splits its tape, folds its flaps open, and a packing slip rises out and turns to face
/// the viewer. Escape, a click on the box or the button under it closes it again.
///
/// ```no_run
/// use egpui::{PackageBox, PackageSlip};
/// # fn view() -> impl gpui::IntoElement {
/// PackageBox::new("order").slip(PackageSlip {
///     title: "Hi, Sam.".into(),
///     ..Default::default()
/// })
/// # }
/// ```
#[derive(IntoElement)]
pub struct PackageBox {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenHandler>,
    child: Option<AnyElement>,
    slip: PackageSlip,
    max_width: f32,
    colors: PackageBoxColors,
    label: bool,
    symbols: bool,
    tape: bool,
    hint: bool,
    open_label: SharedString,
    close_label: SharedString,
    reserve_space: bool,
}

impl PackageBox {
    /// A closed box with EasyUI's slip. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            child: None,
            slip: PackageSlip::default(),
            max_width: 460.,
            colors: PackageBoxColors::default(),
            label: true,
            symbols: true,
            tape: true,
            hint: true,
            open_label: "Click to open".into(),
            close_label: "Close".into(),
            reserve_space: false,
        }
    }

    /// Opens or closes the box from the parent (`open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the box starts open, when the parent does not set [`PackageBox::open`] (`defaultOpen`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Runs `handler` with whether the box should be open, each time it is clicked or Escape closes it
    /// (`onOpenChange`).
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// What is printed on the paper instead of the slip, in a box 240 × 340 px at full size (`children`).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    /// The text of the default slip (`slip`).
    pub fn slip(mut self, slip: PackageSlip) -> Self {
        self.slip = slip;
        self
    }

    /// The widest the scene grows, in px; it scales to fit narrower places (`maxWidth`).
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = max_width;
        self
    }

    /// The colors (`colors`).
    pub fn colors(mut self, colors: PackageBoxColors) -> Self {
        self.colors = colors;
        self
    }

    /// Whether the sticker on the left face is drawn (`label`, which is `false` to hide it).
    pub fn label(mut self, label: bool) -> Self {
        self.label = label;
        self
    }

    /// Whether the marks on the right face are drawn (`symbols`, which is `false` to hide them).
    pub fn symbols(mut self, symbols: bool) -> Self {
        self.symbols = symbols;
        self
    }

    /// Whether packing tape runs across the top (`tape`).
    pub fn tape(mut self, tape: bool) -> Self {
        self.tape = tape;
        self
    }

    /// Whether the button under the box is shown (`hint`).
    pub fn hint(mut self, hint: bool) -> Self {
        self.hint = hint;
        self
    }

    /// The button's text while the box is closed (`openLabel`).
    pub fn open_label(mut self, label: impl Into<SharedString>) -> Self {
        self.open_label = label.into();
        self
    }

    /// The button's text while the box is open (`closeLabel`).
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    /// Keeps the open box's height while it is closed, so the page does not move (`reserveSpace`).
    pub fn reserve_space(mut self, reserve: bool) -> Self {
        self.reserve_space = reserve;
        self
    }
}

/* -------------------------------- Design space ------------------------------- */

const S: f32 = 200.;
const H2: f32 = S / 2.;
const PAPER_W: f32 = 240.;
const PAPER_H: f32 = 340.;
const PAPER_S0: f32 = 0.54;
const TAPE_W: f32 = 46.;
const STAGE_W: f32 = 440.;
const H_CLOSED: f32 = 392.;
const H_OPEN: f32 = 650.;
const BOX_CENTER_FROM_BOTTOM: f32 = 197.;
const TILT: f32 = -30.;
const TURN: f32 = -45.;
const MAJOR_OPEN: f32 = -238.;
const MINOR_OPEN: f32 = -212.;
const FORWARD_DIST: f32 = 56.;
const OPEN_SECONDS: f32 = 2.4;
const CLOSE_SECONDS: f32 = 1.5;
const EASE_FLAP: Easing = Easing::CubicBezier(0.34, 1.1, 0.5, 1.);
const EASE_RISE: Easing = Easing::CubicBezier(0.22, 0.8, 0.2, 1.);
const EASE_SHOW: Easing = Easing::CubicBezier(0.3, 0.9, 0.3, 1.);
const SERIF: &str = "Georgia";

/// The scene direction that points at the camera, so the paper can step toward the viewer.
fn forward() -> V3 {
    Transform3::IDENTITY
        .rotate_y(-TURN)
        .rotate_x(-TILT)
        .apply(v3(0., 0., 1.))
}

/// Every part of the choreography, read from one value: 0 closed, 1 fully open.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Timeline {
    cut: f32,
    major_front: f32,
    major_back: f32,
    minor_right: f32,
    minor_left: f32,
    rise: f32,
    show: f32,
}

impl Timeline {
    fn at(t: f32) -> Self {
        let slice = |from: f32, to: f32| ((t - from) / (to - from)).clamp(0., 1.);
        let flap = |from: f32, to: f32, open: f32| -90. + (open + 90.) * EASE_FLAP.apply(slice(from, to));
        Self {
            cut: slice(0., 0.08),
            major_front: flap(0.08, 0.34, MAJOR_OPEN),
            major_back: flap(0.11, 0.37, MAJOR_OPEN),
            minor_right: flap(0.26, 0.5, MINOR_OPEN),
            minor_left: flap(0.29, 0.53, MINOR_OPEN),
            rise: EASE_RISE.apply(slice(0.46, 0.78)),
            show: EASE_SHOW.apply(slice(0.66, 1.)),
        }
    }

    /// How far the stage has grown toward its open height.
    fn grow(&self) -> f32 {
        0.65 * self.rise + 0.35 * self.show
    }

    /// How fully the paper faces the viewer, for showing what is printed on it.
    fn flat(&self) -> f32 {
        let x = ((self.show - 0.8) / 0.2).clamp(0., 1.);
        x * x * (3. - 2. * x)
    }
}

/// The camera and the scene's transform, for a stage whose top-left corner is at `origin`, scaled by `k`, lifted
/// `lift` and pressed to `tap` (design px, scale).
fn frame(origin: P2, k: f32, lift: f32, tap: f32) -> (Camera, Transform3) {
    // The hover layer moves and scales the perspective layer around the stage's middle; folding that and the
    // stage's scale into the world keeps the perspective as it is in design px.
    let big = k * tap;
    let camera = Camera {
        offset: (
            origin.0 + k * STAGE_W / 2. * (1. - tap),
            origin.1 + k * (H_OPEN / 2. * (1. - tap) + lift),
        ),
        origin: (STAGE_W / 2. * big, H_OPEN * 0.38 * big),
        distance: 2200. * big,
    };
    let scene = Transform3::IDENTITY
        .scale(big)
        .translate(STAGE_W / 2., H_OPEN - BOX_CENTER_FROM_BOTTOM, 0.)
        .rotate_x(TILT)
        .rotate_y(TURN)
        .translate(-H2, -H2, 0.);
    (camera, scene)
}

/// The paper as it rises (`r`) and then turns to face the viewer (`s`): `paperPose`.
fn paper_face(scene: Transform3, r: f32, s: f32) -> Face {
    let f = forward();
    let scale = PAPER_S0 + (1. - PAPER_S0) * s;
    let bottom = 96. - 208. * r - 14. * s;
    let cy = bottom - PAPER_H * scale / 2.;
    let d = FORWARD_DIST * s;
    let transform = scene
        .translate(H2, H2, 0.)
        .translate(f.x * d, cy + f.y * d, f.z * d)
        .rotate_y(-TURN * s)
        .rotate_x(-TILT * s)
        .scale(scale)
        .translate(-PAPER_W / 2., -PAPER_H / 2., 0.);
    Face::new(transform, PAPER_W, PAPER_H).radius(3.)
}

/// The walls' transforms, each with its outside toward its own +z: floor, back, left, front, right.
fn walls(scene: Transform3) -> [Transform3; 5] {
    let wall = |turn: Transform3| scene.translate(H2, H2, 0.).then(turn).translate(-H2, -H2, 0.);
    [
        wall(Transform3::IDENTITY.rotate_x(-90.).translate(0., 0., H2)),
        wall(Transform3::IDENTITY.rotate_y(180.).translate(0., 0., H2)),
        wall(Transform3::IDENTITY.rotate_y(-90.).translate(0., 0., H2)),
        wall(Transform3::IDENTITY.translate(0., 0., H2)),
        wall(Transform3::IDENTITY.rotate_y(90.).translate(0., 0., H2)),
    ]
}

/// A wall's inside.
fn inner_of(transform: Transform3) -> Face {
    Face::new(
        transform.translate(H2, H2, 0.).rotate_y(180.).translate(-H2, -H2, 0.),
        S,
        S,
    )
    .radius(5.)
}

/// The flap on a wall's top edge, turned `angle` degrees about it: its underside and its top.
fn flap(wall: Transform3, angle: f32, minor: bool) -> (Face, Face) {
    let flap = wall
        .translate(0., if minor { 1.5 } else { 0. }, 0.)
        .translate(H2, 0., 0.)
        .rotate_x(angle)
        .translate(-H2, 0., 0.);
    let radii = [0., 0., 4., 4.];
    let top = flap
        .translate(H2, H2 / 2., 0.)
        .rotate_y(180.)
        .translate(-H2, -H2 / 2., 0.);
    (Face::new(flap, S, H2).radii(radii), Face::new(top, S, H2).radii(radii))
}

/// Where the box's faces and the paper were drawn, for the pointer.
#[derive(Default)]
struct Hits {
    faces: Vec<Vec<P2>>,
    paper: Vec<P2>,
}

struct PackageState {
    inner: bool,
    hovered: bool,
    pressed: bool,
    over_box: bool,
    hits: Rc<RefCell<Hits>>,
}

#[derive(Default)]
struct Listeners {
    _keys: Option<Subscription>,
    close: Rc<RefCell<Option<Toggle>>>,
}

fn update(state: &gpui::Entity<PackageState>, cx: &mut App, change: impl FnOnce(&mut PackageState)) {
    state.update(cx, |state, cx| {
        change(state);
        cx.notify();
    });
}

fn inside(polygon: &[P2], (x, y): P2) -> bool {
    let mut hit = false;
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
        if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            hit = !hit;
        }
    }
    hit
}

impl RenderOnce for PackageBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let default_open = self.default_open;
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| PackageState {
            inner: default_open,
            hovered: false,
            pressed: false,
            over_box: false,
            hits: Rc::default(),
        });
        let focus = keyed_focus(window, cx, key(&id, "focus"), true);
        let (inner, hovered, pressed, over_box, hits) = {
            let s = state.read(cx);
            (s.inner, s.hovered, s.pressed, s.over_box, s.hits.clone())
        };
        let is_open = self.open.unwrap_or(inner);

        let toggle: Toggle = {
            let (state, handler, controlled) = (state.clone(), self.on_open_change.clone(), self.open.is_some());
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let next = !is_open;
                if !controlled {
                    update(&state, cx, |s| s.inner = next);
                }
                if let Some(handler) = &handler {
                    handler(&next, window, cx);
                }
            })
        };

        // Escape anywhere in the window closes an open box.
        let listeners = window.use_keyed_state(key(&id, "listeners"), cx, |_, _| Listeners::default());
        if listeners.read(cx)._keys.is_none() {
            let (close, own_window) = (listeners.read(cx).close.clone(), window.window_handle());
            let subscription = cx.observe_keystrokes(move |event, window, cx| {
                if window.window_handle() != own_window || event.keystroke.key != "escape" {
                    return;
                }
                let close = close.borrow().clone();
                if let Some(close) = close {
                    close(window, cx);
                }
            });
            listeners.update(cx, |listeners, _| listeners._keys = Some(subscription));
        }
        *listeners.read(cx).close.borrow_mut() = is_open.then(|| toggle.clone());

        let (bounds, probe) = measure(window, cx, key(&id, "wrap"));
        let width = bounds.map_or(0., |b| f32::from(b.size.width));
        let k = if width > 0. { width / STAGE_W } else { 1. };

        let t = motion::animate_from(
            window,
            cx,
            key(&id, "t"),
            if default_open { 1. } else { 0. },
            if is_open { 1. } else { 0. },
            Tween::new(if is_open { OPEN_SECONDS } else { CLOSE_SECONDS }, Easing::Linear),
        );
        let timeline = Timeline::at(t);
        let spring = Spring::from_duration(0.35, 0.2);
        let lift = motion::animate(
            window,
            cx,
            key(&id, "lift"),
            if hovered && !is_open { -4. } else { 0. },
            spring,
        );
        let tap = motion::animate(window, cx, key(&id, "tap"), if pressed { 0.99 } else { 1. }, spring);
        let height = if self.reserve_space {
            H_OPEN
        } else {
            H_CLOSED + (H_OPEN - H_CLOSED) * timeline.grow()
        } * k;

        let look = Look {
            colors: self.colors,
            slip: (self.child.is_none()).then(|| self.slip.clone()),
            tape: self.tape,
            label: self.label,
            symbols: self.symbols,
            sans: cx.theme().font_sans.clone(),
            mono: cx.theme().font_mono.clone(),
        };

        // A child in place of the slip shows over the paper once it faces the viewer.
        let overlay = self.child.and_then(|child| {
            let (camera, scene) = frame((0., height - H_OPEN * k), k, lift, tap);
            let paper = paper_face(scene, timeline.rise, timeline.show);
            let scene3 = Scene3::new(camera);
            let flat = timeline.flat();
            if flat <= 0. || !scene3.faces_viewer(&paper) {
                return None;
            }
            let corners = scene3.project_on(&paper, &[(0., 0.), (PAPER_W, PAPER_H)]);
            let (x0, y0) = corners[0];
            let (x1, y1) = corners[1];
            Some(
                div()
                    .absolute()
                    .left(px(x0))
                    .top(px(y0))
                    .w(px(x1 - x0))
                    .h(px(y1 - y0))
                    .rounded(px(3. * (x1 - x0) / PAPER_W))
                    .overflow_hidden()
                    .opacity(flat)
                    .text_color(self.colors.ink)
                    .child(child),
            )
        });

        let paint_hits = hits.clone();
        let stage = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                let origin = (
                    f32::from(bounds.origin.x),
                    f32::from(bounds.origin.y) + height - H_OPEN * k,
                );
                let (camera, scene) = frame(origin, k, lift, tap);
                let drawn = paint_box(window, cx, camera, scene, &timeline, &look);
                *paint_hits.borrow_mut() = drawn;
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let (move_state, leave_state, down_state, up_state, out_state) = (
            state.clone(),
            state.clone(),
            state.clone(),
            state.clone(),
            state.clone(),
        );
        let (move_hits, down_hits, click_hits) = (hits.clone(), hits.clone(), hits);
        let pointer = move |hits: &Rc<RefCell<Hits>>, position: gpui::Point<gpui::Pixels>| {
            let at = (f32::from(position.x), f32::from(position.y));
            let hits = hits.borrow();
            let on_paper = is_open && inside(&hits.paper, at);
            let on_box = hits.faces.iter().any(|face| inside(face, at));
            (on_box, on_paper)
        };
        let click_toggle = toggle.clone();
        let mut scene_area = div()
            .id(key(&id, "stage"))
            .relative()
            .w_full()
            .h(px(height))
            .child(stage)
            .children(overlay)
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                let (on_box, on_paper) = pointer(&move_hits, event.position);
                let (hovered, over) = (on_box || on_paper, on_box && !on_paper);
                let s = move_state.read(cx);
                if s.hovered != hovered || s.over_box != over {
                    update(&move_state, cx, |s| {
                        s.hovered = hovered;
                        s.over_box = over;
                    });
                }
            })
            .on_hover(move |hovered, _, cx| {
                if !hovered {
                    update(&leave_state, cx, |s| {
                        s.hovered = false;
                        s.over_box = false;
                    });
                }
            })
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let (on_box, on_paper) = pointer(&down_hits, event.position);
                if on_box || on_paper {
                    update(&down_state, cx, |s| s.pressed = true);
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                if up_state.read(cx).pressed {
                    update(&up_state, cx, |s| s.pressed = false);
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                if out_state.read(cx).pressed {
                    update(&out_state, cx, |s| s.pressed = false);
                }
            })
            .on_click(move |event, window, cx| {
                let (on_box, on_paper) = pointer(&click_hits, event.position());
                if on_box && !on_paper {
                    click_toggle(window, cx);
                }
            });
        if over_box {
            scene_area = scene_area.cursor_pointer();
        }

        // The `<button>` under the box. With `hint` off it is `sr-only`: unseen, and still a tab stop.
        let ring = is_focus_visible(&focus, window, cx);
        let indicator = cx.theme().indicator_active;
        let (hint_hovered, hint_hover) = flag(window, cx, key(&id, "hint-hover"));
        // `transition-[color,background-color,transform] duration-150`
        let light = motion::animate(
            window,
            cx,
            key(&id, "hint-light"),
            if hint_hovered { 1. } else { 0. },
            Tween::TAILWIND,
        );
        let button = div()
            .id(key(&id, "hint"))
            .track_focus(&focus)
            .relative()
            .on_click(move |_, window, cx| toggle(window, cx));
        let button = if self.hint {
            let radius = px(18.);
            button
                .flex()
                .items_center()
                .h_9()
                .px_4()
                .rounded(radius)
                .bg(hexa(0x000000, 0.04 * light))
                .text_size(px(12.5))
                .line_height(relative(1.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(motion::mix_css(hex(0x737373), hex(0x262626), light))
                .cursor_pointer()
                .on_hover(move |hovered, _, cx| hint_hover.set(*hovered, cx))
                .active(|s| s.text_size(px(12.5 * 0.97)))
                .child(if is_open { self.close_label } else { self.open_label })
                // `focus-visible:ring-2 focus-visible:ring-neutral-400`, and the page's outline, which `outline-none`
                // does not take away.
                .when(ring, |button| {
                    button
                        .child(outline(radius, 2., 0., hex(0xa1a1a1)))
                        .child(focus_visible(radius, indicator))
                })
        } else {
            button.absolute().size(px(1.)).overflow_hidden().opacity(0.)
        };
        let hint = div().mt_1().flex().justify_center().child(button);

        div()
            .id(id)
            .mx_auto()
            .w_full()
            .max_w(px(self.max_width))
            .overflow_hidden()
            .child(
                div()
                    .relative()
                    .w_full()
                    .opacity(if width > 0. { 1. } else { 0. })
                    .child(probe)
                    .child(scene_area),
            )
            .child(hint)
    }
}

/* ---------------------------------- Drawing ---------------------------------- */

/// What the drawing needs besides the timeline.
struct Look {
    colors: PackageBoxColors,
    /// The slip to print, or `None` when a child replaces it.
    slip: Option<PackageSlip>,
    tape: bool,
    label: bool,
    symbols: bool,
    sans: SharedString,
    mono: SharedString,
}

/// `color-mix(in srgb, a, b pct%)`
fn mix(a: Hsla, b: Hsla, pct: f32) -> Hsla {
    motion::mix_css(a, b, pct / 100.)
}

fn with_alpha(color: Hsla, alpha: f32) -> Hsla {
    Hsla {
        a: color.a * alpha,
        ..color
    }
}

/// Which edge of a face an `inset` shadow darkens or lights.
#[derive(Clone, Copy)]
enum Edge {
    Left,
    Right,
    Top,
}

/// An `inset` shadow along one edge whose blur reaches `length` in: half of `color` at the edge, fading inward.
fn edge_shade(w: f32, h: f32, edge: Edge, length: f32, color: Hsla) -> Vec<(Vec<P2>, Hsla)> {
    let outline = rounded_rect(0., 0., w, h, [5.; 4]);
    let bands = 6;
    (0..bands)
        .filter_map(|i| {
            let (d0, d1) = (length * i as f32 / bands as f32, length * (i + 1) as f32 / bands as f32);
            let fade = 1. - (d0 + d1) / 2. / length;
            let band = match edge {
                Edge::Left => rounded_rect(d0, 0., d1 - d0, h, [0.; 4]),
                Edge::Right => rounded_rect(w - d1, 0., d1 - d0, h, [0.; 4]),
                Edge::Top => rounded_rect(0., d0, w, d1 - d0, [0.; 4]),
            };
            let clipped = clip_convex(&band, &outline);
            (clipped.len() >= 3).then(|| (clipped, with_alpha(color, 0.5 * fade * fade)))
        })
        .collect()
}

/// Paints the box, the flaps, the tape, the marks and the paper; returns where the box's faces and the paper were
/// drawn.
fn paint_box(
    window: &mut Window,
    cx: &mut App,
    camera: Camera,
    scene: Transform3,
    timeline: &Timeline,
    look: &Look,
) -> Hits {
    let c = look.colors;
    let (white, black) = (hex(0xffffff), hex(0x000000));
    let face_left = [(0., mix(c.box_color, white, 6.)), (1., mix(c.box_color, black, 7.))];
    let face_right = [(0., mix(c.box_color, black, 26.)), (1., mix(c.box_color, black, 36.))];
    let face_top = [(0., mix(c.box_color, white, 14.)), (1., mix(c.box_color, white, 3.))];
    let face_inside = [(0., mix(c.box_color, black, 42.)), (1., mix(c.box_color, black, 72.))];
    let face_under = [(0., mix(c.box_color, black, 36.)), (1., mix(c.box_color, black, 50.))];
    let floor = mix(c.box_color, black, 80.);
    let tape_stops = [
        (0., mix(c.tape, white, 18.)),
        (0.55, c.tape),
        (1., mix(c.tape, black, 8.)),
    ];

    let mut scene3 = Scene3::new(camera);
    let mut hits = Hits::default();

    // A face filled with a gradient; returns its group if it shows its front.
    let add_face = |scene3: &mut Scene3, hits: &mut Hits, face: &Face, angle: f32, stops: &[(f32, Hsla)], hit: bool| {
        let group = scene3.group(face, false)?;
        let middle: Hsla = gradient_at(stops, 0.5, Mix::Premultiplied).into();
        let outline = rounded_rect(0., 0., face.w, face.h, face.radii);
        scene3.decal_local(group, face, &outline, middle);
        for (strip, color) in gradient_strips(face.w, face.h, face.radii, angle, stops, 10) {
            scene3.decal_local(group, face, &strip, color);
        }
        if hit {
            hits.faces.push(scene3.outline(face));
        }
        Some(group)
    };

    // The soft ground shadow on the floor's plane: `radial-gradient(closest-side, rgba(45,28,10,0.34),
    // rgba(45,28,10,0.14) 58%, transparent 100%)` over a 340px square.
    let ground = Face::new(
        scene
            .translate(H2, H2, 0.)
            .rotate_x(90.)
            .translate(0., 0., -H2 - 3.)
            .translate(-170., -170., 0.),
        340.,
        340.,
    );
    if let Some(group) = scene3.group(&ground, true) {
        let stops = [
            (0., hexa(0x2d1c0a, 0.34)),
            (0.58, hexa(0x2d1c0a, 0.14)),
            (1., hexa(0x000000, 0.)),
        ];
        let shadow = Radial {
            center: (170., 170.),
            rx: 170.,
            ry: 170.,
            rotation: 0.,
            stops: &stops,
        };
        let square = rounded_rect(0., 0., 340., 340., [0.; 4]);
        scene3.radial_local(group, &ground, &shadow, &square, &[], 32);
    }

    let [floor_t, back_t, left_t, front_t, right_t] = walls(scene);

    // The floor, both sides one color.
    for face in [Face::new(floor_t, S, S).radius(5.), inner_of(floor_t)] {
        add_face(&mut scene3, &mut hits, &face, 180., &[(0., floor), (1., floor)], true);
    }
    // The walls' insides.
    for transform in [back_t, left_t, front_t, right_t] {
        add_face(&mut scene3, &mut hits, &inner_of(transform), 180., &face_inside, true);
    }

    // The walls' outsides, with what is on them.
    let tape_tail = |scene3: &mut Scene3, group: usize, face: &Face| {
        let (x, w, h) = (H2 - TAPE_W / 2., TAPE_W, S * 0.3);
        let radii = [0., 0., 2., 2.];
        for (strip, color) in gradient_strips(w, h, radii, 180., &tape_stops, 6) {
            let moved: Vec<P2> = strip.iter().map(|&(px, py)| (px + x, py)).collect();
            scene3.decal_local(group, face, &moved, color);
        }
        let mut ring = rounded_rect(x - 0.25, -0.25, w + 0.5, h + 0.5, [0., 0., 2.25, 2.25]);
        ring.push(ring[0]);
        scene3.line_local(group, face, &ring, 0.5, hexa(0x503214, 0.18), false);
        let cut = rounded_rect(H2, 0., 1., h, [0.; 4]);
        scene3.decal_local(group, face, &cut, hexa(0x46280f, 0.5 * timeline.cut));
    };
    let front = Face::new(front_t, S, S).radius(5.);
    if let Some(group) = add_face(&mut scene3, &mut hits, &front, 165., &face_left, true) {
        for (band, color) in edge_shade(S, S, Edge::Right, 20., hexa(0x3c1e05, 0.3))
            .into_iter()
            .chain(edge_shade(S, S, Edge::Top, 14., hexa(0xffffff, 0.2)))
        {
            scene3.decal_local(group, &front, &band, color);
        }
        if look.label {
            paint_sticker(&mut scene3, group, &front);
        }
    }
    let right = Face::new(right_t, S, S).radius(5.);
    if let Some(group) = add_face(&mut scene3, &mut hits, &right, 165., &face_right, true) {
        for (band, color) in edge_shade(S, S, Edge::Left, 20., hexa(0x1e0f00, 0.35))
            .into_iter()
            .chain(edge_shade(S, S, Edge::Top, 14., hexa(0xffffff, 0.1)))
        {
            scene3.decal_local(group, &right, &band, color);
        }
        if look.tape {
            tape_tail(&mut scene3, group, &right);
        }
        if look.symbols {
            paint_symbols(&mut scene3, group, &right, c.box_color);
        }
    }
    let left = Face::new(left_t, S, S).radius(5.);
    if let Some(group) = add_face(&mut scene3, &mut hits, &left, 165., &face_right, true)
        && look.tape
    {
        tape_tail(&mut scene3, group, &left);
    }
    add_face(
        &mut scene3,
        &mut hits,
        &Face::new(back_t, S, S).radius(5.),
        165.,
        &face_left,
        true,
    );

    // The flaps: their underside, and their top with half of the tape.
    let tape_h = TAPE_W / 2. - 0.9 * timeline.cut;
    for (wall_t, angle, minor) in [
        (back_t, timeline.major_back, false),
        (left_t, timeline.minor_left, true),
        (front_t, timeline.major_front, false),
        (right_t, timeline.minor_right, true),
    ] {
        let (under, top) = flap(wall_t, angle, minor);
        let radii = top.radii;
        add_face(&mut scene3, &mut hits, &under, 180., &face_under, true);
        if let Some(group) = add_face(&mut scene3, &mut hits, &top, 135., &face_top, true) {
            let line = clip_convex(
                &rounded_rect(0., H2 - 1., S, 1., [0.; 4]),
                &rounded_rect(0., 0., S, H2, radii),
            );
            scene3.decal_local(group, &top, &line, hexa(0x3c1e05, 0.28));
            if look.tape && !minor {
                for (strip, color) in gradient_strips(S, tape_h, [0.; 4], 180., &tape_stops, 5) {
                    let moved: Vec<P2> = strip.iter().map(|&(x, y)| (x, y + H2 - tape_h)).collect();
                    scene3.decal_local(group, &top, &moved, color);
                }
                let mut ring = rounded_rect(-0.25, H2 - tape_h - 0.25, S + 0.5, tape_h + 0.5, [0.; 4]);
                ring.push(ring[0]);
                scene3.line_local(group, &top, &ring, 0.5, hexa(0x503214, 0.18), false);
            }
        }
    }

    // The paper.
    let paper = paper_face(scene, timeline.rise, timeline.show);
    if let Some(group) = scene3.group(&paper, false) {
        paint_paper(window, cx, &mut scene3, group, &paper, timeline.flat(), look);
        hits.paper = scene3.outline(&paper);
    }

    scene3.paint_ordered(window, cx);
    hits
}

/// The shipping sticker (`Sticker`) on the left face, at 58%, 20%, 33% × 38%.
fn paint_sticker(scene3: &mut Scene3, group: usize, face: &Face) {
    let (x, y, w, h) = (116., 40., 66., 76.);
    let rect = |scene3: &mut Scene3, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Hsla| {
        scene3.decal_local(group, face, &rounded_rect(x, y, w, h, [radius; 4]), color);
    };
    // `0 1px 2px rgba(40,20,5,0.35)`
    for grow in [1., 0.5, 0.] {
        rect(
            scene3,
            x - grow,
            y + 1. - grow,
            w + 2. * grow,
            h + 2. * grow,
            2. + grow,
            hexa(0x281405, 0.13),
        );
    }
    rect(scene3, x, y, w, h, 2., hex(0xf6f4ef));
    // `p-[5%]`: percentages of the width.
    let pad = w * 0.05;
    let (cx0, cy0, cw, ch) = (x + pad, y + pad, w - 2. * pad, h - 2. * pad);
    rect(scene3, cx0, cy0, cw * 0.7, ch * 0.08, 1., hexa(0x404040, 0.8));
    let row_y = cy0 + ch * 0.08 + cw * 0.07;
    let row_h = ch * 0.52;
    let bars_w = cw * 0.46;
    let gap = cw * 0.08;
    let mut period = 0.;
    while period < bars_w {
        for (from, to) in [(0., 1.), (2., 4.)] {
            let (a, b) = (period + from, (period + to).min(bars_w));
            if b > a {
                rect(scene3, cx0 + a, row_y, b - a, row_h, 0., hex(0x26231f));
            }
        }
        period += 5.;
    }
    let col_x = cx0 + bars_w + gap;
    let col_w = cw - bars_w - gap;
    let col_pad = cw * 0.03;
    let line_h = (row_h - 2. * col_pad) * 0.1;
    let step = (row_h - 2. * col_pad - line_h) / 3.;
    for (i, share) in [1., 0.8, 1., 0.6].into_iter().enumerate() {
        rect(
            scene3,
            col_x,
            row_y + col_pad + step * i as f32,
            col_w * share,
            line_h,
            1.,
            hexa(0xa1a1a1, 0.8),
        );
    }
    rect(
        scene3,
        cx0,
        row_y + row_h + cw * 0.06,
        cw,
        ch * 0.14,
        1.,
        hexa(0xd4d4d4, 0.9),
    );
}

/// The handling marks (`Symbols`) on the right face, at 36%, 58%, 58% × 32%: `viewBox="0 0 100 64"`, drawn at
/// its own size in the middle.
fn paint_symbols(scene3: &mut Scene3, group: usize, face: &Face, box_color: Hsla) {
    let (ox, oy) = (72. + 8., 116.);
    let at = |points: &[P2]| points.iter().map(|&(x, y)| (ox + x, oy + y)).collect::<Vec<_>>();
    let ink = with_alpha(mix(box_color, hex(0x24130a), 72.), 0.85);
    let crack = with_alpha(mix(box_color, hex(0x000000), 26.), 0.85);
    let mut glass = vec![(8., 6.), (46., 6.)];
    glass.extend(cubic((46., 6.), (46., 21.), (38., 29.), (27., 29.), 10));
    glass.extend(cubic((27., 29.), (16., 29.), (8., 21.), (8., 6.), 10));
    scene3.decal_local(group, face, &at(&glass), ink);
    scene3.line_local(
        group,
        face,
        &at(&[(17., 6.), (22., 14.), (16., 19.), (22., 25.)]),
        2.2,
        crack,
        true,
    );
    scene3.line_local(group, face, &at(&[(27., 29.), (27., 51.)]), 3., ink, true);
    scene3.line_local(group, face, &at(&[(15., 53.), (39., 53.)]), 3., ink, true);
    for x in [66., 84.] {
        scene3.decal_local(group, face, &at(&rounded_rect(x, 22., 5., 28., [1.; 4])), ink);
        let tip = x + 2.5;
        scene3.decal_local(group, face, &at(&[(tip, 8.), (tip + 8., 23.), (tip - 8., 23.)]), ink);
    }
    scene3.line_local(group, face, &at(&[(62., 56.), (98., 56.)]), 2.6, ink, true);
}

/// A piece of the slip in the paper's coordinates.
enum Mark {
    /// A line of text, with its start (or end, or middle) and the middle of its height at the point, and its
    /// `tracking` if it has one.
    Text(Text, P2, Option<Lettering>),
    /// A line of text centred on the point and turned some degrees clockwise.
    Turned(Text, P2, Lettering, f32),
    /// A rectangle: rules.
    Rect([f32; 4], Hsla),
    /// A line through points, `width` wide.
    Line(Vec<P2>, f32, Hsla),
}

/// Lays out the slip (`Slip`) as EasyUI's flex column does, in the paper's 240 × 340 coordinates.
fn slip_marks(window: &mut Window, slip: &PackageSlip, look: &Look) -> Vec<Mark> {
    let ink = look.colors.ink;
    let soft = with_alpha(ink, 0.52);
    let rule = with_alpha(ink, 0.14);
    let text =
        |text: SharedString, family: &SharedString, weight: FontWeight, size: f32, color: Hsla, align: Align| Text {
            text,
            family: family.clone(),
            weight,
            size,
            color,
            align,
        };
    let sans = &look.sans;
    let serif: SharedString = SERIF.into();
    let (left, right, inner_w) = (24., 216., 192.);
    let mut marks = Vec::new();
    let put = |marks: &mut Vec<Mark>, window: &mut Window, t: Text, at: P2, max: f32| {
        marks.push(Mark::Text(truncate(window, t, max), at, None));
    };
    // `tracking-[0.18em]`.
    let tracked = Lettering {
        spacing: 0.18,
        line_height: 1.5,
    };
    let put_lettered = |marks: &mut Vec<Mark>, window: &mut Window, t: Text, at: P2, max: f32, lettering| {
        marks.push(Mark::Text(
            truncate_lettered(window, t, lettering, max),
            at,
            Some(lettering),
        ));
    };
    let put_tracked = |marks: &mut Vec<Mark>, window: &mut Window, t: Text, at: P2, max: f32| {
        put_lettered(marks, window, t, at, max, tracked)
    };
    // `tracking-[-0.02em]` on the serif title and total.
    let tight = |line_height| Lettering {
        spacing: -0.02,
        line_height,
    };
    let upper = |s: &SharedString| SharedString::from(s.to_uppercase());

    // The header row and the title.
    let reference = text(
        slip.reference.clone(),
        &look.mono,
        FontWeight::MEDIUM,
        8.5,
        soft,
        Align::End,
    );
    let reference_w = text_width(window, &reference);
    put(&mut marks, window, reference, (right, 30.375), inner_w);
    let eyebrow = text(upper(&slip.eyebrow), sans, FontWeight::MEDIUM, 8.5, soft, Align::Start);
    put_tracked(&mut marks, window, eyebrow, (left, 30.375), inner_w - reference_w - 8.);
    let title = text(slip.title.clone(), &serif, FontWeight::SEMIBOLD, 22., ink, Align::Start);
    put_lettered(
        &mut marks,
        window,
        title,
        (left, 52.75 + 23.76 / 2.),
        inner_w,
        tight(1.08),
    );
    let subtitle = text(
        slip.subtitle.clone(),
        sans,
        FontWeight::NORMAL,
        10.5,
        soft,
        Align::Start,
    );
    put(&mut marks, window, subtitle, (left, 82.51 + 14.4375 / 2.), inner_w);
    marks.push(Mark::Rect([left, 108.95, inner_w, 1.], rule));

    // Ship to and the date, in `grid-cols-[1fr_auto] gap-x-4`.
    let (date_label, date) = (
        text("Date".into(), sans, FontWeight::NORMAL, 10., soft, Align::End),
        text(slip.date.clone(), sans, FontWeight::MEDIUM, 10., ink, Align::End),
    );
    let date_w = text_width(window, &date_label).max(text_width(window, &date));
    let ship_w = inner_w - 16. - date_w;
    let rows = [121.95 + 13.75 / 2., 137.7 + 13.75 / 2., 151.45 + 13.75 / 2.];
    put(&mut marks, window, date_label, (right, rows[0]), date_w);
    put(&mut marks, window, date, (right, rows[1]), date_w);
    for (row, (value, color, weight)) in [
        ("Ship to".into(), soft, FontWeight::NORMAL),
        (slip.recipient.clone(), ink, FontWeight::MEDIUM),
        (slip.address.clone(), soft, FontWeight::NORMAL),
    ]
    .into_iter()
    .enumerate()
    {
        put(
            &mut marks,
            window,
            text(value, sans, weight, 10., color, Align::Start),
            (left, rows[row]),
            ship_w,
        );
    }
    marks.push(Mark::Rect([left, 177.2, inner_w, 1.], rule));

    // The list, `space-y-1.5`.
    let mut y = 190.2;
    for (i, item) in slip.items.iter().enumerate() {
        if i > 0 {
            y += 6.;
        }
        let middle = y + 15.75 / 2.;
        let mut price_w = 0.;
        if let Some(price) = &item.price {
            let price = text(price.clone(), sans, FontWeight::NORMAL, 10.5, ink, Align::End);
            price_w = text_width(window, &price) + 12.;
            marks.push(Mark::Text(price, (right, middle), None));
        }
        let name = match item.qty {
            Some(qty) if qty > 1 => format!("{qty}× {}", item.name).into(),
            _ => item.name.clone(),
        };
        put(
            &mut marks,
            window,
            text(name, sans, FontWeight::NORMAL, 10.5, ink, Align::Start),
            (left, middle),
            inner_w - price_w,
        );
        y += 15.75;
    }

    // The total, `mt-3 border-t pt-2.5`, its label and number on one baseline.
    marks.push(Mark::Rect([left, y + 12., inner_w, 1.], rule));
    let row = y + 23.;
    let total = text(slip.total.clone(), &serif, FontWeight::NORMAL, 18., ink, Align::End);
    let total_w = lettered_width(window, &total, tight(1.));
    marks.push(Mark::Text(total, (right, row + 9.), Some(tight(1.))));
    let label = text("TOTAL".into(), sans, FontWeight::MEDIUM, 8.5, soft, Align::Start);
    put_tracked(&mut marks, window, label, (left, row + 12.33), inner_w - total_w - 8.);

    // `mt-auto`: the signature and the stamp at the bottom, or just under the total when the paper is full.
    let bottom = (row + 18.7).max(PAPER_H - 20. - 46.);
    let scale = 24. / 26.;
    let (sx, sy) = (left + (68. - 70. * scale) / 2., bottom + 46. - 24.);
    let mut signature = vec![(2., 20.)];
    let mut from = (2., 20.);
    for (c1, c2, to) in [
        ((9., 6.), (14., 3.), (16., 12.)),
        ((18., 21.), (11., 25.), (16., 23.)),
        ((21., 21.), (25., 6.), (30., 10.)),
        ((35., 14.), (27., 21.), (32., 19.)),
        ((37., 17.), (41., 10.), (46., 12.)),
        ((51., 14.), (52., 18.), (57., 14.)),
    ] {
        signature.extend(cubic(from, c1, c2, to, 8));
        from = to;
    }
    let signature = signature
        .into_iter()
        .map(|(x, y)| (sx + x * scale, sy + y * scale))
        .collect();
    marks.push(Mark::Line(signature, 1.2 * scale, with_alpha(ink, 0.7)));
    if !slip.stamp.is_empty() {
        // `mix-blend-mode: multiply` over the paper, at 85%.
        let (accent, paper) = (
            gpui::Rgba::from(look.colors.accent),
            gpui::Rgba::from(look.colors.paper),
        );
        let multiplied = gpui::Rgba {
            r: accent.r * paper.r,
            g: accent.g * paper.g,
            b: accent.b * paper.b,
            a: 1.,
        };
        let stamp = motion::mix_css(look.colors.paper, Hsla::from(multiplied), 0.85);
        let center = (right - 23., bottom + 23.);
        let mut ring = ellipse(center, 22.25, 22.25, 0., 40);
        ring.push(ring[0]);
        marks.push(Mark::Line(ring, 1.5, stamp));
        let word = text(
            upper(&slip.stamp),
            sans,
            FontWeight::SEMIBOLD,
            7.5,
            stamp,
            Align::Center,
        );
        // `-rotate-[10deg]` and `tracking-[0.16em]`.
        let lettering = Lettering {
            spacing: 0.16,
            line_height: 1.5,
        };
        let word = truncate_lettered(window, word, lettering, 40.);
        marks.push(Mark::Turned(word, center, lettering, -10.));
    }
    marks
}

/// The paper: its shadows, its color with a light and two folds, and the slip.
fn paint_paper(window: &mut Window, cx: &App, scene3: &mut Scene3, group: usize, face: &Face, flat: f32, look: &Look) {
    let paper_shape = |grow: f32, dy: f32| {
        rounded_rect(
            -grow,
            -grow + dy,
            PAPER_W + 2. * grow,
            PAPER_H + 2. * grow,
            [(3. + grow).max(0.); 4],
        )
    };
    // `0 2px 6px rgba(40,25,10,0.12)`, `0 14px 28px -10px rgba(40,25,10,0.35)`, `0 1px 0 rgba(0,0,0,0.05)`,
    // the last on top.
    for (dy, blur, spread, color) in [
        (2., 6., 0., hexa(0x28190a, 0.12)),
        (14., 28., -10., hexa(0x28190a, 0.35)),
    ] {
        for (grow, alpha) in shadow_layers(blur, spread, color.a) {
            scene3.decal_local(group, face, &paper_shape(grow, dy), Hsla { a: alpha, ..color });
        }
    }
    scene3.decal_local(group, face, &paper_shape(0., 1.), hexa(0x000000, 0.05));

    let outline = paper_shape(0., 0.);
    scene3.decal_local(group, face, &outline, look.colors.paper);
    // `radial-gradient(120% 80% at 20% 0%, rgba(255,255,255,0.7), transparent 60%)`.
    let stops = [(0., hexa(0xffffff, 0.7)), (0.6, hexa(0x000000, 0.))];
    let light = Radial {
        center: (PAPER_W * 0.2, 0.),
        rx: PAPER_W * 1.2,
        ry: PAPER_H * 0.8,
        rotation: 0.,
        stops: &stops,
    };
    scene3.radial_local(group, face, &light, &outline, &[], 24);
    // The folds at a third and two thirds.
    for at in [0.333, 0.666] {
        let y = PAPER_H * at;
        for (from, to, alpha) in [(-1., -0.2, 0.012), (-0.2, 0.6, 0.035), (0.6, 2.4, 0.014)] {
            let band = clip_convex(&rounded_rect(0., y + from, PAPER_W, to - from, [0.; 4]), &outline);
            if band.len() >= 3 {
                scene3.decal_local(group, face, &band, hexa(0x000000, alpha));
            }
        }
    }

    let Some(slip) = &look.slip else { return };
    for mark in slip_marks(window, slip, look) {
        match mark {
            Mark::Rect([x, y, w, h], color) => {
                scene3.decal_local(group, face, &rounded_rect(x, y, w, h, [0.; 4]), color);
            }
            Mark::Line(points, width, color) => scene3.line_local(group, face, &points, width, color, true),
            Mark::Text(text, at, lettering) => {
                // While the paper is turned, its text is a bar of its length; the text itself shows as it flattens.
                if flat < 1. {
                    let width = match lettering {
                        Some(lettering) => lettered_width(window, &text, lettering),
                        None => text_width(window, &text),
                    };
                    let x = match text.align {
                        Align::Start => at.0,
                        Align::Center => at.0 - width / 2.,
                        Align::End => at.0 - width,
                    };
                    let bar = rounded_rect(x, at.1 - text.size * 0.3, width, text.size * 0.6, [text.size * 0.15; 4]);
                    scene3.decal_local(group, face, &bar, with_alpha(text.color, 0.45 * (1. - flat)));
                }
                if flat > 0. {
                    let color = with_alpha(text.color, flat);
                    scene3.lettered_text(group, face, at, Text { color, ..text }, lettering);
                }
            }
            Mark::Turned(text, at, lettering, turn) => {
                let width = lettered_width(window, &text, lettering);
                if flat < 1. {
                    let bar = rounded_rect(
                        at.0 - width / 2.,
                        at.1 - text.size * 0.3,
                        width,
                        text.size * 0.6,
                        [text.size * 0.15; 4],
                    );
                    scene3.decal_local(group, face, &bar, with_alpha(text.color, 0.45 * (1. - flat)));
                }
                if flat > 0. {
                    let color = with_alpha(text.color, flat);
                    let turned = text_picture(&Text { color, ..text }, lettering, width, turn, 4., cx);
                    if let Some((picture, (w, h))) = turned {
                        scene3.picture_local(group, face, (at.0 - w / 2., at.1 - h / 2., w, h), picture);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timeline_opens_in_order() {
        let closed = Timeline::at(0.);
        assert_eq!(
            (closed.major_front, closed.minor_left, closed.rise, closed.show),
            (-90., -90., 0., 0.)
        );
        // The front flap overshoots on its way, then rests open.
        let swinging = Timeline::at(0.28);
        assert!(swinging.major_front < MAJOR_OPEN, "{}", swinging.major_front);
        let open = Timeline::at(1.);
        assert!((open.major_front - MAJOR_OPEN).abs() < 1e-3);
        assert!((open.minor_left - MINOR_OPEN).abs() < 1e-3);
        assert_eq!((open.cut, open.rise, open.show, open.flat()), (1., 1., 1., 1.));
    }

    /// The order the faces are painted in at `t`: the names of those drawn, first to last.
    fn painted(t: f32) -> Vec<&'static str> {
        let (camera, scene) = frame((0., 0.), 1., 0., 1.);
        let timeline = Timeline::at(t);
        let [floor, back, left, front, right] = walls(scene);
        let mut faces = vec![
            ("floor", inner_of(floor)),
            ("back inside", inner_of(back)),
            ("left inside", inner_of(left)),
            ("front", Face::new(front, S, S).radius(5.)),
            ("right", Face::new(right, S, S).radius(5.)),
            ("paper", paper_face(scene, timeline.rise, timeline.show)),
        ];
        for (name, wall, angle, minor) in [
            ("back flap", back, timeline.major_back, false),
            ("left flap", left, timeline.minor_left, true),
            ("front flap", front, timeline.major_front, false),
            ("right flap", right, timeline.minor_right, true),
        ] {
            let (under, top) = flap(wall, angle, minor);
            faces.push((name, under));
            faces.push((name, top));
        }
        let mut scene3 = Scene3::new(camera);
        let mut names = Vec::new();
        for (name, face) in &faces {
            if let Some(group) = scene3.group(face, false) {
                let outline = rounded_rect(0., 0., face.w, face.h, face.radii);
                scene3.decal_local(group, face, &outline, hex(0));
                names.push(*name);
            }
        }
        scene3.order().into_iter().map(|i| names[i]).collect()
    }

    #[test]
    fn faces_are_painted_back_to_front() {
        let position = |order: &[&str], name: &str| order.iter().position(|n| *n == name).unwrap();
        // Closed: the minor flaps lie under the major ones; the paper is inside, behind the walls.
        let closed = painted(0.);
        for minor in ["left flap", "right flap"] {
            for major in ["back flap", "front flap"] {
                assert!(position(&closed, minor) < position(&closed, major), "{closed:?}");
            }
        }
        assert!(position(&closed, "paper") < position(&closed, "front"), "{closed:?}");
        // Open: the paper is in front of the inside, the far flaps and the walls.
        let open = painted(1.);
        for behind in [
            "floor",
            "back inside",
            "left inside",
            "back flap",
            "left flap",
            "front",
            "right",
        ] {
            assert!(position(&open, behind) < position(&open, "paper"), "{behind}: {open:?}");
        }
    }

    #[test]
    fn the_open_paper_faces_the_viewer() {
        let (camera, scene) = frame((0., 0.), 1., 0., 1.);
        let paper = paper_face(scene, 1., 1.);
        let scene3 = Scene3::new(camera);
        let c = scene3.project_on(&paper, &[(0., 0.), (PAPER_W, 0.), (PAPER_W, PAPER_H)]);
        // Square to the screen: the top edge level, the right edge upright.
        assert!((c[0].1 - c[1].1).abs() < 1e-2, "{c:?}");
        assert!((c[1].0 - c[2].0).abs() < 1e-2, "{c:?}");
        // Drawn a little larger than 240 px, as it stepped toward the camera.
        let width = c[1].0 - c[0].0;
        assert!(width > PAPER_W && width < PAPER_W * 1.15, "{width}");
    }
}
