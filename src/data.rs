//! What the components of EasyUI's data group share (Data Table, Advanced Data Table, Schedule Planner and AI
//! Response): framer-motion's springs given by `duration` and `bounce`, icons drawn from SVG path data (arcs too),
//! buttons that Tab reaches and the rings of their `focus` classes, Tailwind's `tabular-nums`, colors laid over a
//! ground, CSS's color transitions, and a native `<select>`.

use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, FillOptions, FocusHandle, FontFeatures, Hsla, IntoElement,
    KeyDownEvent, KeyUpEvent, KeyboardButton, KeyboardClickEvent, ParentElement, PathBuilder, PathStyle, Pixels,
    Refineable, RenderOnce, Rgba, ScrollHandle, SharedString, Stateful, StyleRefinement, Styled, Window, canvas,
    deferred, div, point, prelude::*, px, relative,
};

use crate::icon::{Icon, IconName};
use crate::motion::{Easing, Spring, Transition, Tween};
use crate::pressable::Pointer;
use crate::tailwind::TailwindShadow;
use crate::theme::{ActiveTheme, Theme};
use crate::vector::{self, Contour, P};

/// The `EASE_OUT` of Data Table and AI Response: `[0.23, 1, 0.32, 1]`.
pub(crate) const EASE_OUT: Easing = Easing::CubicBezier(0.23, 1., 0.32, 1.);

