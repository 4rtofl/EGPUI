// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Gooey Menu (<https://easyui.site/components/gooey-menu>).
//!
//! ## Differences from EasyUI
//!
//! - Instead of drawing the trigger's pill and the falling panel with an SVG filter (`feGaussianBlur` and
//!   `feColorMatrix`, which join two nearby shapes like a liquid), two rectangles with rounded corners are drawn on a
//!   canvas, and while the gap between the two is narrower than 0.95σ (σ is the filter's `stdDeviation`), the gap is
//!   joined by a shape with a narrow waist. The waist gets thinner as the gap widens. The filter's look, where the
//!   edges of the shapes come slightly inward and the corners get rounder, is not there.
//! - The panel's `scaleX` and `scaleY` are drawn as a rectangle with its size multiplied (the corner radius too, as in
//!   CSS).
//! - For the `triggerClassName` and `triggerStyle` of a given `trigger` (a ReactNode), the given element sets its own
//!   size and padding. The corner radius of the pill (EasyUI measures the trigger's `border-radius`) is given with
//!   [`GooeyMenu::trigger_radius`]. In the first frame, before the trigger's size is measured, the pill and the panel
//!   are not drawn.
//! - `optionClassName` is taken by [`GooeyMenu::option_color`], which returns the text color and the hover color of
//!   each item.
//! - Closing on a press outside is done with the window's mouse down event.
//! - There is no `useReducedMotion` or `aria-*`, and `className`, `style` and `triggerLabel` are not offered.

use std::rc::Rc;

use gpui::{
    AnyElement, App, DispatchPhase, ElementId, FontWeight, Hsla, IntoElement, KeyDownEvent, MouseDownEvent,
    ParentElement, Path, PathBuilder, Pixels, Point, RenderOnce, SharedString, Styled, Window, canvas, div, point,
    prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{slot_probe, use_slots};
use crate::motion::{self, Easing, Spring, Transition, Tween};
use crate::nav_layout::{key, key_n, ring};
use crate::pointer::Hover;
use crate::text::TrackedText;
use crate::theme::ActiveTheme;

const W: f32 = 306.;
const PILL_H: f32 = 56.;
const GAP: f32 = 12.;
const ROW_H: f32 = 44.;
const PANEL_PAD: f32 = 10.;

const DROP_SPRING: Spring = Spring::new(240., 17., 1.);
const GROW_SPRING: Spring = Spring::new(210., 22., 1.);
const SNAP_SPRING: Spring = Spring::new(240., 20., 0.9);
const ROW_SPRING: Spring = Spring::new(420., 26., 1.);
const CHEVRON_SPRING: Spring = Spring::new(300., 20., 1.);
/// Tailwind's `transition-colors duration-150 ease-out`.
const COLORS: Tween = Tween::new(0.15, Easing::CubicBezier(0., 0., 0.2, 1.));

const DEFAULT_OPTIONS: [&str; 6] = ["Home", "About", "Projects", "Contact", "Book a call", "Follow us"];

/// Where the panel of a [`GooeyMenu`] lines up with its trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum GooeyMenuAlign {
    /// Their left edges line up.
    #[default]
    Start,
    /// Their centers line up.
    Center,
    /// Their right edges line up.
    End,
}

/// The colors of an option's text, at rest and when hovered (EasyUI's `optionClassName`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GooeyOptionColor {
    /// The text's color.
    pub text: Hsla,
    /// The text's color when the pointer is over the option.
    pub hover: Hsla,
}

type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App) + 'static>;
type OptionColor = Rc<dyn Fn(&SharedString, usize) -> Option<GooeyOptionColor> + 'static>;
type Setter = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Picks the option of an index; `true` when a key picked it.
type Choose = Rc<dyn Fn(usize, bool, &mut Window, &mut App) + 'static>;

/// A dropdown whose panel drops out of its trigger like a drop of liquid.
///
/// ```no_run
/// use egpui::GooeyMenu;
/// # fn view() -> impl gpui::IntoElement {
/// GooeyMenu::new("menu")
///     .options(["Home", "About", "Contact"])
///     .on_select(|(option, index), _, _| println!("{option} ({index})"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct GooeyMenu {
    id: ElementId,
    options: Vec<SharedString>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<Handler<bool>>,
    on_select: Option<Handler<(SharedString, usize)>>,
    width: f32,
    trigger: Option<AnyElement>,
    trigger_radius: f32,
    align: GooeyMenuAlign,
    option_color: Option<OptionColor>,
}

