// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! What the components of EasyUI's data group share (Data Table, Advanced Data Table, Schedule Planner and AI
//! Response): framer-motion's springs given by `duration` and `bounce`, icons drawn from SVG path data,
//! buttons that Tab reaches and the rings of their `focus` classes, colors laid over a ground, and a native
//! `<select>`.

use std::f32::consts::TAU;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, FillOptions, FillRule, FocusHandle, Hsla, IntoElement,
    KeyDownEvent, KeyUpEvent, KeyboardButton, KeyboardClickEvent, ParentElement, PathBuilder, PathStyle, Pixels,
    Refineable, RenderOnce, Rgba, SharedString, Stateful, StyleRefinement, Styled, Window, canvas, deferred, div,
    point, prelude::*, px, relative,
};

use crate::focus::keyed_focus;
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::{Easing, Spring, Transition, Tween};
use crate::pointer::Pointer;
use crate::svg_path::{self, P};
use crate::tailwind::{ShadowSize, TailwindShadow};
use crate::theme::{ActiveTheme, Theme};

/// The `EASE_OUT` of Data Table and AI Response: `[0.23, 1, 0.32, 1]`.
pub(crate) const EASE_OUT: Easing = Easing::CubicBezier(0.23, 1., 0.32, 1.);

/// The id `name` under `id`: the key of one of the values a component keeps.
pub(crate) fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Arc::new(id.clone()), name.into())
}

/// `color` laid over `ground`, as the browser composites a translucent background over what is under it.
pub(crate) fn over(ground: Hsla, color: Hsla) -> Hsla {
    let (g, c): (Rgba, Rgba) = (ground.into(), color.into());
    let a = c.a + g.a * (1. - c.a);
    if a <= 0. {
        return gpui::transparent_black();
    }
    let channel = |under: f32, top: f32| (top * c.a + under * g.a * (1. - c.a)) / a;
    Rgba {
        r: channel(g.r, c.r),
        g: channel(g.g, c.g),
        b: channel(g.b, c.b),
        a,
    }
    .into()
}

// ---------------------------------------------------------------------------------------------------------------
// SVG path data

