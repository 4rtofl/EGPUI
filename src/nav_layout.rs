//! What the navigation components share: framer-motion's `layoutId` (an element that glides from where it was drawn
//! to where it is drawn now), and Tailwind's `transition-colors` on hover. GPUI 0.2.2 has neither: an element's
//! bounds are only known once it is laid out, so they are measured each frame and used the next.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use std::f32::consts::PI;

use gpui::{
    App, Bounds, ClickEvent, Div, ElementId, Entity, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyboardButton, MouseButton, Path, PathBuilder, Pixels, Point, ScrollHandle, Stateful, Styled, Window, canvas,
    point, px, size,
};

use crate::motion::{self, Easing, Transition, Tween};

/// A key for a value of the component `id`, named `name`.
pub(crate) fn key(id: &ElementId, name: &str) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.to_owned().into())
}

/// A key for the `n`th value of the component `id` named `name`.
pub(crate) fn key_n(id: &ElementId, name: &str, n: usize) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), format!("{name}-{n}").into())
}

/// The focus handle of the element of `key`, kept while it is drawn.
pub(crate) fn use_focus(window: &mut Window, cx: &mut App, key: ElementId) -> FocusHandle {
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// The focus handle of a tab stop (a `<button>`, an `<a href>`) of `key`, kept while it is drawn. Give it to the
/// element's `track_focus`, unless the element is disabled.
pub(crate) fn use_tab_stop(window: &mut Window, cx: &mut App, key: ElementId) -> FocusHandle {
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

/// Focuses `handle` from the handler of `click`: `:focus-visible` when a key made the click, not a mouse.
pub(crate) fn focus_after_click(handle: &FocusHandle, click: &ClickEvent, window: &mut Window, cx: &mut App) {
    if click.is_keyboard() {
        crate::focus::focus_from_key(handle, window, cx);
    } else {
        window.focus(handle);
    }
}

/// Whether `click` is one a browser makes on a link: a mouse click or Enter. Space scrolls the page instead.
pub(crate) fn is_link_click(click: &ClickEvent) -> bool {
    !matches!(click, ClickEvent::Keyboard(click) if click.button == KeyboardButton::Space)
}

/// Tailwind's `ring-<width>` in `color`, around a box with corners of `radius`: a `box-shadow` of `width` right
/// outside the box. Put it last in a parent of the box's size, as [`crate::focus::outline`].
pub(crate) fn ring(radius: Pixels, width: f32, color: Hsla) -> Div {
    crate::focus::outline(radius, width, 0., color)
}

/// Where elements were drawn in the last frame, by slot.
#[derive(Default)]
pub(crate) struct Measured {
    bounds: HashMap<usize, Bounds<Pixels>>,
}

impl Measured {
    /// The bounds the element of `slot` was drawn in.
    pub(crate) fn get(&self, slot: usize) -> Option<Bounds<Pixels>> {
        self.bounds.get(&slot).copied()
    }

    /// The bounds of `slot` relative to those of `origin`.
    pub(crate) fn relative(&self, slot: usize, origin: usize) -> Option<Bounds<Pixels>> {
        let (bounds, origin) = (self.get(slot)?, self.get(origin)?);
        Some(Bounds {
            origin: bounds.origin - origin.origin,
            size: bounds.size,
        })
    }
}

/// The bounds measured for the component of `key`, kept while it is drawn.
pub(crate) fn use_measured(window: &mut Window, cx: &mut App, key: ElementId) -> Entity<Measured> {
    window.use_keyed_state(key, cx, |_, _| Measured::default())
}

/// An element that fills its parent (which must be `relative`) and records the parent's bounds in `measured` under
/// `slot`. When they change, the view is drawn again.
pub(crate) fn measure(measured: &Entity<Measured>, slot: usize) -> impl IntoElement {
    let measured = measured.clone();
    canvas(
        move |bounds, _, cx| {
            measured.update(cx, |measured, cx| {
                if measured.bounds.insert(slot, bounds) != Some(bounds) {
                    cx.notify();
                }
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// [`measure`] for an element inside the element `scroll` tracks: records its bounds as they would be unscrolled, so
/// that adding `scroll`'s offset gives where it is this frame, whatever it was scrolled since.
pub(crate) fn measure_in(measured: &Entity<Measured>, slot: usize, scroll: &ScrollHandle) -> impl IntoElement {
    let (measured, scroll) = (measured.clone(), scroll.clone());
    canvas(
        move |bounds, _, cx| {
            let bounds = Bounds {
                origin: bounds.origin - scroll.offset(),
                size: bounds.size,
            };
            measured.update(cx, |measured, cx| {
                if measured.bounds.insert(slot, bounds) != Some(bounds) {
                    cx.notify();
                }
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// framer-motion's `layoutId`: bounds that move to `target` with `transition` when it changes. The first frame they
/// are drawn, they are `target`.
pub(crate) fn animate_bounds(
    window: &mut Window,
    cx: &mut App,
    key: &ElementId,
    target: Bounds<Pixels>,
    transition: impl Into<Transition>,
) -> Bounds<Pixels> {
    let transition = transition.into();
    let mut value = |name: &str, target: Pixels| {
        px(motion::animate(
            window,
            cx,
            self::key(key, name),
            f32::from(target),
            transition,
        ))
    };
    let (x, y) = (value("x", target.origin.x), value("y", target.origin.y));
    let (width, height) = (value("w", target.size.width), value("h", target.size.height));
    Bounds {
        origin: point(x, y),
        size: size(width, height),
    }
}

/// Whether an element is hovered, and its progress from 0 (not) to 1 (hovered) along a transition.
pub(crate) struct Hover {
    state: Entity<bool>,
    /// Whether the pointer is over the element.
    pub(crate) hovered: bool,
    /// From 0 to 1, moving along the transition.
    pub(crate) progress: f32,
}

impl Hover {
    /// The hover of the element of `key`, moving with `transition`.
    pub(crate) fn new(window: &mut Window, cx: &mut App, key: ElementId, transition: impl Into<Transition>) -> Self {
        let state = window.use_keyed_state(self::key(&key, "hovered"), cx, |_, _| false);
        let hovered = *state.read(cx);
        let progress = motion::animate(
            window,
            cx,
            self::key(&key, "hover"),
            if hovered { 1. } else { 0. },
            transition,
        );
        Self {
            state,
            hovered,
            progress,
        }
    }

    /// The hover of the element of `key`, moving as Tailwind's `transition-colors`.
    pub(crate) fn colors(window: &mut Window, cx: &mut App, key: ElementId) -> Self {
        Self::new(window, cx, key, Tween::TAILWIND)
    }

    /// `a` when not hovered and `b` when hovered, mixed as a CSS `transition`.
    pub(crate) fn mix(&self, a: impl Into<Hsla>, b: impl Into<Hsla>) -> Hsla {
        motion::mix_css(a, b, self.progress)
    }

    /// The listener for the element's `on_hover`.
    pub(crate) fn listener(&self) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        let state = self.state.clone();
        move |hovered, _, cx| {
            state.update(cx, |state, cx| {
                if *state != *hovered {
                    *state = *hovered;
                    cx.notify();
                }
            });
        }
    }
}

/// A capsule (an element with `rounded-full`) `length` long and `thickness` thick, centered on `center` and turned
/// by `angle` radians: for an element that CSS rotates, which a GPUI div cannot be.
pub(crate) fn capsule(center: Point<Pixels>, length: f32, thickness: f32, angle: f32) -> Option<Path<Pixels>> {
    let radius = thickness / 2.;
    let half = (length / 2. - radius).max(0.);
    let (sin, cos) = angle.sin_cos();
    let turned = |x: f32, y: f32| point(center.x + px(x * cos - y * sin), center.y + px(x * sin + y * cos));
    const STEPS: usize = 10;
    let mut points = Vec::with_capacity(2 * (STEPS + 1));
    for (end, start) in [(half, -PI / 2.), (-half, PI / 2.)] {
        for step in 0..=STEPS {
            let a = start + PI * step as f32 / STEPS as f32;
            points.push(turned(end + radius * a.cos(), radius * a.sin()));
        }
    }
    let mut builder = PathBuilder::fill();
    builder.add_polygon(&points, true);
    builder.build().ok()
}

/// framer-motion's `AnimatePresence mode="wait"` around one child keyed by `current`: the child to draw, its
/// progress from 0 (hidden) to 1 (shown), and whether it is leaving. When `current` changes, the child drawn leaves
/// before the next one enters (both with `transition`). `child_key` gives the key of each child's motion.
pub(crate) fn presence_wait<K: Clone + PartialEq + 'static>(
    window: &mut Window,
    cx: &mut App,
    key: &ElementId,
    current: Option<K>,
    child_key: impl Fn(&K) -> ElementId,
    transition: impl Into<Transition>,
) -> Option<(K, f32, bool)> {
    presence_wait_from(window, cx, key, current, child_key, transition, true)
}

/// [`presence_wait`] with `AnimatePresence`'s `initial`: when false, the child drawn the first frame is shown at
/// once.
pub(crate) fn presence_wait_from<K: Clone + PartialEq + 'static>(
    window: &mut Window,
    cx: &mut App,
    key: &ElementId,
    current: Option<K>,
    child_key: impl Fn(&K) -> ElementId,
    transition: impl Into<Transition>,
    initial: bool,
) -> Option<(K, f32, bool)> {
    let transition = transition.into();
    let mut first = false;
    let state = window.use_keyed_state(self::key(key, "presence"), cx, |_, _| {
        first = true;
        None::<K>
    });
    let mut drawn = None;
    if let Some(leaving) = state.read(cx).clone().filter(|shown| Some(shown) != current.as_ref())
        && let Some(progress) = motion::presence(window, cx, child_key(&leaving), false, transition)
    {
        drawn = Some((leaving, progress, true));
    }
    if drawn.is_none()
        && let Some(current) = current
    {
        if first && !initial {
            motion::animate_from(window, cx, child_key(&current), 1., 1., transition);
        }
        let progress = motion::presence(window, cx, child_key(&current), true, transition).unwrap_or(0.);
        drawn = Some((current, progress, false));
    }
    let shown = drawn.as_ref().map(|(child, _, _)| child.clone());
    state.update(cx, |state, _| *state = shown);
    drawn
}

/// Whether the pointer is pressed on an element, for framer-motion's `whileTap`: pressed from a mouse down on it to
/// the mouse up, wherever that is.
pub(crate) struct Press {
    state: Entity<bool>,
    /// Whether the element is pressed.
    pub(crate) pressed: bool,
}

impl Press {
    /// Whether the element of `key` is pressed.
    pub(crate) fn new(window: &mut Window, cx: &mut App, key: ElementId) -> Self {
        let state = window.use_keyed_state(self::key(&key, "pressed"), cx, |_, _| false);
        let pressed = *state.read(cx);
        Self { state, pressed }
    }

    /// `element` with the listeners that keep this up to date.
    pub(crate) fn listen(&self, element: Stateful<Div>) -> Stateful<Div> {
        let set = |state: Entity<bool>, pressed: bool| {
            move |_: &gpui::MouseUpEvent, _: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    if *state != pressed {
                        *state = pressed;
                        cx.notify();
                    }
                })
            }
        };
        let down = self.state.clone();
        element
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down.update(cx, |state, cx| {
                    *state = true;
                    cx.notify();
                })
            })
            .on_mouse_up(MouseButton::Left, set(self.state.clone(), false))
            .on_mouse_up_out(MouseButton::Left, set(self.state.clone(), false))
    }
}

/// A smooth scroll of a [`ScrollHandle`] under way, as the browser's `behavior: "smooth"`.
pub(crate) struct SmoothScroll {
    from: f32,
    to: f32,
    started: Instant,
    last: f32,
}

/// The smooth scroll of the component of `key`, kept while it is drawn.
pub(crate) fn use_smooth_scroll(window: &mut Window, cx: &mut App, key: ElementId) -> Entity<Option<SmoothScroll>> {
    window.use_keyed_state(key, cx, |_, _| None)
}

/// How far `scroll` is scrolled down, and how far it can be.
pub(crate) fn scroll_top(scroll: &ScrollHandle) -> (f32, f32) {
    (-f32::from(scroll.offset().y), f32::from(scroll.max_offset().height))
}

// Browsers do not specify a smooth scroll's timing; Chrome's takes about this long for a short distance.
const SMOOTH_SCROLL: Tween = Tween::new(0.45, Easing::EASE_IN_OUT);

/// Starts scrolling `scroll` smoothly until it is scrolled `top` down (clamped to what it can scroll).
pub(crate) fn scroll_smoothly(state: &Entity<Option<SmoothScroll>>, scroll: &ScrollHandle, top: f32, cx: &mut App) {
    let (from, max) = scroll_top(scroll);
    state.update(cx, |state, cx| {
        *state = Some(SmoothScroll {
            from,
            to: top.clamp(0., max),
            started: Instant::now(),
            last: from,
        });
        cx.notify();
    });
}

/// Moves a smooth scroll under way on, from a component's render (before the scrolled element is laid out). A scroll
/// by the user meanwhile stops it.
pub(crate) fn step_smooth_scroll(
    window: &mut Window,
    cx: &mut App,
    state: &Entity<Option<SmoothScroll>>,
    scroll: &ScrollHandle,
) {
    let (now, _) = scroll_top(scroll);
    state.update(cx, |state, _| {
        let Some(smooth) = state else { return };
        if (now - smooth.last).abs() > 0.5 {
            *state = None;
            return;
        }
        let t = smooth.started.elapsed().as_secs_f32() / SMOOTH_SCROLL.duration;
        let top = motion::lerp(smooth.from, smooth.to, SMOOTH_SCROLL.easing.apply(t));
        let x = scroll.offset().x;
        scroll.set_offset(point(x, px(-top)));
        smooth.last = top;
        if t >= 1. {
            *state = None;
        } else {
            window.request_animation_frame();
        }
    });
}

/// How far an element is moved down to act as CSS's `position: sticky; top: <top>` in the element `scroll` tracks:
/// `measured` holds its laid-out place in `slot` (measured with [`measure_in`]).
pub(crate) fn sticky_offset(measured: &Measured, slot: usize, scroll: &ScrollHandle, top: f32) -> f32 {
    measured.get(slot).map_or(0., |place| {
        let now = place.top() + scroll.offset().y;
        f32::from(scroll.bounds().top() + px(top) - now).max(0.)
    })
}

/// `child`, drawn after the rest of the window (as CSS's `z-index` above its siblings) and clipped to `mask`, as
/// the element it sticks in clips it.
pub(crate) fn on_top(mask: Bounds<Pixels>, child: impl IntoElement) -> impl IntoElement {
    gpui::deferred(Clip {
        mask,
        child: child.into_any_element(),
    })
}

struct Clip {
    mask: Bounds<Pixels>,
    child: gpui::AnyElement,
}

impl IntoElement for Clip {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl gpui::Element for Clip {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = gpui::ContentMask { bounds: self.mask };
        window.with_content_mask(Some(mask), |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = gpui::ContentMask { bounds: self.mask };
        window.with_content_mask(Some(mask), |window| self.child.paint(window, cx));
    }
}

/// CSS's `position: fixed` at `position` in the window: `child` is drawn there over everything else.
pub(crate) fn fixed(position: Point<Pixels>, child: impl IntoElement) -> impl IntoElement {
    gpui::deferred(gpui::ParentElement::child(gpui::anchored().position(position), child))
}

type KeyHandler = Rc<dyn Fn(&gpui::Keystroke, &mut Window, &mut App) + 'static>;

struct WindowKeys {
    handler: Rc<RefCell<Option<KeyHandler>>>,
    _subscription: gpui::Subscription,
}

/// A `keydown` listener on the browser's `window`: `handler` gets the keys pressed in this window while the
/// element of `key` is drawn, wherever the focus is (GPUI's key listeners only get the keys of the focused element
/// and its parents).
pub(crate) fn on_window_key(
    window: &mut Window,
    cx: &mut App,
    key: ElementId,
    handler: impl Fn(&gpui::Keystroke, &mut Window, &mut App) + 'static,
) {
    let this_window = window.window_handle();
    let keys = window.use_keyed_state(key, cx, |_, cx| {
        let handler: Rc<RefCell<Option<KeyHandler>>> = Rc::default();
        let current = handler.clone();
        let app: &mut App = cx;
        let subscription = app.observe_keystrokes(move |event, window, cx| {
            if window.window_handle() != this_window {
                return;
            }
            let handler = current.borrow().clone();
            if let Some(handler) = handler {
                handler(&event.keystroke, window, cx);
            }
        });
        WindowKeys {
            handler,
            _subscription: subscription,
        }
    });
    *keys.read(cx).handler.borrow_mut() = Some(Rc::new(handler));
}

struct Glide {
    owner: usize,
    offset: Point<Pixels>,
}

/// framer-motion's `layoutId` for an element drawn inside the element it belongs to (measured in the slot `owner`):
/// when it moves to another owner, it glides there from where it was drawn; when only its owner moves (the layout
/// changes), it moves with it. The offset to draw it at, from its place in its owner.
pub(crate) fn glide(
    window: &mut Window,
    cx: &mut App,
    name: &ElementId,
    owner: usize,
    measured: &Entity<Measured>,
    transition: impl Into<Transition>,
) -> Point<Pixels> {
    let transition = transition.into();
    let state = window.use_keyed_state(key(name, "glide"), cx, |_, _| Glide {
        owner,
        offset: Point::default(),
    });
    let (from, offset) = {
        let state = state.read(cx);
        (state.owner, state.offset)
    };
    let start = if from == owner {
        Point::default()
    } else {
        let measured = measured.read(cx);
        match (measured.get(from), measured.get(owner)) {
            (Some(from), Some(to)) => from.origin + offset - to.origin,
            _ => Point::default(),
        }
    };
    // A new owner starts new motions (keyed by the owner) from where the element was.
    let x = motion::animate_from(
        window,
        cx,
        key_n(name, "glide-x", owner),
        f32::from(start.x),
        0.,
        transition,
    );
    let y = motion::animate_from(
        window,
        cx,
        key_n(name, "glide-y", owner),
        f32::from(start.y),
        0.,
        transition,
    );
    let offset = point(px(x), px(y));
    state.update(cx, |state, _| {
        state.owner = owner;
        state.offset = offset;
    });
    offset
}