impl GooeyMenu {
    /// EasyUI's menu with its default options. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: DEFAULT_OPTIONS.into_iter().map(SharedString::from).collect(),
            value: None,
            default_value: None,
            open: None,
            default_open: false,
            on_open_change: None,
            on_select: None,
            width: W,
            trigger: None,
            trigger_radius: 0.,
            align: GooeyMenuAlign::default(),
            option_color: None,
        }
    }

    /// The options.
    pub fn options<S: Into<SharedString>>(mut self, options: impl IntoIterator<Item = S>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// The selected option, when the parent keeps it.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The option selected at first, when the parent does not keep it (the first option by default).
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Whether the menu is open, when the parent keeps it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the menu starts open, when the parent does not keep it.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Runs `handler` with whether the menu is to be open.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the option chosen and its index.
    pub fn on_select(mut self, handler: impl Fn(&(SharedString, usize), &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// The width of the panel, and of the default trigger (306px by default).
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = f32::from(width);
        self
    }

    /// The content of the trigger in place of the selected option and the chevron. It is drawn on the pill, which
    /// takes its size.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// The corner radius of the pill under a [`GooeyMenu::trigger`] (EasyUI's `border-radius` of the trigger; 0 by
    /// default).
    pub fn trigger_radius(mut self, radius: Pixels) -> Self {
        self.trigger_radius = f32::from(radius);
        self
    }

    /// Where the panel lines up with the trigger.
    pub fn align(mut self, align: GooeyMenuAlign) -> Self {
        self.align = align;
        self
    }

    /// The colors of the text of an option, from the option and its index (`None` for the default colors).
    pub fn option_color(mut self, color: impl Fn(&SharedString, usize) -> Option<GooeyOptionColor> + 'static) -> Self {
        self.option_color = Some(Rc::new(color));
        self
    }
}

/// A rectangle with elliptical corners (top left, top right, bottom right, bottom left), in the menu's coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radii: [(f32, f32); 4],
}

/// CSS's scaling of corner radii that would overlap in a `w` × `h` box.
fn fit_radii(w: f32, h: f32, radii: [(f32, f32); 4]) -> [(f32, f32); 4] {
    let [tl, tr, br, bl] = radii;
    let ratio = |length: f32, sum: f32| if sum > 0. { length / sum } else { 1. };
    let factor = 1f32
        .min(ratio(w, tl.0 + tr.0))
        .min(ratio(w, bl.0 + br.0))
        .min(ratio(h, tl.1 + bl.1))
        .min(ratio(h, tr.1 + br.1));
    radii.map(|(x, y)| (x * factor, y * factor))
}

impl Shape {
    fn path(&self, origin: Point<Pixels>) -> Option<Path> {
        if self.w <= 0. || self.h <= 0. {
            return None;
        }
        // The control points of a cubic Bézier that follows a quarter of an ellipse.
        const K: f32 = 0.552_284_8;
        let (x, y, w, h) = (self.x, self.y, self.w, self.h);
        let p = |px_: f32, py: f32| point(origin.x + px(x + px_), origin.y + px(y + py));
        let [(tlx, tly), (trx, tr_y), (brx, bry), (blx, bly)] = self.radii;
        let mut builder = PathBuilder::fill();
        builder.move_to(p(tlx, 0.));
        builder.line_to(p(w - trx, 0.));
        builder.cubic_bezier_to(p(w, tr_y), p(w - trx * (1. - K), 0.), p(w, tr_y * (1. - K)));
        builder.line_to(p(w, h - bry));
        builder.cubic_bezier_to(p(w - brx, h), p(w, h - bry * (1. - K)), p(w - brx * (1. - K), h));
        builder.line_to(p(blx, h));
        builder.cubic_bezier_to(p(0., h - bly), p(blx * (1. - K), h), p(0., h - bly * (1. - K)));
        builder.line_to(p(0., tly));
        builder.cubic_bezier_to(p(tlx, 0.), p(0., tly * (1. - K)), p(tlx * (1. - K), 0.));
        builder.close();
        builder.build().ok()
    }
}

/// The liquid bridge the goo filter draws between the bottom of `pill` and the top of `panel` while they are closer
/// than about the blur (`sigma`): its corners and the control points of its curved sides.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Neck {
    top: (f32, f32, f32),
    bottom: (f32, f32, f32),
    left: (f32, f32),
    right: (f32, f32),
}