/// The id `name` under `id`: the key of one of the values a component keeps.
pub(crate) fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// Tailwind's `tabular-nums`: the font's figures of one width.
pub(crate) fn tabular_nums<E: Styled>(mut element: E) -> E {
    element.text_style().get_or_insert_with(Default::default).font_features =
        Some(FontFeatures(Arc::new(vec![("tnum".into(), 1)])));
    element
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

struct ColorMotion {
    from: Hsla,
    to: Hsla,
    started: Instant,
}

/// CSS's `transition` of a color: the color to draw now for `target`. The first frame `key` is drawn it is `target`;
/// when a later frame asks for another color, it moves there along `tween` from the color it is at.
pub(crate) fn transition_color(
    window: &mut Window,
    cx: &mut App,
    key: impl Into<ElementId>,
    target: Hsla,
    tween: Tween,
) -> Hsla {
    let now = Instant::now();
    let state = window.use_keyed_state(key, cx, |_, _| ColorMotion {
        from: target,
        to: target,
        started: now,
    });
    let at = |motion: &ColorMotion| {
        let t = now.saturating_duration_since(motion.started).as_secs_f32() / tween.duration.max(1e-6);
        if t >= 1. {
            (motion.to, true)
        } else {
            (
                crate::motion::mix_css(motion.from, motion.to, tween.easing.apply(t)),
                false,
            )
        }
    };
    let (color, done) = state.update(cx, |motion, _| {
        if motion.to != target {
            let (current, _) = at(motion);
            *motion = ColorMotion {
                from: current,
                to: target,
                started: now,
            };
        }
        at(motion)
    });
    if !done {
        window.request_animation_frame();
    }
    color
}

// ---------------------------------------------------------------------------------------------------------------
// SVG path data

/// The subpaths of SVG path data, every command (`M L H V C S Q T A Z`, absolute or relative) included, with each
/// curve and arc flattened to line segments.
pub(crate) fn parse_path(data: &str) -> Vec<Contour> {
    let mut reader = PathReader {
        chars: data.as_bytes(),
        at: 0,
    };
    let mut contours = Vec::new();
    let mut current = Contour::default();
    let (mut x, mut y) = (0f32, 0f32);
    let (mut start_x, mut start_y) = (0f32, 0f32);
    let mut last_cubic: Option<P> = None;
    let mut last_quad: Option<P> = None;
    let mut command = b'M';
    let flush = |current: &mut Contour, contours: &mut Vec<Contour>| {
        if current.points.len() > 1 {
            contours.push(std::mem::take(current));
        } else {
            *current = Contour::default();
        }
    };
    loop {
        reader.skip_separators();
        let Some(&next) = reader.chars.get(reader.at) else {
            break;
        };
        if next.is_ascii_alphabetic() {
            command = next;
            reader.at += 1;
            if command.eq_ignore_ascii_case(&b'z') {
                current.closed = true;
                flush(&mut current, &mut contours);
                (x, y) = (start_x, start_y);
                last_cubic = None;
                last_quad = None;
                continue;
            }
        }
        let relative = command.is_ascii_lowercase();
        let (ox, oy) = if relative { (x, y) } else { (0., 0.) };
        let upper = command.to_ascii_uppercase();
        if current.points.is_empty() && upper != b'M' {
            current.points.push((x, y));
        }
        match upper {
            b'M' | b'L' | b'T' => {
                let Some([px_, py_]) = reader.numbers::<2>() else { break };
                let to = (px_ + ox, py_ + oy);
                match upper {
                    b'M' => {
                        flush(&mut current, &mut contours);
                        (start_x, start_y) = to;
                        current.points.push(to);
                        command = if relative { b'l' } else { b'L' };
                        last_quad = None;
                    }
                    b'L' => {
                        current.points.push(to);
                        last_quad = None;
                    }
                    _ => {
                        let c = last_quad.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                        quadratic(&mut current.points, (x, y), c, to);
                        last_quad = Some(c);
                    }
                }
                (x, y) = to;
                last_cubic = None;
            }
            b'H' => {
                let Some([value]) = reader.numbers::<1>() else { break };
                x = value + ox;
                current.points.push((x, y));
                last_cubic = None;
                last_quad = None;
            }
            b'V' => {
                let Some([value]) = reader.numbers::<1>() else { break };
                y = value + oy;
                current.points.push((x, y));
                last_cubic = None;
                last_quad = None;
            }
            b'C' | b'S' => {
                let (c1, c2, to) = if upper == b'C' {
                    let Some(v) = reader.numbers::<6>() else { break };
                    ((v[0] + ox, v[1] + oy), (v[2] + ox, v[3] + oy), (v[4] + ox, v[5] + oy))
                } else {
                    let Some(v) = reader.numbers::<4>() else { break };
                    let c1 = last_cubic.map_or((x, y), |(cx, cy)| (2. * x - cx, 2. * y - cy));
                    (c1, (v[0] + ox, v[1] + oy), (v[2] + ox, v[3] + oy))
                };
                vector::cubic(&mut current.points, (x, y), c1, c2, to);
                (x, y) = to;
                last_cubic = Some(c2);
                last_quad = None;
            }
            b'Q' => {
                let Some(v) = reader.numbers::<4>() else { break };
                let (c, to) = ((v[0] + ox, v[1] + oy), (v[2] + ox, v[3] + oy));
                quadratic(&mut current.points, (x, y), c, to);
                (x, y) = to;
                last_quad = Some(c);
                last_cubic = None;
            }
            b'A' => {
                let Some([rx, ry, rotation]) = reader.numbers::<3>() else {
                    break;
                };
                let (Some(large), Some(sweep)) = (reader.flag(), reader.flag()) else {
                    break;
                };
                let Some([ex, ey]) = reader.numbers::<2>() else { break };
                let to = (ex + ox, ey + oy);
                arc(&mut current.points, (x, y), (rx, ry), rotation, large, sweep, to);
                (x, y) = to;
                last_cubic = None;
                last_quad = None;
            }
            _ => {
                reader.at += 1;
            }
        }
    }
    if current.points.len() > 1 {
        contours.push(current);
    }
    contours
}

struct PathReader<'a> {
    chars: &'a [u8],
    at: usize,
}