fn distance(a: P, b: P) -> f32 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// Paints the polyline `points` (in window pixels) `width` wide with round ends and joins, as SVG's
/// `stroke-linecap="round" stroke-linejoin="round"` does. It is filled as one shape, so a translucent `color` is even
/// where the pieces overlap.
pub(crate) fn paint_round_stroke(window: &mut Window, points: &[P], closed: bool, width: f32, color: Hsla) {
    if points.len() < 2 || width <= 0. || color.a <= 0. {
        return;
    }
    let half = width / 2.;
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
        fill_rule: FillRule::NonZero,
    }));
    let mut add = |polygon: Vec<P>| {
        // Every piece wound the same way, so the nonzero rule fills their union once.
        let area: f32 = polygon
            .iter()
            .zip(polygon.iter().cycle().skip(1))
            .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
            .sum();
        let polygon: Vec<_> = if area < 0. {
            polygon.into_iter().rev().collect()
        } else {
            polygon
        };
        let points: Vec<_> = polygon.into_iter().map(|(x, y)| point(px(x), px(y))).collect();
        builder.add_polygon(&points, true);
    };
    let mut line = points.to_vec();
    if closed {
        line.push(points[0]);
    }
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = distance(a, b);
        if length <= 1e-4 {
            continue;
        }
        let (nx, ny) = (-(b.1 - a.1) / length * half, (b.0 - a.0) / length * half);
        add(vec![
            (a.0 + nx, a.1 + ny),
            (b.0 + nx, b.1 + ny),
            (b.0 - nx, b.1 - ny),
            (a.0 - nx, a.1 - ny),
        ]);
    }
    let segments = 16;
    for &(x, y) in &line {
        add((0..segments)
            .map(|i| {
                let angle = i as f32 / segments as f32 * TAU;
                (x + half * angle.cos(), y + half * angle.sin())
            })
            .collect());
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Fills `contours` (in window pixels) with `color`, nonzero.
pub(crate) fn paint_fill(window: &mut Window, contours: &[Vec<P>], color: Hsla) {
    if color.a <= 0. {
        return;
    }
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
        fill_rule: FillRule::NonZero,
    }));
    for contour in contours.iter().filter(|contour| contour.len() >= 3) {
        let points: Vec<_> = contour.iter().map(|&(x, y)| point(px(x), px(y))).collect();
        builder.add_polygon(&points, true);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

enum Layer {
    Stroke {
        data: SharedString,
        width: f32,
        color: Hsla,
        length: f32,
    },
    Fill {
        data: SharedString,
        color: Hsla,
    },
}

/// An inline `<svg>` of path data, as EasyUI draws its own icons: each path stroked (round ends and joins) or
/// filled, in a box of [`PathIcon::size`], the view box fitted and centered in it (`xMidYMid meet`).
#[derive(IntoElement)]
pub(crate) struct PathIcon {
    view: (f32, f32),
    size: (Pixels, Pixels),
    layers: Vec<Layer>,
    /// Radians clockwise about the view box's center.
    rotation: f32,
    /// The scale a pressed button shrinks the icon to (1 for none): see [`PathIcon::pressed`].
    pressed: f32,
}

impl PathIcon {
    /// An icon of view box `0 0 width height`, 16px square.
    pub(crate) fn new(width: f32, height: f32) -> Self {
        Self {
            view: (width, height),
            size: (px(16.), px(16.)),
            layers: Vec::new(),
            rotation: 0.,
            pressed: 1.,
        }
    }

    /// Draws the icon at `scale` of its size, as a browser draws an icon inside a button that `active:scale-[…]` shrinks:
    /// the icon is drawn at its own size and the result is scaled (an SVG GPUI draws at its size and then scales), where
    /// the paths drawn at the smaller size would have lines of another weight. Only an icon of one color without a
    /// partly drawn path is scaled so; any other is drawn at the smaller size.
    pub(crate) fn pressed(mut self, scale: f32) -> Self {
        self.pressed = scale;
        self
    }

    /// The icon as SVG data in the one color it is drawn in, when it is.
    fn svg_data(&self) -> Option<(String, Hsla)> {
        let color = match self.layers.first()? {
            Layer::Stroke { color, .. } | Layer::Fill { color, .. } => *color,
        };
        let mut paths = String::new();
        for layer in &self.layers {
            match layer {
                Layer::Stroke {
                    data,
                    width,
                    color: layer_color,
                    length,
                } if *layer_color == color && *length >= 1. => paths.push_str(&format!(
                    r##"<path d="{data}" fill="none" stroke="#000" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/>"##
                )),
                Layer::Fill {
                    data,
                    color: layer_color,
                } if *layer_color == color => paths.push_str(&format!(r##"<path d="{data}" fill="#000"/>"##)),
                _ => return None,
            }
        }
        let (width, height) = self.view;
        let degrees = self.rotation.to_degrees();
        Some((
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}"><g transform="rotate({degrees} {} {})">{paths}</g></svg>"#,
                width / 2.,
                height / 2.,
            ),
            color,
        ))
    }

    /// The width and the height of its box.
    pub(crate) fn size(mut self, size: Pixels) -> Self {
        self.size = (size, size);
        self
    }

    /// Strokes `data` `width` wide (in view box units) in `color`.
    pub(crate) fn stroke(self, data: impl Into<SharedString>, width: f32, color: Hsla) -> Self {
        self.stroke_part(data, width, color, 1.)
    }

    /// Strokes the first `length` (0 to 1) of `data`: framer-motion's `pathLength`.
    pub(crate) fn stroke_part(mut self, data: impl Into<SharedString>, width: f32, color: Hsla, length: f32) -> Self {
        self.layers.push(Layer::Stroke {
            data: data.into(),
            width,
            color,
            length,
        });
        self
    }

    /// Fills `data` in `color`.
    pub(crate) fn fill(mut self, data: impl Into<SharedString>, color: Hsla) -> Self {
        self.layers.push(Layer::Fill {
            data: data.into(),
            color,
        });
        self
    }

    /// Turns it half round (`rotate-180`).
    pub(crate) fn flip(self, flip: bool) -> Self {
        self.rotate(if flip { std::f32::consts::PI } else { 0. })
    }

    /// Turns it `radians` clockwise about its center (`rotate`).
    pub(crate) fn rotate(mut self, radians: f32) -> Self {
        self.rotation = radians;
        self
    }
}

impl RenderOnce for PathIcon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if self.pressed != 1.
            && let Some((data, color)) = self.svg_data()
        {
            let scale = self.pressed;
            return gpui::svg()
                .data(data.as_bytes())
                .w(self.size.0)
                .h(self.size.1)
                .flex_none()
                .text_color(color)
                .with_transformation(gpui::Transformation::scale(gpui::size(scale, scale)))
                .into_any_element();
        }
        let (view, size) = (self.view, self.size);
        let (sin, cos) = self.rotation.sin_cos();
        let layers = self.layers;
        canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, _, window, _| {
                let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let scale = (w / view.0).min(h / view.1);
                let (ox, oy) = (
                    f32::from(bounds.origin.x) + (w - view.0 * scale) / 2.,
                    f32::from(bounds.origin.y) + (h - view.1 * scale) / 2.,
                );
                let (cx, cy) = (view.0 / 2., view.1 / 2.);
                let map = |(x, y): P| {
                    let (dx, dy) = (x - cx, y - cy);
                    let (x, y) = (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
                    (ox + x * scale, oy + y * scale)
                };
                for layer in &layers {
                    match layer {
                        Layer::Stroke {
                            data,
                            width,
                            color,
                            length,
                        } => {
                            if *length <= 0. {
                                continue;
                            }
                            for contour in svg_path::contours(data) {
                                let points: Vec<P> = contour.points.iter().map(|&p| map(p)).collect();
                                let closed = contour.closed && *length >= 1.;
                                let points = svg_path::partial(&points, *length);
                                paint_round_stroke(window, &points, closed, width * scale, *color);
                            }
                        }
                        Layer::Fill { data, color } => {
                            let contours: Vec<Vec<P>> = svg_path::contours(data)
                                .into_iter()
                                .map(|contour| contour.points.iter().map(|&p| map(p)).collect())
                                .collect();
                            paint_fill(window, &contours, *color);
                        }
                    }
                }
            },
        )
        .flex_none()
        .w(size.0)
        .h(size.1)
        .into_any_element()
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Focus

/// Makes `element` a `<button>` that has `focus`: Tab reaches it while `focus` is a tab stop (the window's root moves
/// the focus), a press focuses it as in Chrome, and Enter and Space click it (GPUI's own click, on their key up) only
/// when the key went down on it ([`crate::focus::accepts_click`]).
pub(crate) fn tab_button(element: Stateful<Div>, focus: &FocusHandle) -> Stateful<Div> {
    let handle = focus.clone();
    element
        .track_focus(focus)
        .capture_key_up(move |event: &KeyUpEvent, window, cx| {
            // GPUI runs all of an element's click listeners for one key; stopping the click before them keeps a key
            // that went down on another element (a dialog closing onto its trigger) from clicking this one.
            let button = match event.keystroke.key.as_str() {
                "enter" => KeyboardButton::Enter,
                "space" => KeyboardButton::Space,
                _ => return,
            };
            let click = ClickEvent::Keyboard(KeyboardClickEvent {
                button,
                bounds: Bounds::default(),
            });
            if handle.is_focused(window) && !crate::focus::accepts_click(&handle, &click, cx) {
                window.prevent_default();
            }
        })
}

/// The ring color of EasyUI's `focus` classes: `ring-neutral-400/70`, `dark:ring-white/40`.
pub(crate) fn focus_ring_color(theme: &Theme) -> Hsla {
    if theme.is_dark() {
        gpui::white().opacity(0.4)
    } else {
        hex(crate::tailwind::NEUTRAL_400).opacity(0.7)
    }
}

/// What a button of radius `radius` shows while [`crate::focus::is_focus_visible`]: its `focus-visible:ring-2` in
/// `ring`, and the page's `:focus-visible` outline (2px of `indicator_active`, 2px out) in `page`, which its
/// `outline-none` does not take away. Put them last in a parent of the button's size.
pub(crate) fn focus_rings(radius: Pixels, ring: Hsla, page: Hsla) -> Vec<Div> {
    let mut rings = vec![crate::focus::outline(radius, 2., 0., ring)];
    if page.a > 0. {
        rings.push(crate::focus::focus_visible(radius, page));
    }
    rings
}

/// A `<button>` of `radius`: Tab reaches it while `enabled`, Enter and Space click it, it shows its focus rings,
/// and a press shrinks its ground to `press_scale` (`active:scale-[…]`, over 150ms; 1 for none). `ground` gives
/// the ground's color for the pointer over it. Returns it with that pointer; add its content and `on_click`.
pub(crate) fn button(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    enabled: bool,
    radius: Pixels,
    press_scale: f32,
    ground: impl FnOnce(Pointer) -> Hsla,
) -> (Stateful<Div>, Pointer) {
    let ring = focus_ring_color(cx.theme());
    ButtonLook {
        enabled,
        radius,
        press_scale,
        press: Tween::tailwind(0.15).into(),
        ring: Some(ring),
        outline: true,
        shadow: ShadowSize::None,
    }
    .build(window, cx, id, |pointer| Ground::from(ground(pointer)))
}

/// What a button's ground is: its background, the color of its 1px border if it has one, and of its 1px ring
/// (`ring-1`, outside it) if it has one.
#[derive(Clone, Copy)]
pub(crate) struct Ground {
    pub bg: Hsla,
    pub border: Option<Hsla>,
    pub ring: Option<Hsla>,
}

impl From<Hsla> for Ground {
    fn from(bg: Hsla) -> Self {
        Self {
            bg,
            border: None,
            ring: None,
        }
    }
}

/// The page's outline of an element with the `focus-visible:ring-2` `ring`: with one it has `outline-none` too.
fn outline_beside(ring: Option<Hsla>, cx: &App) -> Hsla {
    match ring {
        Some(_) => crate::focus::chart_outline(cx),
        None => cx.theme().indicator_active,
    }
}

/// How a `<button>` of the data group behaves and shows its focus.
#[derive(Clone, Copy)]
pub(crate) struct ButtonLook {
    /// Whether Tab reaches it and the pointer shows it can be pressed.
    pub enabled: bool,
    pub radius: Pixels,
    /// The scale its ground shrinks to while pressed (`active:scale-[…]`, `whileTap`); 1 for none.
    pub press_scale: f32,
    /// How the ground moves to that scale and back.
    pub press: Transition,
    /// Its `focus-visible:ring-2` color, if it has one.
    pub ring: Option<Hsla>,
    /// Whether it shows the page's `:focus-visible` outline (`focus-visible:outline-none` takes it away).
    pub outline: bool,
    /// The shadow of its ground.
    pub shadow: ShadowSize,
}

/// Which focus handle a [`ButtonLook`] button takes.
pub(crate) enum ButtonFocus {
    /// One of its own, kept by the button's id.
    Own,
    /// The caller's.
    Handle(FocusHandle),
    /// None.
    None,
}

impl ButtonLook {
    /// A button of `radius` without a ring of its own, which shrinks to `press_scale` on framer-motion's spring for
    /// `scale` when pressed (`whileTap={{ scale }}`).
    pub(crate) fn tap(radius: Pixels, press_scale: f32) -> Self {
        Self {
            enabled: true,
            radius,
            press_scale,
            press: Spring::FRAMER_TRANSFORM.into(),
            ring: None,
            outline: true,
            shadow: ShadowSize::None,
        }
    }

    /// The button `id`, with `ground` for the pointer over it. Returns it with that pointer; add its content and
    /// `on_click`.
    pub(crate) fn build(
        self,
        window: &mut Window,
        cx: &mut App,
        id: ElementId,
        ground: impl FnOnce(Pointer) -> Ground,
    ) -> (Stateful<Div>, Pointer) {
        let (button, pointer, _) = self.build_scaled(window, cx, id, ground);
        (button, pointer)
    }

    /// [`ButtonLook::build`], which also returns the scale its ground is at, for content that shrinks with it.
    pub(crate) fn build_scaled(
        self,
        window: &mut Window,
        cx: &mut App,
        id: ElementId,
        ground: impl FnOnce(Pointer) -> Ground,
    ) -> (Stateful<Div>, Pointer, f32) {
        self.build_focused(window, cx, id, ButtonFocus::Own, ground)
    }

    /// [`ButtonLook::build_scaled`] with the focus `focus` says: the button's own, a handle the caller gives (a tab stop
    /// while the button is enabled), or none (a press does not focus it, and Tab skips it).
    pub(crate) fn build_focused(
        self,
        window: &mut Window,
        cx: &mut App,
        id: ElementId,
        focus: ButtonFocus,
        ground: impl FnOnce(Pointer) -> Ground,
    ) -> (Stateful<Div>, Pointer, f32) {
        let state = Pointer::of(window, cx, &id);
        let pointer = state.clone();
        let focus = match focus {
            ButtonFocus::Own => Some(keyed_focus(window, cx, child_id(&id, "focus"), self.enabled)),
            ButtonFocus::Handle(handle) => Some(handle.tab_stop(self.enabled)),
            ButtonFocus::None => None,
        };
        let focused = self.enabled
            && focus
                .as_ref()
                .is_some_and(|focus| crate::focus::is_focus_visible(focus, window, cx));
        let scale = crate::motion::animate(
            window,
            cx,
            child_id(&id, "press"),
            if self.enabled && pointer.pressed {
                self.press_scale
            } else {
                1.
            },
            self.press,
        );
        let page_outline = outline_beside(self.ring, cx);
        let Ground { bg, border, ring } = ground(pointer.clone());
        let radius = self.radius;
        let element = div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .when(self.enabled, |element| element.cursor_pointer())
            .child(
                crate::pressable::scaled(scale)
                    .rounded(radius * scale)
                    .bg(bg)
                    .when_some(border, |ground, border| ground.border_1().border_color(border))
                    .map(|ground| {
                        let shadows = self.shadow.shadows();
                        if shadows.is_empty() {
                            ground
                        } else {
                            ground.shadow(shadows)
                        }
                    })
                    // A spread `box-shadow` would also paint GPUI's translucent ground under the button, so the
                    // `ring-1` is drawn as a line around it.
                    .when_some(ring, |ground, ring| {
                        let width = if border.is_some() { 1. } else { 0. };
                        ground.child(crate::focus::outline_with_border(radius * scale, width, 1., 0., ring))
                    }),
            )
            .when(focused, |element| {
                element
                    .children(self.ring.map(|ring| crate::focus::outline(radius, 2., 0., ring)))
                    .when(self.outline, |element| {
                        element.child(crate::focus::focus_visible(radius, page_outline))
                    })
            });
        let element = state.track(element);
        // A disabled button takes no focus, from Tab or from a press.
        let element = match focus {
            Some(focus) if self.enabled => tab_button(element, &focus),
            _ => element,
        };
        (element, pointer, scale)
    }
}

pub(crate) use crate::canvas_2d::hex;

// ---------------------------------------------------------------------------------------------------------------
// A native <select>

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

struct SelectState {
    open: bool,
    highlight: usize,
    field: Bounds<Pixels>,
}

/// A `<select>`: its field shows the label of the chosen option, and a press (or Space, Enter, ↑ or ↓) opens the list
/// of options, which a browser leaves to the OS, as a panel below it. The field is [`Styled`] (its `className`) and a
/// [`ParentElement`] (what comes after the label, such as the arrow of `appearance-none`).
#[derive(IntoElement)]
pub(crate) struct NativeSelect {
    id: ElementId,
    options: Vec<(SharedString, SharedString)>,
    value: SharedString,
    on_change: Option<ChangeHandler>,
    ring: Option<Hsla>,
    outline: bool,
    focus_border: Option<Hsla>,
    arrow: Option<Hsla>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NativeSelect {
    /// A select of `options` (values and labels) with `value` chosen.
    pub(crate) fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = (SharedString, SharedString)>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().collect(),
            value: value.into(),
            on_change: None,
            ring: None,
            outline: true,
            focus_border: None,
            arrow: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Runs `handler` with the value of the option chosen from the list.
    pub(crate) fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl NativeSelect {
    /// The `focus-visible:ring-2` it shows while focused, in `color`, inside the page's outline.
    pub(crate) fn focus_ring(mut self, color: Hsla) -> Self {
        self.ring = Some(color);
        self
    }

    /// Whether it shows the page's `:focus-visible` outline while focused (`focus-visible:outline-none` takes it
    /// away).
    pub(crate) fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }

    /// Its border's color while focused (`focus:border-…`).
    pub(crate) fn focus_border(mut self, color: Hsla) -> Self {
        self.focus_border = Some(color);
        self
    }

    /// Chrome's own arrow in `color`, as a select without `appearance-none` has it: a chevron 8px wide in the field's
    /// right padding, the label 3.7px further in and 12.4px kept after it, on a line 1px taller and shorter than
    /// Geist's `line-height: normal` (measured on easyui.site, macOS Chrome).
    pub(crate) fn native_arrow(mut self, color: Hsla) -> Self {
        self.arrow = Some(color);
        self
    }
}

impl Styled for NativeSelect {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for NativeSelect {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for NativeSelect {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page_outline = outline_beside(self.ring, cx);
        let id = self.id;
        let options = Rc::new(self.options);
        let selected = options.iter().position(|(value, _)| *value == self.value);
        let state = window.use_keyed_state(child_id(&id, "select"), cx, |_, _| SelectState {
            open: false,
            highlight: 0,
            field: Bounds::default(),
        });
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        if !focus.is_focused(window) && state.read(cx).open {
            state.update(cx, |state, _| state.open = false);
        }
        let (open, highlight, field) = {
            let state = state.read(cx);
            (state.open, state.highlight, state.field)
        };

        let set_open = {
            let state = state.clone();
            move |open: bool, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.open = open;
                    state.highlight = selected.unwrap_or(0);
                    cx.notify();
                })
            }
        };
        let pick = {
            let options = options.clone();
            let on_change = self.on_change.clone();
            let set_open = set_open.clone();
            Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
                set_open(false, cx);
                if let Some((value, _)) = options.get(index)
                    && Some(index) != selected
                    && let Some(on_change) = &on_change
                {
                    on_change(value, window, cx);
                }
            })
        };
        let on_key = {
            let state = state.clone();
            let pick = pick.clone();
            let set_open = set_open.clone();
            let count = options.len();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.modified() && key != "tab" {
                    return;
                }
                if !open {
                    if matches!(key, "space" | "enter" | "up" | "down") {
                        set_open(true, cx);
                        cx.stop_propagation();
                    }
                    return;
                }
                match key {
                    "up" | "down" => state.update(cx, |state, cx| {
                        state.highlight = if key == "up" {
                            state.highlight.saturating_sub(1)
                        } else {
                            (state.highlight + 1).min(count.saturating_sub(1))
                        };
                        cx.notify();
                    }),
                    "enter" | "space" => pick(highlight, window, cx),
                    "escape" => set_open(false, cx),
                    "tab" => {
                        set_open(false, cx);
                        crate::focus::tab(event, window, cx);
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }
        };

        let list = open.then(|| {
            let close = set_open.clone();
            deferred(
                div()
                    .id(child_id(&id, "list"))
                    .absolute()
                    .top(relative(1.))
                    .left_0()
                    .min_w(relative(1.))
                    .mt_1()
                    .p_1()
                    .flex()
                    .flex_col()
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .rounded(theme.rounded_md())
                    .tw_shadow_lg()
                    .text_size(px(13.))
                    .line_height(px(20.))
                    .text_color(theme.text_primary)
                    .occlude()
                    .on_mouse_down_out(move |event, _, cx| {
                        if !field.contains(&event.position) {
                            close(false, cx);
                        }
                    })
                    .children(options.iter().enumerate().map(|(index, (_, label))| {
                        let pick = pick.clone();
                        let state = state.clone();
                        div()
                            .id(child_id(&id, format!("option-{index}")))
                            .h_7()
                            .px_2()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .whitespace_nowrap()
                            .rounded(theme.rounded_sm())
                            .cursor_pointer()
                            .when(index == highlight, |row| row.bg(theme.surface_hover))
                            .on_hover(move |hovered, _, cx| {
                                if *hovered {
                                    state.update(cx, |state, cx| {
                                        state.highlight = index;
                                        cx.notify();
                                    });
                                }
                            })
                            .on_click(move |_, window, cx| pick(index, window, cx))
                            .child(label.clone())
                            .when(Some(index) == selected, |row| {
                                row.child(Icon::new(IconName::Check).size(px(12.)).color(theme.text_primary))
                            })
                    })),
            )
            .with_priority(1)
        });

        let label = selected.map(|index| options[index].1.clone()).unwrap_or_default();
        // Chrome makes a select as wide as its longest option.
        let text = self.style.text.clone();
        let font_size = text
            .font_size
            .map(|size| size.to_pixels(window.rem_size()))
            .unwrap_or(px(16.));
        let font = gpui::Font {
            weight: text.font_weight.unwrap_or_default(),
            ..gpui::font(text.font_family.clone().unwrap_or_else(|| theme.font_sans.clone()))
        };
        let widest = options
            .iter()
            .map(|(_, label)| {
                let run = gpui::TextRun {
                    len: label.len(),
                    font: font.clone(),
                    color: gpui::black(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                window
                    .text_system()
                    .shape_line(label.clone(), font_size, &[run], None)
                    .width
            })
            .fold(px(0.), |widest, width| widest.max(width));
        let arrow = self.arrow;
        let label = div()
            .flex_none()
            .min_w(widest)
            .when(arrow.is_some(), |label| {
                // Geist's `line-height: normal` is 15.5px at 12px.
                label
                    .ml(px(3.7))
                    .mr(px(12.4))
                    .py(px(1.))
                    .line_height(font_size * (15.5 / 12.))
            })
            .child(label);
        let arrow = arrow.map(|color| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(1.3))
                .flex()
                .items_center()
                .child(
                    PathIcon::new(8., 8.)
                        .size(px(8.))
                        .stroke("M0.75 2.25 4 5.5l3.25-3.25", 1.5, color),
                )
        });
        let measure = {
            let state = state.clone();
            layout::on_bounds(move |bounds, _, cx| state.update(cx, |state, _| state.field = bounds))
        };
        let toggle = set_open.clone();
        let mut field_box = div()
            .id(child_id(&id, "field"))
            .relative()
            .flex()
            .items_center()
            .cursor_pointer()
            .whitespace_nowrap();
        // Chrome matches a `<select>` with `:focus-visible` however it got the focus, as it does a text field.
        let focused = focus.is_focused(window);
        if focused && let Some(color) = self.focus_border {
            self.style.border_color = Some(color);
        }
        field_box.style().refine(&self.style);
        let radius = self.style.corner_radii.top_left.and_then(|radius| match radius {
            gpui::AbsoluteLength::Pixels(radius) => Some(radius),
            _ => None,
        });
        let radius = radius.unwrap_or(px(0.));
        // The rings go round the border, which GPUI's absolute children are placed inside.
        let border = match self.style.border_widths.left {
            Some(gpui::AbsoluteLength::Pixels(width)) => f32::from(width),
            _ => 0.,
        };
        field_box
            .track_focus(&focus)
            // Its keys open and pick on key down; GPUI's click on key up would toggle it again.
            .on_click(move |event, _, cx| {
                if event.mouse_position().is_some() {
                    toggle(!open, cx)
                }
            })
            .on_key_down(on_key)
            .child(measure)
            .child(label)
            .children(self.children)
            .children(arrow)
            .when(focused, |field| {
                field
                    .children(
                        self.ring
                            .map(|ring| crate::focus::outline_with_border(radius, border, 2., 0., ring)),
                    )
                    .when(self.outline, |field| {
                        field.child(crate::focus::outline_with_border(radius, border, 2., 2., page_outline))
                    })
            })
            .children(list)
    }
}