fn neck(pill: &Shape, panel: &Shape, sigma: f32) -> Option<Neck> {
    let (above, below) = (pill.y + pill.h, panel.y);
    let gap = below - above;
    // Two blurred edges `gap` apart add up to the filter's alpha threshold (14 / 22) in the middle up to this gap.
    let reach = 0.95 * sigma;
    if gap <= 0. || gap >= reach {
        return None;
    }
    let (left, right) = (pill.x.max(panel.x), (pill.x + pill.w).min(panel.x + panel.w));
    // The neck starts half way into the corners, where they have curved in by 1 - cos 30° of their width.
    let inset = 1. - 0.75f32.sqrt();
    let ([_, _, br, bl], [tl, tr, _, _]) = (pill.radii, panel.radii);
    let y0 = above - bl.1.max(br.1) / 2.;
    let y1 = below + tl.1.max(tr.1) / 2.;
    let (t0, t1) = (
        (pill.x + bl.0 * inset).max(left),
        (pill.x + pill.w - br.0 * inset).min(right),
    );
    let (b0, b1) = (
        (panel.x + tl.0 * inset).max(left),
        (panel.x + panel.w - tr.0 * inset).min(right),
    );
    let full = (t1.min(b1) - t0.max(b0)) / 2.;
    if full <= 0. {
        return None;
    }
    let center = t0.max(b0) + full;
    let half = full * (1. - (gap / reach).powi(2));
    let mid = (above + below) / 2.;
    // A quadratic Bézier passes through (from + 2 control + to) / 4 half way along.
    let control =
        |from: (f32, f32), to: (f32, f32), x: f32| ((4. * x - from.0 - to.0) / 2., (4. * mid - from.1 - to.1) / 2.);
    Some(Neck {
        top: (y0, t0, t1),
        bottom: (y1, b0, b1),
        right: control((t1, y0), (b1, y1), center + half),
        left: control((b0, y1), (t0, y0), center - half),
    })
}

impl Neck {
    fn path(&self, origin: Point<Pixels>) -> Option<Path> {
        let p = |(x, y): (f32, f32)| point(origin.x + px(x), origin.y + px(y));
        let ((y0, t0, t1), (y1, b0, b1)) = (self.top, self.bottom);
        let mut builder = PathBuilder::fill();
        builder.move_to(p((t0, y0)));
        builder.line_to(p((t1, y0)));
        builder.curve_to(p((b1, y1)), p(self.right));
        builder.line_to(p((b0, y1)));
        builder.curve_to(p((t0, y0)), p(self.left));
        builder.close();
        builder.build().ok()
    }
}

struct State {
    open: bool,
    selected: SharedString,
    active: usize,
    value: Option<SharedString>,
    /// Whether Enter or Space went down on the trigger. GPUI clicks the focused element when the key goes up; a
    /// browser clicks a button only for a key that went down on it, so a key that picked an option in the list and
    /// moved the focus to the trigger does not click it.
    trigger_pressed: bool,
}

// Slots: the whole menu, the trigger and the list.
const CONTAINER: usize = 0;
const TRIGGER: usize = 1;
const LIST: usize = 2;