impl PathReader<'_> {
    fn skip_separators(&mut self) {
        while let Some(c) = self.chars.get(self.at) {
            if c.is_ascii_whitespace() || *c == b',' {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn number(&mut self) -> Option<f32> {
        self.skip_separators();
        let start = self.at;
        let mut seen_dot = false;
        let mut seen_digit = false;
        if matches!(self.chars.get(self.at), Some(b'-' | b'+')) {
            self.at += 1;
        }
        while let Some(&c) = self.chars.get(self.at) {
            match c {
                b'0'..=b'9' => seen_digit = true,
                b'.' if !seen_dot => seen_dot = true,
                b'e' | b'E' if seen_digit => {
                    if matches!(self.chars.get(self.at + 1), Some(b'-' | b'+')) {
                        self.at += 1;
                    }
                }
                _ => break,
            }
            self.at += 1;
        }
        if !seen_digit {
            self.at = start;
            return None;
        }
        std::str::from_utf8(&self.chars[start..self.at]).ok()?.parse().ok()
    }

    fn numbers<const N: usize>(&mut self) -> Option<[f32; N]> {
        let mut values = [0.; N];
        for value in &mut values {
            *value = self.number()?;
        }
        Some(values)
    }

    /// An arc's flag: one character, which needs no separator after it (`a1 1 0 01 2 2`).
    fn flag(&mut self) -> Option<bool> {
        self.skip_separators();
        let flag = match self.chars.get(self.at)? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.at += 1;
        Some(flag)
    }
}

fn quadratic(points: &mut Vec<P>, from: P, c: P, to: P) {
    let c1 = (from.0 + 2. / 3. * (c.0 - from.0), from.1 + 2. / 3. * (c.1 - from.1));
    let c2 = (to.0 + 2. / 3. * (c.0 - to.0), to.1 + 2. / 3. * (c.1 - to.1));
    vector::cubic(points, from, c1, c2, to);
}

/// Appends SVG's elliptical arc from `from` (already in `points`) to `to` (the spec's endpoint-to-center conversion).
fn arc(points: &mut Vec<P>, from: P, radii: P, rotation: f32, large: bool, sweep: bool, to: P) {
    if from == to {
        return;
    }
    let (mut rx, mut ry) = (radii.0.abs(), radii.1.abs());
    if rx == 0. || ry == 0. {
        points.push(to);
        return;
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (dx, dy) = ((from.0 - to.0) / 2., (from.1 - to.1) / 2.);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1. {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let numerator = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let denominator = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let sign = if large == sweep { -1. } else { 1. };
    let coefficient = sign * (numerator / denominator).max(0.).sqrt();
    let (cx1, cy1) = (coefficient * rx * y1 / ry, -coefficient * ry * x1 / rx);
    let center = (
        cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.,
        sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.,
    );
    let angle = |u: P, v: P| (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
    let start_vector = ((x1 - cx1) / rx, (y1 - cy1) / ry);
    let end_vector = ((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let start = angle((1., 0.), start_vector);
    let mut sweep_angle = angle(start_vector, end_vector);
    if !sweep && sweep_angle > 0. {
        sweep_angle -= TAU;
    } else if sweep && sweep_angle < 0. {
        sweep_angle += TAU;
    }
    let steps = ((sweep_angle.abs() / (PI / 24.)).ceil() as usize).max(2);
    for step in 1..=steps {
        let t = start + sweep_angle * step as f32 / steps as f32;
        let (ts, tc) = t.sin_cos();
        points.push((
            center.0 + rx * tc * cos - ry * ts * sin,
            center.1 + rx * tc * sin + ry * ts * cos,
        ));
    }
    if let Some(last) = points.last_mut() {
        *last = to;
    }
}

/// The first `fraction` of the polyline `points` by length (SVG's `pathLength` drawn by a dash).
pub(crate) fn partial(points: &[P], fraction: f32) -> Vec<P> {
    if fraction >= 1. || points.len() < 2 {
        return points.to_vec();
    }
    let total: f32 = points.windows(2).map(|w| distance(w[0], w[1])).sum();
    let mut left = total * fraction.max(0.);
    let mut out = vec![points[0]];
    for pair in points.windows(2) {
        let length = distance(pair[0], pair[1]);
        if length >= left {
            let k = if length > 0. { left / length } else { 0. };
            out.push((
                pair[0].0 + (pair[1].0 - pair[0].0) * k,
                pair[0].1 + (pair[1].1 - pair[0].1) * k,
            ));
            break;
        }
        left -= length;
        out.push(pair[1]);
    }
    out
}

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
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions::non_zero()));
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
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions::non_zero()));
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
}

impl PathIcon {
    /// An icon of view box `0 0 width height`, 16px square.
    pub(crate) fn new(width: f32, height: f32) -> Self {
        Self {
            view: (width, height),
            size: (px(16.), px(16.)),
            layers: Vec::new(),
            rotation: 0.,
        }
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
                            for contour in parse_path(data) {
                                let points: Vec<P> = contour.points.iter().map(|&p| map(p)).collect();
                                let closed = contour.closed && *length >= 1.;
                                let points = partial(&points, *length);
                                paint_round_stroke(window, &points, closed, width * scale, *color);
                            }
                        }
                        Layer::Fill { data, color } => {
                            let contours: Vec<Vec<P>> = parse_path(data)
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
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Focus

/// A focus handle kept under `key`, a tab stop while `enabled`.
pub(crate) fn tab_focus(window: &mut Window, cx: &mut App, key: impl Into<ElementId>, enabled: bool) -> FocusHandle {
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
        .tab_stop(enabled)
}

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

/// Whether a click is one `key` makes on the keyboard, or one of the mouse: a link takes Enter only, a checkbox
/// Space only (GPUI clicks a focused element on both).
pub(crate) fn clicked_by(event: &ClickEvent, key: KeyboardButton) -> bool {
    match event {
        ClickEvent::Keyboard(click) => click.button == key,
        _ => true,
    }
}

/// Scrolls `scroll` as Chrome scrolls a focused scrolling box for the key of `event`, and tells whether it moved:
/// ↑ ↓ (← → when not `vertical`) by 40px, Page Up and Page Down by 87.5% of the box, Home and End to its ends, and
/// Space (Shift+Space back) by a page when the box itself has the focus (`own`; a button in it takes Space).
pub(crate) fn scroll_by_key(scroll: &ScrollHandle, event: &KeyDownEvent, own: bool, vertical: bool) -> bool {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return false;
    }
    let shift = modifiers.shift;
    let size = scroll.bounds().size;
    let page = f32::from(if vertical { size.height } else { size.width }) * 0.875;
    let far = f32::INFINITY;
    let step = match (keystroke.key.as_str(), vertical) {
        ("up", true) | ("left", false) if !shift => -40.,
        ("down", true) | ("right", false) if !shift => 40.,
        ("pageup", true) if !shift => -page,
        ("pagedown", true) if !shift => page,
        ("home", true) if !shift => -far,
        ("end", true) if !shift => far,
        ("space", true) if own => {
            if shift {
                -page
            } else {
                page
            }
        }
        _ => return false,
    };
    let offset = scroll.offset();
    let max = scroll.max_offset();
    let (now, most) = if vertical {
        (-f32::from(offset.y), f32::from(max.height))
    } else {
        (-f32::from(offset.x), f32::from(max.width))
    };
    let next = (now + step).clamp(0., most.max(0.));
    if (next - now).abs() < 0.5 {
        return false;
    }
    scroll.set_offset(if vertical {
        point(offset.x, px(-next))
    } else {
        point(px(-next), offset.y)
    });
    true
}

/// `text` cut with "…" at the width its box gets, as CSS's `truncate` does. GPUI lays a `nowrap` text out once, at the
/// width the first layout pass offers it, so a text whose box takes its width from flex is cut without "…"; this
/// keeps the box's width from the last frame under `id` and lays the text out at that width. Give the box its width
/// (`flex_1`, `w_full`) and `min_w_0`.
pub(crate) fn truncated(id: ElementId, text: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> Div {
    let width = window.use_keyed_state(child_id(&id, "width"), cx, |_, _| None::<Pixels>);
    let known = *width.read(cx);
    let text = text.into();
    div()
        .relative()
        .min_w_0()
        .overflow_hidden()
        .child(
            canvas(
                move |bounds, _, cx| {
                    if known != Some(bounds.size.width) {
                        width.update(cx, |width, cx| {
                            *width = Some(bounds.size.width);
                            cx.notify();
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(match known {
            Some(width) => div().w(width).truncate().child(text),
            None => div().whitespace_nowrap().child(text),
        })
}

/// How wide easyui.site's scrollbars are: `::-webkit-scrollbar { width: 6px; height: 6px }`.
pub(crate) const SCROLLBAR: f32 = 6.;

/// easyui.site's scrollbar (`src/styles/index.css`'s `::-webkit-scrollbar`), which Chrome puts at the end of every box
/// that scrolls and overflows: a track of `--bg` [`SCROLLBAR`] px thick, the box's content that much narrower, with a
/// fully rounded thumb of `--border` (`--border-hover` under the pointer). The thumb can be dragged; a press on the
/// track pages toward it. Lay it over the box's last [`SCROLLBAR`] px (along its right edge, or its bottom edge when
/// not `vertical`) while [`Scrollbar::shown`]: its length is the box's, and the content behind `scroll` is the box's
/// length plus the scroll's `max_offset`.
#[derive(IntoElement)]
pub(crate) struct Scrollbar {
    id: ElementId,
    scroll: ScrollHandle,
    vertical: bool,
    corner: Pixels,
}

impl Scrollbar {
    pub(crate) fn new(id: ElementId, scroll: &ScrollHandle, vertical: bool) -> Self {
        Self {
            id,
            scroll: scroll.clone(),
            vertical,
            corner: px(0.),
        }
    }

    /// The radius of a corner of the box at the start of the track (its top right, or its bottom left), which
    /// `overflow: hidden` rounds the track and the thumb by.
    pub(crate) fn corner(mut self, radius: Pixels) -> Self {
        self.corner = radius;
        self
    }

    /// Whether the box behind `scroll` overflows (as its last layout found), so that Chrome gives it a scrollbar.
    pub(crate) fn shown(scroll: &ScrollHandle, vertical: bool) -> bool {
        let max = scroll.max_offset();
        (if vertical { max.height } else { max.width }) > px(0.5)
    }
}

/// An empty canvas to put after a scrolling box, that calls `changed` when the box starts or stops overflowing
/// (`drawn` tells whether its [`Scrollbar`] is drawn), so that its view draws the scrollbar or takes it away. The box
/// knows whether it overflows only after its layout.
pub(crate) fn watch_overflow(
    scroll: &ScrollHandle,
    vertical: bool,
    drawn: bool,
    changed: impl FnOnce(&mut App) + 'static,
) -> impl IntoElement {
    let scroll = scroll.clone();
    canvas(
        move |_, _, cx| {
            if Scrollbar::shown(&scroll, vertical) != drawn {
                changed(cx);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}

/// Where a scrollbar's thumb lies along a track `track` long, for content `max` longer than the track scrolled `at`
/// along it: its start and its length. Chrome makes the thumb the track's share that the box shows.
pub(crate) fn scrollbar_thumb(track: f32, max: f32, at: f32) -> (f32, f32) {
    if track <= 0. || max <= 0. {
        return (0., track.max(0.));
    }
    let length = (track * track / (track + max)).clamp(SCROLLBAR.min(track), track);
    let start = (track - length) * (at / max).clamp(0., 1.);
    (start, length)
}

#[derive(Clone, Copy, Default)]
struct ScrollbarDrag {
    /// The pointer and the scroll along the track when the thumb was pressed.
    from: Option<(f32, f32)>,
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (track_color, thumb_color, thumb_hover) = (theme.bg, theme.border, theme.border_hover);
        let drag = window.use_keyed_state(child_id(&self.id, "drag"), cx, |_, _| ScrollbarDrag::default());
        let Self {
            scroll,
            vertical,
            corner,
            ..
        } = self;
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                let along = move |p: gpui::Point<Pixels>| f32::from(if vertical { p.y } else { p.x });
                let max = f32::from(if vertical {
                    scroll.max_offset().height
                } else {
                    scroll.max_offset().width
                });
                if max <= 0. {
                    return;
                }
                let origin = along(bounds.origin);
                let track = f32::from(if vertical {
                    bounds.size.height
                } else {
                    bounds.size.width
                });
                let at = -along(scroll.offset());
                let (start, length) = scrollbar_thumb(track, max, at);
                let thumb = if vertical {
                    Bounds::new(
                        point(bounds.origin.x, bounds.origin.y + px(start)),
                        gpui::size(bounds.size.width, px(length)),
                    )
                } else {
                    Bounds::new(
                        point(bounds.origin.x + px(start), bounds.origin.y),
                        gpui::size(px(length), bounds.size.height),
                    )
                };
                let dragging = drag.read(cx).from.is_some();
                let hovered = dragging || (hitbox.is_hovered(window) && thumb.contains(&window.mouse_position()));
                let corner = f32::from(corner);
                paint_fill(
                    window,
                    &[clipped_bar(bounds, bounds, 0., corner, vertical)],
                    track_color,
                );
                paint_fill(
                    window,
                    &[clipped_bar(thumb, bounds, SCROLLBAR / 2., corner, vertical)],
                    if hovered { thumb_hover } else { thumb_color },
                );

                // The thumb's color follows the pointer.
                let over = hitbox.clone();
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, _| {
                    if phase.bubble()
                        && !dragging
                        && hovered != (over.is_hovered(window) && thumb.contains(&event.position))
                    {
                        window.refresh();
                    }
                });
                let press = hitbox.clone();
                let handle = scroll.clone();
                let state = drag.clone();
                window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, window, cx| {
                    if !phase.bubble() || event.button != gpui::MouseButton::Left || !press.is_hovered(window) {
                        return;
                    }
                    let pointer = along(event.position);
                    if thumb.contains(&event.position) {
                        state.update(cx, |drag, _| drag.from = Some((pointer, at)));
                    } else {
                        // A press on the track pages toward it, as PageUp and PageDown do.
                        let page = track * 0.875;
                        let next = if pointer < origin + start { at - page } else { at + page };
                        let next = -next.clamp(0., max);
                        let offset = handle.offset();
                        handle.set_offset(if vertical {
                            point(offset.x, px(next))
                        } else {
                            point(px(next), offset.y)
                        });
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    window.refresh();
                });
                if let Some((from, scrolled)) = drag.read(cx).from {
                    let handle = scroll.clone();
                    window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, _| {
                        if !phase.capture() {
                            return;
                        }
                        let room = (track - length).max(1.);
                        let next = -(scrolled + (along(event.position) - from) * max / room).clamp(0., max);
                        let offset = handle.offset();
                        handle.set_offset(if vertical {
                            point(offset.x, px(next))
                        } else {
                            point(px(next), offset.y)
                        });
                        window.refresh();
                    });
                    let state = drag.clone();
                    window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
                        if phase.capture() && event.button == gpui::MouseButton::Left {
                            state.update(cx, |drag, _| drag.from = None);
                            window.refresh();
                        }
                    });
                }
            },
        )
        .size_full()
    }
}

/// The outline of `bar` (rounded by `round` at its ends) inside `track`, whose start corner on the outer edge is
/// rounded by `corner`, as the scrolling box's `overflow: hidden` rounds it: a polygon in window pixels.
fn clipped_bar(bar: Bounds<Pixels>, track: Bounds<Pixels>, round: f32, corner: f32, vertical: bool) -> Vec<P> {
    // Work along the bar (`a`) and across it (`b`, toward the box's outer edge).
    let (a0, a1, b0, b1) = if vertical {
        (
            f32::from(bar.top()),
            f32::from(bar.bottom()),
            f32::from(bar.left()),
            f32::from(bar.right()),
        )
    } else {
        (
            f32::from(bar.left()),
            f32::from(bar.right()),
            f32::from(bar.top()),
            f32::from(bar.bottom()),
        )
    };
    let (track_start, outer) = if vertical {
        (f32::from(track.top()), f32::from(track.right()))
    } else {
        (f32::from(track.left()), f32::from(track.bottom()))
    };
    let middle = (b0 + b1) / 2.;
    let half = (b1 - b0) / 2.;
    // How far across the bar reaches at `a`: its rounded ends, and the box's rounded corner.
    let span = |a: f32| -> (f32, f32) {
        let end = round.min((a1 - a0) / 2.);
        let from_end = (a - a0).min(a1 - a);
        let (mut low, mut high) = if end > 0. && from_end < end {
            let d = end - from_end;
            let w = (end * end - d * d).max(0.).sqrt() * half / end;
            (middle - w, middle + w)
        } else {
            (b0, b1)
        };
        if corner > 0. && a < track_start + corner {
            let d = track_start + corner - a;
            let reach = outer - corner + (corner * corner - d * d).max(0.).sqrt();
            high = high.min(reach);
            low = low.min(high);
        }
        (low, high)
    };
    let steps = ((a1 - a0) / 0.25).ceil().max(1.) as usize;
    let samples: Vec<(f32, (f32, f32))> = (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / steps as f32;
            (a, span(a))
        })
        .collect();
    let mut points: Vec<P> = samples.iter().map(|&(a, (low, _))| (a, low)).collect();
    points.extend(samples.iter().rev().map(|&(a, (_, high))| (a, high)));
    if vertical {
        points.into_iter().map(|(a, b)| (b, a)).collect()
    } else {
        points
    }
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
/// `ring`, and the page's `:focus-visible` outline (2px of `indicator_active`, 2px out), which its `outline-none` does
/// not take away. Put them last in a parent of the button's size.
pub(crate) fn focus_rings(radius: Pixels, ring: Hsla, theme: &Theme) -> [Div; 2] {
    [
        crate::focus::outline(radius, 2., 0., ring),
        crate::focus::focus_visible(radius, theme.indicator_active),
    ]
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
        shadow: TwShadow::None,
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
    pub shadow: TwShadow,
}

/// Tailwind v4's `shadow-*` sizes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TwShadow {
    None,
    Xs,
    Sm,
    Xl,
}

impl TwShadow {
    pub(crate) fn shadows(self) -> Vec<gpui::BoxShadow> {
        use crate::theme::shadow;
        let black = |alpha: f32| gpui::black().opacity(alpha);
        match self {
            Self::None => Vec::new(),
            Self::Xs => vec![shadow(0., 1., 2., 0., black(0.05))],
            Self::Sm => vec![shadow(0., 1., 3., 0., black(0.1)), shadow(0., 1., 2., -1., black(0.1))],
            Self::Xl => vec![
                shadow(0., 20., 25., -5., black(0.1)),
                shadow(0., 8., 10., -6., black(0.1)),
            ],
        }
    }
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
            shadow: TwShadow::None,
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
        let state = crate::pressable::pointer(window, cx, &id);
        let pointer = *state.read(cx);
        let focus = tab_focus(window, cx, child_id(&id, "focus"), self.enabled);
        let focused = self.enabled && crate::focus::is_focus_visible(&focus, window, cx);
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
        let theme = cx.theme().clone();
        let Ground { bg, border, ring } = ground(pointer);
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
                        element.child(crate::focus::focus_visible(radius, theme.indicator_active))
                    })
            });
        let element = crate::pressable::track_pointer(element, &state);
        // A disabled button takes no focus, from Tab or from a press.
        let element = if self.enabled {
            tab_button(element, &focus)
        } else {
            element
        };
        (element, pointer, scale)
    }
}