#[cfg(test)]
mod tests {
    use gpui::white;

    use super::*;

    // Which icons are drawn as an SVG that is scaled while their button is pressed is not seen in an image.
    #[test]
    fn an_icon_of_one_color_is_the_svg_that_a_pressed_button_scales() {
        let icon = PathIcon::new(24., 24.)
            .stroke("M9 9h10v10H9z", 1.7, white())
            .stroke("M5 15V5h10", 1.7, white());
        let (data, color) = icon.svg_data().expect("one color");
        assert_eq!(color, white());
        assert_eq!(data.matches("<path ").count(), 2);
        assert!(data.contains(r#"stroke-width="1.7""#) && data.contains(r#"stroke-linecap="round""#));
        assert!(data.contains(r#"viewBox="0 0 24 24""#), "{data}");
    }

    #[test]
    fn an_icon_of_two_colors_or_a_part_of_a_path_is_drawn_at_the_smaller_size() {
        let colors = PathIcon::new(24., 24.)
            .stroke("M0 0h1", 1., white())
            .stroke("M0 0h1", 1., gpui::black());
        assert!(colors.svg_data().is_none());
        let part = PathIcon::new(24., 24.).stroke_part("M0 0h1", 1., white(), 0.5);
        assert!(part.svg_data().is_none());
    }

    #[test]
    fn a_turned_icon_is_turned_in_the_svg() {
        let (data, _) = PathIcon::new(24., 24.)
            .stroke("M0 0h1", 1., white())
            .flip(true)
            .svg_data()
            .unwrap();
        assert!(data.contains("rotate(180 12 12)"), "{data}");
    }
}