impl RenderOnce for GooeyMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let options = Rc::new(self.options);
        let width = self.width;
        let custom = self.trigger.is_some();
        let first = self
            .value
            .clone()
            .or(self.default_value.clone())
            .or_else(|| options.first().cloned())
            .unwrap_or_else(|| "Home".into());
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            open: self.default_open,
            active: options.iter().position(|option| *option == first).unwrap_or(0),
            selected: first.clone(),
            value: self.value.clone(),
            trigger_pressed: false,
        });
        state.update(cx, |state, _| {
            if state.value != self.value {
                if let Some(value) = &self.value {
                    state.selected = value.clone();
                    if let Some(index) = options.iter().position(|option| option == value) {
                        state.active = index;
                    }
                }
                state.value = self.value.clone();
            }
        });
        let open = self.open.unwrap_or(state.read(cx).open);
        let (selected, active) = {
            let state = state.read(cx);
            (state.selected.clone(), state.active)
        };
        let set_open: Setter = {
            let (state, controlled, on_change) = (state.clone(), self.open.is_some(), self.on_open_change.clone());
            Rc::new(move |value, window, cx| {
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.open = value;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(&value, window, cx);
                }
            })
        };
        // The trigger is a `<button>`, a tab stop; the list a `tabIndex={-1}` box that only a key moves the focus to.
        let trigger_focus = keyed_focus(window, cx, key(&id, "trigger-focus"), true);
        let list_focus = keyed_focus(window, cx, key(&id, "list-focus"), false);
        let trigger_visible = focus::is_focus_visible(&trigger_focus, window, cx);
        let list_visible = open && focus::is_focus_visible(&list_focus, window, cx);
        let choose: Choose = {
            let (state, options, on_select) = (state.clone(), options.clone(), self.on_select.clone());
            let (set_open, trigger_focus) = (set_open.clone(), trigger_focus.clone());
            Rc::new(move |index, from_key, window, cx| {
                if let Some(option) = options.get(index) {
                    state.update(cx, |state, cx| {
                        state.selected = option.clone();
                        state.active = index;
                        cx.notify();
                    });
                    if let Some(on_select) = &on_select {
                        on_select(&(option.clone(), index), window, cx);
                    }
                }
                set_open(false, window, cx);
                if from_key {
                    focus::focus_from_key(&trigger_focus, window, cx);
                } else {
                    window.focus(&trigger_focus, cx);
                }
            })
        };

        let measured = use_slots(window, cx, key(&id, "bounds"));
        // The size and corners of the trigger: EasyUI's pill, or the trigger given once it is measured.
        let geometry = if custom {
            measured.read(cx).get(TRIGGER).map(|bounds| {
                let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let r = self.trigger_radius;
                (w, h, fit_radii(w, h, [(r, r); 4]))
            })
        } else {
            Some((width, PILL_H, [(PILL_H / 2., PILL_H / 2.); 4]))
        };
        let (gw, gh, corners) = geometry.unwrap_or((width, PILL_H, [(PILL_H / 2., PILL_H / 2.); 4]));
        let count = options.len();
        let panel_height = count as f32 * ROW_H + PANEL_PAD * 2.;
        let panel_y = gh + GAP;
        let panel_x = match self.align {
            GooeyMenuAlign::Center => (gw - width) / 2.,
            GooeyMenuAlign::End => gw - width,
            GooeyMenuAlign::Start => 0.,
        };
        let total_height = panel_y + panel_height + 24.;
        let surface_left = panel_x.min(0.);
        let surface_width = gw.max(panel_x + width) - surface_left;

        let fill = if theme.is_dark() { theme.surface } else { gpui::black() };
        let surface = geometry.map(|_| {
            let (place, grow): (Transition, Transition) = if open {
                (DROP_SPRING.into(), Transition::from(GROW_SPRING).delay(0.05))
            } else {
                (SNAP_SPRING.into(), SNAP_SPRING.into())
            };
            let target = if open {
                [panel_x, panel_y, 1., 1.]
            } else {
                [0., 0., gw / width, gh / panel_height]
            };
            let radii_target = corners.map(|(x, y)| {
                if open {
                    (22., 22.)
                } else {
                    (x * width / gw, y * panel_height / gh)
                }
            });
            let mut values = [0.; 4];
            for (index, value) in target.into_iter().enumerate() {
                let transition = if index < 2 { place } else { grow };
                values[index] = motion::animate(window, cx, key_n(&id, "panel", index), value, transition);
            }
            let mut radii = [(0., 0.); 4];
            for (index, (x, y)) in radii_target.into_iter().enumerate() {
                radii[index] = (
                    motion::animate(window, cx, key_n(&id, "radius-x", index), x, place).max(0.),
                    motion::animate(window, cx, key_n(&id, "radius-y", index), y, place).max(0.),
                );
            }
            let [x, y, scale_x, scale_y] = values;
            let (scale_x, scale_y) = (scale_x.max(0.), scale_y.max(0.));
            let panel = Shape {
                x,
                y,
                w: width * scale_x,
                h: panel_height * scale_y,
                radii: fit_radii(width, panel_height, radii).map(|(rx, ry)| (rx * scale_x, ry * scale_y)),
            };
            let pill = Shape {
                x: 0.,
                y: 0.,
                w: gw,
                h: gh,
                radii: corners,
            };
            let sigma = 10f32.min(gw.min(gh) / 5.);
            let neck = neck(&pill, &panel, sigma);
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let origin = point(bounds.origin.x - px(surface_left), bounds.origin.y);
                    let paths = [
                        pill.path(origin),
                        panel.path(origin),
                        neck.and_then(|neck| neck.path(origin)),
                    ];
                    for path in paths.into_iter().flatten() {
                        window.paint_path(path, fill);
                    }
                },
            )
            .absolute()
            .top_0()
            .left(px(surface_left))
            .w(px(surface_width))
            .h(px(total_height))
        });

        // `focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--indicator-active)]
        // focus-visible:ring-[#3B82F6]`: Tailwind sorts the two colors by name, so the `var` one comes last and wins.
        let ring_color = cx.theme().indicator_active;
        let toggle = {
            let (set_open, state) = (set_open.clone(), state.clone());
            move |event: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                let pressed = state.update(cx, |state, _| std::mem::take(&mut state.trigger_pressed));
                if event.is_keyboard() && !pressed {
                    return;
                }
                set_open(!open, window, cx)
            }
        };
        let trigger = match self.trigger {
            Some(trigger) => div()
                .id(key(&id, "trigger"))
                .track_focus(&trigger_focus)
                .relative()
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .child(slot_probe(&measured, TRIGGER))
                .child(trigger)
                .on_click(toggle)
                .when(trigger_visible, |trigger| {
                    trigger.child(ring(px(self.trigger_radius), 2., ring_color))
                }),
            None => {
                let angle = motion::animate(
                    window,
                    cx,
                    key(&id, "chevron"),
                    if open { 180. } else { 0. },
                    CHEVRON_SPRING,
                );
                div()
                    .id(key(&id, "trigger"))
                    .track_focus(&trigger_focus)
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(width))
                    .h(px(PILL_H))
                    .rounded(px(PILL_H / 2.))
                    .px(px(22.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(toggle)
                    .child(
                        div()
                            .text_size(px(15.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xf4f4f4))
                            // `tracking-[0.1px]`
                            .child(TrackedText::px(selected.clone(), px(0.1))),
                    )
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(18.))
                            .stroke_width(2.5)
                            .color(rgb(0xcfcfcf))
                            .rotate(gpui::Radians(angle.to_radians())),
                    )
                    .when(trigger_visible, |trigger| {
                        trigger.child(ring(px(PILL_H / 2.), 2., ring_color))
                    })
            }
        };

        // The rows enter one after another once the panel has dropped, and leave from the last.
        let mut list = div()
            .id(key(&id, "list"))
            .track_focus(&list_focus)
            .absolute()
            .left(px(panel_x))
            .top(px(panel_y))
            .w(px(width))
            .py(px(PANEL_PAD))
            .flex()
            .flex_col()
            .child(slot_probe(&measured, LIST));
        for (index, option) in options.iter().enumerate() {
            let delay = if open {
                0.12 + index as f32 * 0.035
            } else {
                (count - 1 - index) as f32 * 0.015
            };
            let transition = Transition::from(if open { ROW_SPRING } else { SNAP_SPRING }).delay(delay);
            let shown = motion::animate_from(
                window,
                cx,
                key_n(&id, "row-shown", index),
                0.,
                if open { 1. } else { 0. },
                transition,
            );
            let y = motion::animate_from(
                window,
                cx,
                key_n(&id, "row-y", index),
                -10.,
                if open { 0. } else { -10. },
                transition,
            );
            let is_active = index == active;
            let hover = Hover::new(window, cx, key_n(&id, "row-hover", index), COLORS);
            let activeness = motion::animate(
                window,
                cx,
                key_n(&id, "row-active", index),
                if is_active { 1. } else { 0. },
                COLORS,
            );
            let custom_color = self.option_color.as_ref().and_then(|color| color(option, index));
            let color = match custom_color {
                Some(color) => hover.mix(color.text, color.hover),
                None => motion::mix_css(hover.mix(rgb(0xdcdcdc), rgb(0xffffff)), rgb(0xffffff), activeness),
            };
            let row_bg: Hsla = rgb(0x232323).into();
            let row = div()
                .id(key_n(&id, "row", index))
                .relative()
                .top(px(y))
                .mx(px(10.))
                .h(px(ROW_H))
                .flex()
                .flex_none()
                .items_center()
                .justify_between()
                .rounded(px(14.))
                .px(px(12.))
                .text_size(px(15.5))
                .text_color(color)
                .bg(row_bg.alpha(activeness.clamp(0., 1.)))
                .opacity(shown.clamp(0., 1.))
                .child(option.clone())
                .when(*option == selected, |row| {
                    row.child(div().size_1p5().rounded_full().bg(rgb(0x3b82f6)))
                });
            // `pointer-events: none` while closed.
            let row = if open {
                let on_hover = hover.listener();
                let (state, choose) = (state.clone(), choose.clone());
                row.cursor_pointer()
                    .on_hover(move |hovered, window, cx| {
                        on_hover(hovered, window, cx);
                        if *hovered {
                            state.update(cx, |state, cx| {
                                state.active = index;
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |_, window, cx| choose(index, false, window, cx))
            } else {
                row
            };
            list = list.child(row);
        }
        // `outline-none` keeps `index.css`'s outline of a `[tabindex]` element.
        if list_visible {
            list = list.child(focus::focus_visible(px(0.), cx.theme().indicator_active));
        }

        // A press outside the menu closes it.
        let outside = open.then(|| {
            let (measured, set_open) = (measured.clone(), set_open.clone());
            let (trigger_focus, list_focus) = (trigger_focus.clone(), list_focus.clone());
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let (measured, set_open) = (measured.clone(), set_open.clone());
                    let (trigger_focus, list_focus) = (trigger_focus.clone(), list_focus.clone());
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        let inside = [CONTAINER, LIST].into_iter().any(|slot| {
                            measured
                                .read(cx)
                                .get(slot)
                                .is_some_and(|bounds| bounds.contains(&event.position))
                        });
                        if !inside {
                            if list_focus.is_focused(window) {
                                trigger_focus.focus(window, cx);
                            }
                            set_open(false, window, cx);
                        }
                    });
                },
            )
            .absolute()
            .size_0()
        });

        let on_key = {
            let (state, set_open, choose) = (state.clone(), set_open.clone(), choose.clone());
            let (trigger_focus, list_focus) = (trigger_focus.clone(), list_focus.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if focus::modified_move(&event.keystroke) {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if !open {
                    if matches!(key, "enter" | "space" | "down") {
                        cx.stop_propagation();
                        set_open(true, window, cx);
                        focus::focus_from_key(&list_focus, window, cx);
                    }
                    return;
                }
                let step = |by: usize, cx: &mut App| {
                    if count > 0 {
                        state.update(cx, |state, cx| {
                            state.active = (state.active + by) % count;
                            cx.notify();
                        });
                    }
                };
                match key {
                    "escape" => {
                        set_open(false, window, cx);
                        focus::focus_from_key(&trigger_focus, window, cx);
                    }
                    "down" => {
                        focus::focus_from_key(&list_focus, window, cx);
                        step(1, cx);
                    }
                    "up" => {
                        focus::focus_from_key(&list_focus, window, cx);
                        step(count.saturating_sub(1), cx);
                    }
                    // On the trigger, the keys click it (GPUI on the key's release), which closes the menu.
                    "enter" | "space" if trigger_focus.is_focused(window) => {
                        state.update(cx, |state, _| state.trigger_pressed = true);
                        return;
                    }
                    "enter" | "space" => {
                        let active = state.read(cx).active;
                        choose(active, true, window, cx);
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }
        };

        let menu = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .when(!custom, |menu| menu.w(px(width)))
            .on_key_down(on_key)
            .child(slot_probe(&measured, CONTAINER))
            .child(
                div()
                    .relative()
                    .when(!custom, |inner| inner.w(px(width)).h(px(total_height)))
                    .children(surface)
                    .child(trigger)
                    .child(list),
            )
            .children(outside);
        // `inline-flex` with `width: fit-content` around a given trigger: as wide as the trigger, at the start of its
        // line. A GPUI `div` in a block takes the block's width, and a flex row gives it its content's.
        div().flex().child(menu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(y: f32, w: f32, h: f32, r: f32) -> Shape {
        Shape {
            x: 0.,
            y,
            w,
            h,
            radii: [(r, r); 4],
        }
    }

    #[test]
    fn neck_narrows_and_breaks_as_the_panel_drops() {
        let pill = rect(0., W, PILL_H, PILL_H / 2.);
        // Where the right side is narrowest, half way along it.
        let half_width = |gap: f32| {
            let neck = neck(&pill, &rect(PILL_H + gap, W, 284., 22.), 10.)?;
            Some((neck.top.2 + 2. * neck.right.0 + neck.bottom.2) / 4.)
        };
        assert!(half_width(-4.).is_none());
        let (near, far) = (half_width(2.).unwrap(), half_width(8.).unwrap());
        assert!(near > far);
        // EasyUI's 12px gap at rest is too wide for the blur to bridge.
        assert!(half_width(GAP).is_none());
    }

    #[test]
    fn overlapping_radii_shrink_together() {
        assert_eq!(fit_radii(44., 44., [(30., 30.); 4]), [(22., 22.); 4]);
        assert_eq!(fit_radii(156., 44., [(12., 12.); 4]), [(12., 12.); 4]);
    }
}