/// `0xRRGGBB` as a color.
pub(crate) fn hex(color: u32) -> Hsla {
    gpui::rgb(color).into()
}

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
        let id = self.id;
        let options = Rc::new(self.options);
        let selected = options.iter().position(|(value, _)| *value == self.value);
        let state = window.use_keyed_state(child_id(&id, "select"), cx, |_, _| SelectState {
            open: false,
            highlight: 0,
            field: Bounds::default(),
        });
        let focus = tab_focus(window, cx, child_id(&id, "focus"), true);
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
        let text = self.style.text.clone().unwrap_or_default();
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
            canvas(
                move |bounds, _, cx| state.update(cx, |state, _| state.field = bounds),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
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
                        field.child(crate::focus::outline_with_border(
                            radius,
                            border,
                            2.,
                            2.,
                            theme.indicator_active,
                        ))
                    })
            })
            .children(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollbar_thumb_is_the_share_of_the_box_shown() {
        // Data Table's demo on easyui.site: a 520px box over 12 rows of 62.9px under a 45px header; Chrome drew a
        // thumb 338px long.
        let content = 45. + 12. * 62.9;
        let (start, length) = scrollbar_thumb(520., content - 520., 0.);
        assert_eq!(start, 0.);
        assert!((length - 338.).abs() < 1.);
        // Scrolled to the end, the thumb reaches the end of the track.
        let (start, length) = scrollbar_thumb(520., content - 520., content - 520.);
        assert!((start + length - 520.).abs() < 0.01);
        // Nothing to scroll: the thumb fills the track.
        assert_eq!(scrollbar_thumb(520., 0., 0.), (0., 520.));
    }

    #[test]
    fn arcs_go_round_the_right_way() {
        // A half circle from (0, 0) to (2, 0), sweeping clockwise on the screen: through (1, -1).
        let contours = parse_path("M0 0a1 1 0 0 1 2 0");
        let points = &contours[0].points;
        assert_eq!(*points.last().unwrap(), (2., 0.));
        let top = points.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        assert!((top + 1.).abs() < 1e-3, "{top}");
        // Compact flags and relative commands after an arc.
        let thumbs = parse_path("M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4Z");
        assert_eq!(thumbs.len(), 1);
        assert!(thumbs[0].closed);
        let compact = parse_path("M0 0a1 1 0 012 0");
        assert_eq!(*compact[0].points.last().unwrap(), (2., 0.));
    }

    #[test]
    fn partial_stops_at_the_fraction_of_the_length() {
        let line = partial(&[(0., 0.), (10., 0.), (10., 10.)], 0.75);
        assert_eq!(line, vec![(0., 0.), (10., 0.), (10., 5.)]);
    }
}
