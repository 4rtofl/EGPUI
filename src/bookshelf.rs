//! EasyUI's Bookshelf (<https://easyui.site/components/bookshelf>).
//!
//! ## Differences from EasyUI
//!
//! - The books are CSS 3D in EasyUI. Here every book is drawn on one `canvas` over the shelf, its faces put through
//!   the same transforms, and painted so that a face lying wholly behind another's plane goes first. They are drawn
//!   without perspective, as browsers draw EasyUI's: its slot's `perspective` does not reach the book, whose
//!   containing block is the slot's positioned child. The book that is hovered or open is painted last, as its `z-index` lifts it.
//! - GPUI cannot turn text. The spine's title (`writing-mode: vertical-rl`) is a picture of the turned line that
//!   resvg draws, in the box around where the spine shows it: a book turned out of the screen's plane squeezes the
//!   title instead of slanting it. Text on a turned cover keeps its place but stays level, at the size of the cover's
//!   narrower drawn side, with its `tracking`. `ui-serif` is Georgia; resvg finds only the system's
//!   fonts, so a Sans or Mono spine's title is in the system's sans or mono, not Geist or JetBrains Mono.
//! - `coverImage` is not offered: GPUI cannot turn an image. Covers are EasyUI's generated ones.
//! - The open book's title in the details has its `tracking-[-0.025em]` when it fits on one line; a longer title
//!   wraps without it, as `TrackedText` draws one line.
//! - A dimmed book's faces are each drawn at 38%, not as one layer at 38%.
//! - The details' `blur(4px)` in and out is not drawn, and the buttons' `active:scale-[0.97]` is their text drawn
//!   0.97 times as large.
//! - The open book is brought to the middle of a shelf wider than its place at once, not with smooth scrolling.
//! - `ariaLabel`, `className` and `prefers-reduced-motion` are not offered.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, RenderOnce, Rgba, ScrollHandle, SharedString, Styled, Subscription, Window, canvas, div,
    point, prelude::*, px, relative,
};

use crate::card_canvas::{
    Align, Camera, Face, Lettering, P2, Scene3, Text, Transform3, clip_convex, ellipse, fill_outside, gradient_strips,
    hex, hexa, indexed_key, key, lettered_width, repeating_bands, rounded_rect, text_picture, truncate_lettered,
};
use crate::focus::{focus_from_key, focus_visible, is_focus_visible, keyed_focus, outline};
use crate::motion::{self, Easing, Spring, Transition, Tween};
use crate::tailwind::{
    AMBER_400, NEUTRAL_50, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_700,
    NEUTRAL_800, NEUTRAL_900, TailwindText,
};
use crate::text::TrackedText;
use crate::theme::{ActiveTheme, gaussian_shadow, shadow};
use {crate::layout, crate::layout::measure};

/// The typeface on a book's cover and spine (`type`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookTypeface {
    /// For classics.
    Serif,
    /// For modern titles.
    Sans,
    /// For technical ones.
    Mono,
}

/// One book on a [`Bookshelf`] (`BookItem`).
#[derive(Clone, Debug)]
pub struct BookItem {
    /// Tells the book apart from the others.
    pub id: SharedString,
    /// The title on the spine, the cover and the title page.
    pub title: SharedString,
    /// The author.
    pub author: SharedString,
    /// The cover's and the spine's color.
    pub color: Hsla,
    /// The text's color on the cover; without it, dark on light covers and white on dark ones.
    pub ink: Option<Hsla>,
    /// A rough page count: thicker books get thicker spines.
    pub pages: Option<u32>,
    /// The year, on the title page and in the details.
    pub year: Option<SharedString>,
    /// The line in the details.
    pub description: Option<SharedString>,
    /// 0 to 5.
    pub rating: Option<f32>,
    /// The tags in the details.
    pub tags: Vec<SharedString>,
    /// The typeface; without it, one is picked per book (`type`).
    pub typeface: Option<BookTypeface>,
}

impl BookItem {
    /// A book with its id, title, author and color.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        author: impl Into<SharedString>,
        color: impl Into<Hsla>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            author: author.into(),
            color: color.into(),
            ink: None,
            pages: None,
            year: None,
            description: None,
            rating: None,
            tags: Vec::new(),
            typeface: None,
        }
    }

    /// The text's color on the cover (`ink`).
    pub fn ink(mut self, ink: impl Into<Hsla>) -> Self {
        self.ink = Some(ink.into());
        self
    }

    /// A rough page count (`pages`).
    pub fn pages(mut self, pages: u32) -> Self {
        self.pages = Some(pages);
        self
    }

    /// The year (`year`).
    pub fn year(mut self, year: impl Into<SharedString>) -> Self {
        self.year = Some(year.into());
        self
    }

    /// The line in the details (`description`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The rating, 0 to 5 (`rating`).
    pub fn rating(mut self, rating: f32) -> Self {
        self.rating = Some(rating);
        self
    }

    /// The tags (`tags`).
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }

    /// The typeface (`type`).
    pub fn typeface(mut self, typeface: BookTypeface) -> Self {
        self.typeface = Some(typeface);
        self
    }
}

/// Closes the open book, for the buttons of [`Bookshelf::actions`] (`close`).
#[derive(Clone)]
pub struct CloseBook(Rc<WindowFn>);

type WindowFn = dyn Fn(&mut Window, &mut App);
type SetOpen = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;

impl CloseBook {
    /// Closes the open book.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        (self.0)(window, cx);
    }
}

type OpenHandler = Rc<dyn Fn(&Option<BookItem>, &mut Window, &mut App)>;
type ReadHandler = Rc<dyn Fn(&BookItem, &mut Window, &mut App)>;
type Actions = Rc<dyn Fn(&BookItem, CloseBook) -> AnyElement>;

/// A shelf of 3D books: hovering a book slides it out and turns its cover toward the viewer while its neighbours
/// part; a click turns it to face the viewer, swings the cover open onto the title page, and shows its details
/// underneath. ← → move between books, Enter opens, Escape or a click outside closes.
///
/// ```no_run
/// use egpui::{BookItem, Bookshelf};
/// # fn view() -> impl gpui::IntoElement {
/// Bookshelf::new(
///     "books",
///     [BookItem::new("walden", "Walden", "Henry David Thoreau", gpui::rgb(0x7a8f78)).pages(340)],
/// )
/// # }
/// ```
#[derive(IntoElement)]
pub struct Bookshelf {
    id: ElementId,
    books: Vec<BookItem>,
    open_id: Option<Option<SharedString>>,
    on_open_change: Option<OpenHandler>,
    on_read: Option<ReadHandler>,
    actions: Option<Actions>,
}

impl Bookshelf {
    /// A shelf of `books`. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>, books: impl IntoIterator<Item = BookItem>) -> Self {
        Self {
            id: id.into(),
            books: books.into_iter().collect(),
            open_id: None,
            on_open_change: None,
            on_read: None,
            actions: None,
        }
    }

    /// The id of the open book, or `None`, from the parent (`openId`).
    pub fn open_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.open_id = Some(id.map(Into::into));
        self
    }

    /// Runs `handler` with the book to open, or `None` to close it, each time that changes (`onOpenChange`).
    pub fn on_open_change(mut self, handler: impl Fn(&Option<BookItem>, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the open book when its "Read" button is clicked (`onRead`).
    pub fn on_read(mut self, handler: impl Fn(&BookItem, &mut Window, &mut App) + 'static) -> Self {
        self.on_read = Some(Rc::new(handler));
        self
    }

    /// The buttons under the open book's details, in place of "Read" and "Close" (`actions`).
    pub fn actions(mut self, actions: impl Fn(&BookItem, CloseBook) -> AnyElement + 'static) -> Self {
        self.actions = Some(Rc::new(actions));
        self
    }
}

/* ---------------------------------- Helpers ---------------------------------- */

const EASE_OUT: Easing = Easing::CubicBezier(0.23, 1., 0.32, 1.);
const SERIF: &str = "Georgia";

/// The 32-bit FNV-1a hash of `s`'s UTF-16 code units, as EasyUI's `hash`.
fn hash(s: &str) -> u32 {
    s.encode_utf16()
        .fold(2166136261u32, |h, unit| (h ^ unit as u32).wrapping_mul(16777619))
}

/// Dark ink on light covers and white on dark ones (`inkFor`).
fn ink_for(color: Hsla) -> Hsla {
    let c = Rgba::from(color);
    let lin = |v: f32| {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
    if luminance > 0.4 { hex(0x1a1713) } else { hex(0xffffff) }
}

fn typeface_of(book: &BookItem) -> BookTypeface {
    book.typeface
        .unwrap_or([BookTypeface::Serif, BookTypeface::Sans, BookTypeface::Mono][(hash(&book.id) % 3) as usize])
}

/// The sizes of the shelf for a root `width` px wide.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Geometry {
    s: f32,
    w: f32,
    h: f32,
    gap: f32,
}

impl Geometry {
    fn new(width: f32) -> Self {
        let s = (width / 560.).clamp(0.78, 1.08);
        Self {
            s,
            w: (132. * s).round(),
            h: (192. * s).round(),
            gap: (6. * s).round(),
        }
    }

    /// A book's thickness and height.
    fn book(&self, book: &BookItem) -> (f32, f32) {
        let thickness = match book.pages {
            Some(pages) => (pages as f32 / 10.).clamp(26., 58.),
            None => 28. + (hash(&book.id) % 22) as f32,
        };
        let height = self.h * (0.9 + (hash(&format!("{}h", book.id)) % 12) as f32 / 100.);
        ((thickness * self.s).round(), height.round())
    }

    /// `fs`: a font size scaled with the shelf, to a tenth of a px.
    fn fs(&self, n: f32) -> f32 {
        (n * self.s * 10.).round() / 10.
    }
}

/// How far a book moves aside while its neighbour `hover` is hovered (`spreadX`).
fn spread_x(i: usize, hover: Option<usize>, any_open: bool, s: f32) -> f32 {
    let Some(hover) = hover.filter(|h| !any_open && *h != i) else {
        return 0.;
    };
    let amount = match i.abs_diff(hover) {
        1 => 36.,
        2 => 15.,
        3 => 5.,
        _ => 0.,
    };
    if i < hover { -amount * s } else { amount * s }
}

/// Where a book is held: on the shelf, slid out and turned, or facing the viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    Rest,
    Hover,
    Open,
}

/// The book's offset and turn for `pose`: x, y, z, rotateY.
fn pose_target(pose: Pose, w: f32) -> [f32; 4] {
    match pose {
        Pose::Rest => [0., 0., -w / 2., 90.],
        Pose::Hover => [w * 0.2, -8., -w / 2. + 74., 38.],
        Pose::Open => [w / 2., -14., -w / 2. + 90., 0.],
    }
}

/// The springs for x and for the other values (`rootT`).
fn pose_transitions(pose: Pose, closing: bool) -> (Transition, Transition) {
    match pose {
        Pose::Open => (
            Transition::from(Spring::from_duration(0.7, 0.06)).delay(0.4),
            Spring::from_duration(0.62, 0.1).into(),
        ),
        Pose::Hover => (
            Spring::from_duration(0.5, 0.16).into(),
            Spring::from_duration(0.5, 0.16).into(),
        ),
        Pose::Rest => (
            Spring::from_duration(0.55, 0.06).into(),
            Transition::from(Spring::from_duration(0.6, 0.08)).delay(if closing { 0.3 } else { 0. }),
        ),
    }
}

/// Lines of `text` that fit in `max` px, broken between words.
fn wrap(window: &mut Window, text: &Text, lettering: Lettering, max: f32) -> Vec<SharedString> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        let fits = lettered_width(
            window,
            &Text {
                text: candidate.clone().into(),
                ..text.clone()
            },
            lettering,
        ) <= max;
        if fits || line.is_empty() {
            line = candidate;
        } else {
            lines.push(std::mem::take(&mut line).into());
            line = word.to_string();
        }
    }
    if !line.is_empty() {
        lines.push(line.into());
    }
    lines
}

/* ----------------------------------- State ----------------------------------- */

#[derive(Default)]
struct ShelfState {
    inner_open: Option<SharedString>,
    hover: Option<usize>,
    hover_ticket: u64,
    focus_index: usize,
    /// Whether the mouse gave a slot the focus: it does not match `:focus-visible`. Cleared when the shelf loses it.
    by_mouse: bool,
    prev_open: Option<SharedString>,
    /// The details panels shown and still leaving, newest last, and whether each was there from the first frame.
    panels: Vec<(SharedString, bool)>,
    centered_for: Option<usize>,
}

#[derive(Default)]
struct Listeners {
    _keys: Option<Subscription>,
    close: Rc<std::cell::RefCell<Option<CloseBook>>>,
}

fn update(state: &Entity<ShelfState>, cx: &mut App, change: impl FnOnce(&mut ShelfState)) {
    state.update(cx, |state, cx| {
        change(state);
        cx.notify();
    });
}

/// What the canvas needs to draw one book.
struct BookDraw {
    book: BookItem,
    bounds: Entity<Option<Bounds<Pixels>>>,
    thickness: f32,
    height: f32,
    pose: [f32; 4],
    cover: f32,
    title_page: f32,
    alpha: f32,
    on_top: bool,
    /// The slot's `focus-visible:ring-2` and the page's outline over it, when a key moved the focus to it.
    ring: Option<(Hsla, Hsla)>,
}

impl RenderOnce for Bookshelf {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let books = Rc::new(std::mem::take(&mut self.books));
        let count = books.len();
        let dark = cx.theme().is_dark();
        let (sans, mono) = (cx.theme().font_sans.clone(), cx.theme().font_mono.clone());
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| ShelfState::default());
        let scroll = window
            .use_keyed_state(key(&id, "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let handles: Vec<FocusHandle> = (0..count)
            .map(|i| keyed_focus(window, cx, indexed_key(&id, "focus", i), false))
            .collect();
        let slot_bounds: Vec<Entity<Option<Bounds<Pixels>>>> = (0..count)
            .map(|i| window.use_keyed_state(indexed_key(&id, "slot", i), cx, |_, _| None))
            .collect();

        let (root_bounds, root_probe) = measure(window, cx, key(&id, "root"));
        let geo = Geometry::new(root_bounds.map_or(640., |b| f32::from(b.size.width).round()));

        let open = match &self.open_id {
            Some(open) => open.clone(),
            None => state.read(cx).inner_open.clone(),
        };
        let open_index = open.as_ref().and_then(|open| books.iter().position(|b| &b.id == open));
        let focused = handles.iter().position(|h| h.is_focused(window));
        let (hover, by_mouse, prev_open, centered_for) = {
            let s = state.read(cx);
            (
                s.hover.filter(|h| *h < count),
                s.by_mouse,
                s.prev_open.clone(),
                s.centered_for,
            )
        };
        // `onFocus`: `kbdFocus` is the slot focused by a key, which `:focus-visible` matches.
        let kbd_focus = focused.filter(|i| !by_mouse && is_focus_visible(&handles[*i], window, cx));
        if let Some(focused) = focused {
            state.update(cx, |s, _| s.focus_index = focused);
        } else if by_mouse {
            state.update(cx, |s, _| s.by_mouse = false);
        }
        // The roving `tabIndex`: only the last focused slot is a tab stop.
        let focus_index = state.read(cx).focus_index.min(count.saturating_sub(1));
        let handles: Vec<FocusHandle> = handles
            .into_iter()
            .enumerate()
            .map(|(i, handle)| handle.tab_stop(i == focus_index))
            .collect();
        let (ring_color, indicator) = (
            if dark {
                hexa(0xffffff, 0.4)
            } else {
                hexa(NEUTRAL_400, 0.7)
            },
            cx.theme().indicator_active,
        );
        let any_open = open.is_some();
        if any_open && prev_open != open {
            state.update(cx, |s, _| s.prev_open = open.clone());
        }

        let set_open: SetOpen = {
            let (state, books, handler, controlled) = (
                state.clone(),
                books.clone(),
                self.on_open_change.clone(),
                self.open_id.is_some(),
            );
            Rc::new(move |index, window, cx| {
                let book = index.and_then(|i| books.get(i).cloned());
                if !controlled {
                    let id = book.as_ref().map(|b| b.id.clone());
                    update(&state, cx, |s| s.inner_open = id);
                }
                if let Some(handler) = &handler {
                    handler(&book, window, cx);
                }
            })
        };
        let close = CloseBook(Rc::new({
            let set_open = set_open.clone();
            move |window, cx| set_open(None, window, cx)
        }));

        // Escape anywhere in the window closes the open book.
        let listeners = window.use_keyed_state(key(&id, "listeners"), cx, |_, _| Listeners::default());
        if listeners.read(cx)._keys.is_none() {
            let (slot, own_window) = (listeners.read(cx).close.clone(), window.window_handle());
            let subscription = cx.observe_keystrokes(move |event, window, cx| {
                if window.window_handle() != own_window || event.keystroke.key != "escape" {
                    return;
                }
                let close = slot.borrow().clone();
                if let Some(close) = close {
                    close.close(window, cx);
                }
            });
            listeners.update(cx, |listeners, _| listeners._keys = Some(subscription));
        }
        *listeners.read(cx).close.borrow_mut() = any_open.then(|| close.clone());

        // Bring the open book to the middle: once now, once after the shelf has made room.
        if open_index != centered_for {
            state.update(cx, |s, _| s.centered_for = open_index);
            if let Some(index) = open_index {
                let (scroll, bounds) = (scroll.clone(), slot_bounds[index].clone());
                window
                    .spawn(cx, async move |cx| {
                        for wait in [60, 560] {
                            cx.background_executor().timer(Duration::from_millis(wait)).await;
                            let _ = cx.update(|window, cx| {
                                let Some(slot) = *bounds.read(cx) else { return };
                                let view = scroll.bounds();
                                let delta = f32::from(slot.center().x - view.center().x);
                                let max = f32::from(scroll.max_offset().width);
                                let offset = scroll.offset();
                                let x = (f32::from(offset.x) - delta).clamp(-max, 0.);
                                scroll.set_offset(point(px(x), offset.y));
                                window.refresh();
                            });
                        }
                    })
                    .detach();
            }
        }

        // The slots and their books.
        let mut slots = Vec::with_capacity(count);
        let mut draws = Vec::with_capacity(count);
        for (i, book) in books.iter().enumerate() {
            let (thickness, height) = geo.book(book);
            let is_open = open_index == Some(i);
            let peek = !any_open && (hover == Some(i) || kbd_focus == Some(i));
            let pose = if is_open {
                Pose::Open
            } else if peek {
                Pose::Hover
            } else {
                Pose::Rest
            };
            let closing = prev_open.as_ref() == Some(&book.id) && !any_open;
            let slot_spring = Spring::from_duration(0.65, 0.06);
            let slot_w = motion::animate(
                window,
                cx,
                indexed_key(&id, "slot-w", i),
                if is_open {
                    geo.w * 2. + geo.gap * 2.
                } else {
                    thickness + geo.gap
                },
                slot_spring,
            );
            let slot_x = motion::animate(
                window,
                cx,
                indexed_key(&id, "slot-x", i),
                spread_x(i, hover, any_open, geo.s),
                slot_spring,
            );
            let dim = any_open && !is_open;
            let slot_o = motion::animate(
                window,
                cx,
                indexed_key(&id, "slot-o", i),
                if dim { 0.38 } else { 1. },
                slot_spring,
            );

            let (x_transition, transition) = pose_transitions(pose, closing);
            let target = pose_target(pose, geo.w);
            let mut values = [0.; 4];
            for (n, (name, value)) in ["book-x", "book-y", "book-z", "book-r"]
                .into_iter()
                .zip(target)
                .enumerate()
            {
                let t = if n == 0 { x_transition } else { transition };
                values[n] = motion::animate(window, cx, indexed_key(&id, name, i), value, t);
            }
            let cover = motion::animate(
                window,
                cx,
                indexed_key(&id, "cover", i),
                if is_open { -166. } else { 0. },
                if is_open {
                    Transition::from(Spring::from_duration(0.95, 0.07)).delay(0.38)
                } else {
                    Spring::from_duration(0.55, 0.04).into()
                },
            );
            let title_page = motion::animate(
                window,
                cx,
                indexed_key(&id, "title-page", i),
                if is_open { 1. } else { 0. },
                Transition::from(Tween::ease_in_out(0.5)).delay(if is_open { 0.75 } else { 0. }),
            );
            draws.push(BookDraw {
                book: book.clone(),
                bounds: slot_bounds[i].clone(),
                thickness,
                height,
                pose: values,
                cover,
                title_page,
                alpha: slot_o,
                on_top: is_open || peek,
                ring: (kbd_focus == Some(i)).then_some((ring_color, indicator)),
            });

            // The shadow on the shelf.
            let shadow_spring = Spring::from_duration(0.6, 0.05);
            let shadow_w = motion::animate(
                window,
                cx,
                indexed_key(&id, "shadow-w", i),
                if is_open {
                    geo.w * 1.9
                } else if peek {
                    thickness + geo.w * 0.8
                } else {
                    thickness * 0.95
                },
                shadow_spring,
            );
            let shadow_x = motion::animate(
                window,
                cx,
                indexed_key(&id, "shadow-x", i),
                if peek && !is_open { geo.w * 0.1 } else { 0. },
                shadow_spring,
            );
            let shadow_o = motion::animate(
                window,
                cx,
                indexed_key(&id, "shadow-o", i),
                if is_open {
                    0.5
                } else if peek {
                    0.55
                } else {
                    0.35
                },
                shadow_spring,
            );
            let shadow_h = 8. * geo.s;
            let shadow = div()
                .absolute()
                .bottom_0()
                .left(px(slot_w / 2. - shadow_w / 2. + shadow_x))
                .w(px(shadow_w))
                .h(px(shadow_h))
                .rounded_full()
                // `bg-black/45 blur-[6px]`: the blurred ellipse is the shadow of a box of its size, blurred by 6px.
                .shadow(vec![gaussian_shadow(
                    0.,
                    0.,
                    6.,
                    0.,
                    hexa(0x000000, if dark { 0.7 } else { 0.45 } * shadow_o),
                )]);

            let probe = layout::write_bounds(&slot_bounds[i], |bounds, laid_out| layout::set(bounds, Some(laid_out)));

            let (hover_state, down_state, handle) = (state.clone(), state.clone(), handles[i].clone());
            let click_open = set_open.clone();
            let key_open = set_open.clone();
            let (key_state, key_handles) = (state.clone(), handles.clone());
            let slot = div()
                .id(indexed_key(&id, "book", i))
                .track_focus(&handles[i])
                .relative()
                .flex_none()
                .left(px(slot_x))
                .w(px(slot_w))
                .h(px(geo.h + 24.))
                .rounded(px(4.))
                .cursor_pointer()
                .opacity(slot_o)
                .child(probe)
                .child(shadow)
                .on_hover(move |hovered, window, cx| {
                    let ticket = hover_state.read(cx).hover_ticket + 1;
                    if *hovered {
                        update(&hover_state, cx, |s| {
                            s.hover_ticket = ticket;
                            s.hover = Some(i);
                        });
                        return;
                    }
                    hover_state.update(cx, |s, _| s.hover_ticket = ticket);
                    // A beat, so the pointer can cross the gaps between books without a flicker.
                    let state = hover_state.clone();
                    window
                        .spawn(cx, async move |cx| {
                            cx.background_executor().timer(Duration::from_millis(90)).await;
                            let _ = cx.update(|_, cx| {
                                if state.read(cx).hover_ticket == ticket {
                                    update(&state, cx, |s| s.hover = None);
                                }
                            });
                        })
                        .detach();
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    down_state.update(cx, |s, _| s.by_mouse = true);
                    window.focus(&handle);
                })
                // Enter and Space act on key down (`onKey`), so the click GPUI sends on their key up is left alone.
                .on_click(move |event, window, cx| {
                    if !event.is_keyboard() {
                        click_open(if is_open { None } else { Some(i) }, window, cx)
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let next = match event.keystroke.key.as_str() {
                        "right" => Some((i + 1).min(count - 1)),
                        "left" => Some(i.saturating_sub(1)),
                        "home" => Some(0),
                        "end" => Some(count - 1),
                        "enter" | "space" if !event.keystroke.modifiers.modified() => {
                            key_open(if is_open { None } else { Some(i) }, window, cx);
                            cx.stop_propagation();
                            None
                        }
                        _ => None,
                    };
                    if let Some(next) = next {
                        update(&key_state, cx, |s| {
                            s.by_mouse = false;
                            s.focus_index = next;
                        });
                        focus_from_key(&key_handles[next], window, cx);
                        cx.stop_propagation();
                    }
                });
            slots.push(slot);
        }

        let fonts = Fonts {
            sans: sans.clone(),
            mono,
        };
        let paint_geo = geo;
        let books_canvas = canvas(
            |_, _, _| {},
            move |_, _, window, cx| {
                // The hovered or open book goes over its neighbours, as its `z-index` lifts it.
                for on_top in [false, true] {
                    for draw in draws.iter().filter(|d| d.on_top == on_top) {
                        let Some(slot) = *draw.bounds.read(cx) else { continue };
                        // The ring goes under the book and the outline over it, as CSS paints them.
                        let band = |from: f32, to: f32, color: Hsla, window: &mut Window| {
                            let (x, y) = (f32::from(slot.origin.x), f32::from(slot.origin.y));
                            let (w, h) = (f32::from(slot.size.width), f32::from(slot.size.height));
                            let edge = |d: f32| rounded_rect(x - d, y - d, w + 2. * d, h + 2. * d, [4. + d; 4]);
                            fill_outside(window, &edge(to), &edge(from), color.opacity(draw.alpha));
                        };
                        if let Some((ring, _)) = draw.ring {
                            band(0., 2., ring, window);
                        }
                        paint_book(window, cx, slot, &paint_geo, draw, &fonts);
                        if let Some((_, outline)) = draw.ring {
                            band(2., 4., outline, window);
                        }
                    }
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let board = div()
            .absolute()
            .left_1()
            .right_1()
            .bottom_0()
            .h(px(14.))
            .rounded(px(7.))
            .bg(gpui::linear_gradient(
                180.,
                gpui::linear_color_stop(hex(if dark { NEUTRAL_700 } else { NEUTRAL_200 }), 0.),
                gpui::linear_color_stop(hex(if dark { NEUTRAL_800 } else { NEUTRAL_300 }), 1.),
            ))
            .shadow(vec![shadow(
                0.,
                10.,
                20.,
                -8.,
                hexa(0x000000, if dark { 0.6 } else { 0.25 }),
            )])
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(7.))
                    .right(px(7.))
                    .h(px(1.))
                    .bg(hexa(0xffffff, if dark { 0.08 } else { 0.7 })),
            );

        let shelf = div()
            .id(key(&id, "shelf"))
            .flex()
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .px_4()
            .pb_1()
            .pt_10()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .min_w_full()
                    .flex()
                    .items_end()
                    .justify_center()
                    .pb(px(14.))
                    .h(px(geo.h + 24. + 14.))
                    .child(board)
                    .children(slots)
                    .child(books_canvas),
            );

        let details = self.details(
            window,
            cx,
            &id,
            &state,
            &books,
            open_index,
            kbd_focus.or(hover),
            close,
            dark,
            &sans,
        );

        let outside_state = set_open.clone();
        div()
            .id(id)
            .relative()
            .w_full()
            .text_color(hex(if dark { NEUTRAL_300 } else { NEUTRAL_700 }))
            .child(root_probe)
            .child(shelf)
            .child(details)
            .on_mouse_down_out(move |_, window, cx| {
                if any_open {
                    outside_state(None, window, cx);
                }
            })
    }
}

impl Bookshelf {
    /// The details under the shelf: the open book's, or the title of the one hovered, sliding in as the last one
    /// leaves, in a box whose height follows them.
    #[allow(clippy::too_many_arguments)]
    fn details(
        &self,
        window: &mut Window,
        cx: &mut App,
        id: &ElementId,
        state: &Entity<ShelfState>,
        books: &Rc<Vec<BookItem>>,
        open_index: Option<usize>,
        active: Option<usize>,
        close: CloseBook,
        dark: bool,
        sans: &SharedString,
    ) -> impl IntoElement + use<> {
        let current: SharedString = match (open_index, active) {
            (Some(i), _) => format!("open-{}", books[i].id).into(),
            (None, Some(i)) => format!("peek-{}", books[i].id).into(),
            _ => "idle".into(),
        };
        state.update(cx, |s, _| {
            if s.panels.last().map(|(key, _)| key) != Some(&current) {
                let first = s.panels.is_empty();
                s.panels.retain(|(key, _)| key != &current);
                s.panels.push((current.clone(), first));
            }
        });

        let (inner_bounds, inner_probe) = measure(window, cx, key(id, "details-inner"));
        let height = inner_bounds.map(|b| {
            motion::animate(
                window,
                cx,
                key(id, "details-h"),
                f32::from(b.size.height),
                Spring::from_duration(0.5, 0.),
            )
        });

        let panels = state.read(cx).panels.clone();
        let mut shown = None;
        let mut leaving = Vec::new();
        let mut gone = Vec::new();
        for (panel, first) in panels {
            let is_current = panel == current;
            let transition = if is_current {
                Tween::new(0.3, EASE_OUT)
            } else {
                Tween::ease_in_out(0.15)
            };
            let progress = motion::animate_from(
                window,
                cx,
                ElementId::Name(format!("{id}-panel-{panel}").into()),
                if first { 1. } else { 0. },
                if is_current { 1. } else { 0. },
                transition,
            );
            if !is_current && progress <= 0. {
                gone.push(panel);
                continue;
            }
            let shift = if is_current {
                8. * (1. - progress)
            } else {
                -6. * (1. - progress)
            };
            // The `<button>`s under an open book, each a tab stop.
            let pill_focus = ["read", "close"].map(|name| {
                let focus = keyed_focus(
                    window,
                    cx,
                    ElementId::Name(format!("{id}-panel-{panel}-{name}").into()),
                    true,
                );
                let ring = is_focus_visible(&focus, window, cx);
                (focus, ring)
            });
            let rings = (
                if dark {
                    hexa(0xffffff, 0.4)
                } else {
                    hexa(NEUTRAL_400, 0.7)
                },
                cx.theme().indicator_active,
            );
            let room = inner_bounds.map(|bounds| f32::from(bounds.size.width));
            let content = self.panel(
                window,
                room,
                &panel,
                books,
                close.clone(),
                dark,
                sans,
                &pill_focus,
                rings,
            );
            let wrapper = div()
                .relative()
                .top(px(shift))
                .pb_1()
                .opacity(progress.clamp(0., 1.))
                .child(content);
            if is_current {
                shown = Some(wrapper);
            } else {
                leaving.push(div().absolute().top_0().left(px(20.)).right(px(20.)).child(wrapper));
            }
        }
        if !gone.is_empty() {
            state.update(cx, |s, _| s.panels.retain(|(key, _)| !gone.contains(key)));
        }

        let mut container = div()
            .relative()
            .overflow_hidden()
            .mx_auto()
            .mt_6()
            .max_w(px(576.))
            .px_5();
        if let Some(height) = height {
            container = container.h(px(height));
        }
        container
            .child(div().relative().child(inner_probe).children(shown))
            .children(leaving)
    }

    /// One panel of the details, by its key.
    #[allow(clippy::too_many_arguments)]
    fn panel(
        &self,
        window: &mut Window,
        room: Option<f32>,
        panel: &str,
        books: &[BookItem],
        close: CloseBook,
        dark: bool,
        sans: &SharedString,
        focus: &[(FocusHandle, bool); 2],
        rings: (Hsla, Hsla),
    ) -> AnyElement {
        let find = |prefix: &str| {
            panel
                .strip_prefix(prefix)
                .and_then(|id| books.iter().find(|b| b.id.as_ref() == id))
        };
        if let Some(book) = find("open-") {
            return self.open_details(window, room, book, close, dark, sans, focus, rings);
        }
        let Some(book) = find("peek-") else {
            return div().into_any_element();
        };
        div()
            .text_center()
            .child(
                div()
                    .text_size(px(15.))
                    .line_height(relative(1.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(hex(if dark { NEUTRAL_100 } else { NEUTRAL_900 }))
                    .child(book.title.clone()),
            )
            .child(
                div()
                    .mt(px(2.))
                    .text_size(px(13.))
                    .line_height(relative(1.5))
                    .text_color(hex(NEUTRAL_500))
                    .child(book.author.clone()),
            )
            .into_any_element()
    }

    /// The details of the open book. `room` is the width the details have, once they are laid out.
    #[allow(clippy::too_many_arguments)]
    fn open_details(
        &self,
        window: &mut Window,
        room: Option<f32>,
        book: &BookItem,
        close: CloseBook,
        dark: bool,
        sans: &SharedString,
        focus: &[(FocusHandle, bool); 2],
        (ring_color, indicator): (Hsla, Hsla),
    ) -> AnyElement {
        let byline = match &book.year {
            Some(year) => format!("{} · {year}", book.author),
            None => book.author.to_string(),
        };
        // `tracking-[-0.025em]`, on a title that fits on one line; a longer one wraps without it.
        let tracked = Lettering {
            spacing: -0.025,
            line_height: 1.25,
        };
        let line = Text {
            text: book.title.clone(),
            family: sans.clone(),
            weight: FontWeight::SEMIBOLD,
            size: 24.,
            color: hex(NEUTRAL_50),
            align: Align::Start,
        };
        let title = if room.is_some_and(|room| lettered_width(window, &line, tracked) <= room) {
            TrackedText::new(book.title.clone(), -0.025).into_any_element()
        } else {
            book.title.clone().into_any_element()
        };
        let mut panel = div()
            .child(
                div()
                    .text_size(px(12.5))
                    .line_height(relative(1.5))
                    .text_color(hex(NEUTRAL_500))
                    .child(byline),
            )
            .child(
                div()
                    .mt_1()
                    .text_size(px(24.))
                    .line_height(relative(1.25))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(hex(if dark { NEUTRAL_50 } else { NEUTRAL_900 }))
                    .child(title),
            );
        if book.rating.is_some() || !book.tags.is_empty() {
            let mut row = div().mt(px(10.)).flex().flex_wrap().items_center().gap_x_3().gap_y_2();
            if let Some(rating) = book.rating {
                let filled = rating.round() as usize;
                let off = if dark {
                    hexa(0xffffff, 0.2)
                } else {
                    hexa(0x000000, 0.15)
                };
                let stars = canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let origin = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                        for n in 0..5 {
                            let color = if n < filled { hex(AMBER_400) } else { off };
                            let star: Vec<P2> = STAR
                                .iter()
                                .map(|&(x, y)| (origin.0 + n as f32 * 16. + x * 0.7, origin.1 + y * 0.7))
                                .collect();
                            crate::card_canvas::fill(window, &star, color);
                        }
                    },
                )
                .w(px(78.))
                .h(px(14.));
                row = row.child(
                    div().flex().items_center().gap(px(6.)).child(stars).child(
                        div()
                            .text_size(px(12.5))
                            .line_height(relative(1.5))
                            .text_color(hex(NEUTRAL_500))
                            .tw_tabular_nums()
                            .child(format!("{rating:.1}")),
                    ),
                );
            }
            for tag in &book.tags {
                row = row.child(
                    div()
                        .rounded_full()
                        .bg(if dark {
                            hexa(0xffffff, 0.08)
                        } else {
                            hexa(0x000000, 0.05)
                        })
                        .px(px(10.))
                        .py(px(2.))
                        .text_size(px(12.))
                        .line_height(relative(1.5))
                        .text_color(hex(if dark { NEUTRAL_300 } else { NEUTRAL_600 }))
                        .child(tag.clone()),
                );
            }
            panel = panel.child(row);
        }
        if let Some(description) = &book.description {
            panel = panel.child(
                div()
                    .mt(px(14.))
                    .text_size(px(14.5))
                    .line_height(relative(1.625))
                    .text_color(hex(if dark { NEUTRAL_400 } else { NEUTRAL_600 }))
                    .child(description.clone()),
            );
        }
        let buttons = match &self.actions {
            Some(actions) => div()
                .mt_5()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .child(actions(book, close)),
            None => {
                let pill = |name: &'static str, background: Hsla, color: Hsla, (focus, ring): &(FocusHandle, bool)| {
                    div()
                        .id(name)
                        .track_focus(focus)
                        .relative()
                        .flex()
                        .items_center()
                        .h_11()
                        .px_5()
                        .rounded_full()
                        .bg(background)
                        .font_family(sans.clone())
                        .text_size(px(13.5))
                        .line_height(relative(1.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color)
                        .cursor_pointer()
                        .active(|s| s.text_size(px(13.5 * 0.97)))
                        .child(name)
                        // `focusRing`'s `focus-visible:ring-2`, and the page's outline, which `outline-none` does not
                        // take away.
                        .when(*ring, |pill| {
                            pill.child(outline(px(22.), 2., 0., ring_color))
                                .child(focus_visible(px(22.), indicator))
                        })
                };
                let (read_bg, read_text) = if dark {
                    (hex(0xffffff), hex(NEUTRAL_900))
                } else {
                    (hex(NEUTRAL_900), hex(0xffffff))
                };
                let (close_bg, close_text) = if dark {
                    (hexa(0xffffff, 0.08), hex(NEUTRAL_200))
                } else {
                    (hexa(0x000000, 0.05), hex(NEUTRAL_700))
                };
                let (read, book) = (self.on_read.clone(), book.clone());
                div()
                    .mt_5()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        pill("Read", read_bg, read_text, &focus[0]).on_click(move |_, window, cx| {
                            if let Some(read) = &read {
                                read(&book, window, cx);
                            }
                        }),
                    )
                    .child(
                        pill("Close", close_bg, close_text, &focus[1])
                            .on_click(move |_, window, cx| close.close(window, cx)),
                    )
            }
        };
        panel.child(buttons).into_any_element()
    }
}

/// The star of the rating, in its `viewBox="0 0 20 20"`.
const STAR: [P2; 10] = [
    (10., 1.8),
    (12.4, 6.8),
    (17.8, 7.5),
    (13.8, 11.3),
    (14.8, 16.7),
    (10., 14.),
    (5.2, 16.7),
    (6.2, 11.3),
    (2.2, 7.5),
    (7.6, 6.8),
];

/* ------------------------------- Drawing a book ------------------------------ */

struct Fonts {
    sans: SharedString,
    mono: SharedString,
}

/// Paints one book in its slot, seen through the slot's perspective.
fn paint_book(window: &mut Window, cx: &mut App, slot: Bounds<Pixels>, geo: &Geometry, draw: &BookDraw, fonts: &Fonts) {
    let book = &draw.book;
    let (w, h, t) = (geo.w, draw.height, draw.thickness);
    let (slot_w, slot_h) = (f32::from(slot.size.width), f32::from(slot.size.height));
    // EasyUI gives the slot `perspective: 900 + W * 3`, but the book's containing block is the slot's positioned
    // child, which has none, so browsers draw the book without perspective: the eye is far enough that none shows.
    let camera = Camera {
        offset: (f32::from(slot.origin.x), f32::from(slot.origin.y)),
        origin: (slot_w / 2., slot_h / 2.),
        distance: 1e5,
    };
    let [x, y, z, turn] = draw.pose;
    let root = Transform3::IDENTITY
        .translate(slot_w / 2. + x, geo.h + 24. - h / 2. - 2. + y, z)
        .rotate_y(turn);
    let alpha = draw.alpha;
    let fade = |color: Hsla| Hsla {
        a: color.a * alpha,
        ..color
    };
    let ink = book.ink.unwrap_or_else(|| ink_for(book.color));
    let typeface = typeface_of(book);
    let family: SharedString = match typeface {
        BookTypeface::Serif => SERIF.into(),
        BookTypeface::Mono => fonts.mono.clone(),
        _ => fonts.sans.clone(),
    };
    let (white, black) = (hex(0xffffff), hex(0x000000));
    let mix = |a: Hsla, b: Hsla, pct: f32| motion::mix_css(a, b, pct / 100.);
    let centered = |transform: Transform3, fw: f32, fh: f32| transform.translate(-fw / 2., -fh / 2., 0.);
    let mut scene = Scene3::new(camera);

    let gradient = |scene: &mut Scene3, group: usize, face: &Face, angle: f32, stops: &[(f32, Hsla)], strips: usize| {
        let base: Hsla = crate::canvas_2d::gradient_at(stops, 0.5, crate::canvas_2d::Mix::Premultiplied).into();
        scene.decal_local(
            group,
            face,
            &rounded_rect(0., 0., face.w, face.h, face.radii),
            fade(base),
        );
        for (band, color) in gradient_strips(face.w, face.h, face.radii, angle, stops, strips) {
            scene.decal_local(group, face, &band, fade(color));
        }
    };

    // The spine: what shows on the shelf.
    let spine = Face::new(centered(root.translate(-w / 2., 0., 0.).rotate_y(-90.), t, h), t, h).radius(3.);
    if let Some(group) = scene.group(&spine, false) {
        let stops = [
            (0., mix(book.color, white, 14.)),
            (0.18, book.color),
            (0.7, book.color),
            (1., mix(book.color, black, 24.)),
        ];
        gradient(&mut scene, group, &spine, 90., &stops, 12);
        scene.decal_local(
            group,
            &spine,
            &rounded_rect(1., 0., t - 2., 1., [0.; 4]),
            fade(hexa(0xffffff, 0.2)),
        );
        let mut ring = rounded_rect(0.5, 0.5, t - 1., h - 1., [2.5; 4]);
        ring.push(ring[0]);
        scene.line_local(group, &spine, &ring, 1., fade(hexa(0xffffff, 0.06)), false);
        // `py-[10%]` of the spine's width, a bar at the top, a dot at the bottom, the title between.
        let pad = t * 0.1;
        let bar = rounded_rect(t / 2. - t * 0.17, pad, t * 0.34, 2., [1.; 4]);
        scene.decal_local(group, &spine, &bar, fade(with_alpha(ink, 0.38)));
        let dot = t * 0.22;
        let dot_center = (t / 2., h - pad - dot / 2.);
        scene.decal_local(
            group,
            &spine,
            &ellipse(dot_center, dot / 2., dot / 2., 0., 20),
            fade(with_alpha(ink, 0.5)),
        );
        // `max-h-[66%] text-ellipsis whitespace-nowrap font-semibold tracking-tight` in `writing-mode: vertical-rl`,
        // on the page's `line-height` of 1.5.
        let lettering = Lettering {
            spacing: -0.025,
            line_height: 1.5,
        };
        let size = geo.fs((t * 0.36).clamp(10.5, 14.));
        let title = Text {
            text: book.title.clone(),
            family: family.clone(),
            weight: FontWeight::SEMIBOLD,
            size,
            color: fade(ink),
            align: Align::Center,
        };
        let max = h * 0.66;
        let title = truncate_lettered(window, title, lettering, max);
        let length = lettered_width(window, &title, lettering).min(max);
        // `justify-between`: the bar at the top, the dot at the bottom, the title halfway between.
        let free = (h - 2. * pad) - (2. + length + dot);
        let at = pad + 2. + free / 2.;
        // `writing-mode: vertical-rl`: the line runs down, its letters turned a quarter clockwise.
        if let Some((picture, (pw, ph))) = text_picture(&title, lettering, length, 90., 3., cx) {
            scene.picture_local(group, &spine, ((t - pw) / 2., at, pw, ph), picture);
        }
    }

    // The back cover, the page block, the top and bottom edges.
    let back = Face::new(centered(root.translate(0., 0., -t / 2.).rotate_y(180.), w, h), w, h).radius(4.);
    if let Some(group) = scene.group(&back, false) {
        scene.decal_local(group, &back, &rounded_rect(0., 0., w, h, [4.; 4]), fade(book.color));
    }
    let pages = |scene: &mut Scene3, face: Face| {
        let Some(group) = scene.group(&face, false) else { return };
        scene.decal_local(
            group,
            &face,
            &rounded_rect(0., 0., face.w, face.h, [0.; 4]),
            fade(hex(0xf6f1e4)),
        );
        for band in repeating_bands(face.w, face.h, [0.; 4], 90., 1.2, 2.4) {
            scene.decal_local(group, &face, &band, fade(hex(0xe2d9c4)));
        }
    };
    pages(
        &mut scene,
        Face::new(
            centered(root.translate(w / 2. - 1., 0., 0.).rotate_y(90.), t - 4., h - 6.),
            t - 4.,
            h - 6.,
        ),
    );
    pages(
        &mut scene,
        Face::new(
            centered(root.translate(0., -h / 2. + 3., 0.).rotate_x(90.), w - 2., t - 4.),
            w - 2.,
            t - 4.,
        ),
    );
    pages(
        &mut scene,
        Face::new(
            centered(root.translate(0., h / 2. - 3., 0.).rotate_x(-90.), w - 2., t - 4.),
            w - 2.,
            t - 4.,
        ),
    );

    // The title page, shown as the cover opens.
    let page =
        Face::new(root.translate(-w / 2. + 1., -h / 2. + 4., t / 2. - 2.), w - 6., h - 8.).radii([1., 3., 3., 1.]);
    if let Some(group) = scene.group(&page, false) {
        scene.decal_local(
            group,
            &page,
            &rounded_rect(0., 0., page.w, page.h, page.radii),
            fade(hex(0xfaf6ec)),
        );
        if draw.title_page > 0. {
            let o = draw.title_page.clamp(0., 1.) * alpha;
            let paper_ink = hex(0x2a2520);
            let pad = geo.fs(11.);
            let (author_size, title_size, year_size) = (geo.fs(7.5), geo.fs(15.), geo.fs(8.));
            let inner = page.w - 2. * pad;
            let author = Text {
                text: book.author.to_uppercase().into(),
                family: fonts.sans.clone(),
                weight: FontWeight::NORMAL,
                size: author_size,
                color: with_alpha(paper_ink, 0.6 * o),
                align: Align::Start,
            };
            // `letter-spacing: 0.22em`, wrapped as the page's width allows.
            let author_lettering = Lettering {
                spacing: 0.22,
                line_height: 1.5,
            };
            let author_lines = wrap(window, &author, author_lettering, inner);
            for (n, line) in author_lines.iter().enumerate() {
                let at = (pad, pad + (n as f32 + 0.5) * author_size * 1.5);
                let line = Text {
                    text: line.clone(),
                    ..author.clone()
                };
                scene.lettered_text(group, &page, at, line, Some(author_lettering));
            }
            let author_h = author_lines.len() as f32 * author_size * 1.5;
            let title = Text {
                text: book.title.clone(),
                family: family.clone(),
                weight: FontWeight::SEMIBOLD,
                size: title_size,
                color: with_alpha(paper_ink, o),
                align: Align::Start,
            };
            let lines = wrap(window, &title, Lettering::PLAIN, inner);
            let middle = lines.len() as f32 * title_size * 1.1 + 8. + 1.;
            let year_h = year_size * 1.5;
            let free = page.h - 2. * pad - author_h - middle - year_h;
            let top = pad + author_h + free.max(0.) / 2.;
            for (n, line) in lines.into_iter().enumerate() {
                let at = (pad, top + (n as f32 + 0.5) * title_size * 1.1);
                scene.text(
                    group,
                    &page,
                    at,
                    Text {
                        text: line,
                        ..title.clone()
                    },
                );
            }
            let rule_y = top + middle - 1.;
            scene.decal_local(
                group,
                &page,
                &rounded_rect(pad, rule_y, 32., 1., [0.; 4]),
                with_alpha(paper_ink, 0.35 * o),
            );
            if let Some(year) = &book.year {
                let year = Text {
                    text: year.clone(),
                    family: fonts.sans.clone(),
                    weight: FontWeight::NORMAL,
                    size: year_size,
                    color: with_alpha(paper_ink, 0.5 * o),
                    align: Align::Start,
                };
                scene.text(group, &page, (pad, page.h - pad - year_h / 2.), year);
            }
        }
    }

    // The cover, hinged on the spine's edge.
    let cover_t = root
        .translate(-w / 2., 0., t / 2.)
        .rotate_y(draw.cover)
        .translate(0., -h / 2., 0.);
    let outside = Face::new(cover_t, w, h).radii([3., 6., 6., 3.]);
    if let Some(group) = scene.group(&outside, false) {
        let stops = [
            (0., mix(book.color, white, 10.)),
            (0.55, book.color),
            (1., mix(book.color, black, 14.)),
        ];
        gradient(&mut scene, group, &outside, 135., &stops, 12);
        let sheen = [
            (0., hexa(0xffffff, 0.16)),
            (0.38, hexa(0xffffff, 0.)),
            (1., hexa(0x000000, 0.12)),
        ];
        for (band, color) in gradient_strips(w, h, outside.radii, 115., &sheen, 12) {
            scene.decal_local(group, &outside, &band, fade(color));
        }
        let outline = rounded_rect(0., 0., w, h, outside.radii);
        scene.decal_local(
            group,
            &outside,
            &rounded_rect(w * 0.07, 0., 1., h, [0.; 4]),
            fade(hexa(0x000000, 0.28)),
        );
        scene.decal_local(
            group,
            &outside,
            &rounded_rect(w * 0.07 + 1., 0., 1., h, [0.; 4]),
            fade(hexa(0xffffff, 0.12)),
        );
        // The ornament: `right: -14%; bottom: -10%; width: 78%`, at 16%.
        let size = w * 0.78;
        let (ox, oy, k) = (w * 1.14 - size, h * 1.1 - size, size / 100.);
        let place = |points: Vec<P2>| {
            points
                .into_iter()
                .map(|(px, py)| (ox + px * k, oy + py * k))
                .collect::<Vec<_>>()
        };
        let ornament: Vec<Vec<P2>> = match hash(&format!("{}o", book.id)) % 3 {
            0 => vec![place(ellipse((50., 50.), 46., 46., 0., 48))],
            1 => vec![place(
                (0..=24)
                    .map(|n| {
                        let a = std::f32::consts::PI * (1. + n as f32 / 24.);
                        (50. + 46. * a.cos(), 96. + 46. * a.sin())
                    })
                    .collect(),
            )],
            _ => [(14., 84.), (38., 64.), (62., 74.)]
                .into_iter()
                .map(|(top, width)| place(rounded_rect(8., top, width, 12., [6.; 4])))
                .collect(),
        };
        for shape in ornament {
            let clipped = clip_convex(&shape, &outline);
            if clipped.len() >= 3 {
                scene.decal_local(group, &outside, &clipped, fade(with_alpha(ink, 0.16)));
            }
        }
        let mut ring = rounded_rect(0.5, 0.5, w - 1., h - 1., [2.5, 5.5, 5.5, 2.5]);
        ring.push(ring[0]);
        scene.line_local(group, &outside, &ring, 1., fade(hexa(0xffffff, 0.07)), false);
        // The title at the top, the author at the bottom.
        let (top, right, bottom, left) = (geo.fs(15.), geo.fs(14.), geo.fs(14.), geo.fs(20.));
        let length = book.title.chars().count() as f32;
        let title = Text {
            text: book.title.clone(),
            family: family.clone(),
            weight: FontWeight::SEMIBOLD,
            size: geo.fs((19. - length * 0.18).clamp(13., 19.)),
            color: fade(ink),
            align: Align::Start,
        };
        // `leading-[1.08] tracking-[-0.02em]`.
        let title_lettering = Lettering {
            spacing: -0.02,
            line_height: 1.08,
        };
        let line_h = title.size * title_lettering.line_height;
        for (n, line) in wrap(window, &title, title_lettering, w - left - right)
            .into_iter()
            .enumerate()
        {
            let at = (left, top + (n as f32 + 0.5) * line_h);
            scene.lettered_text(
                group,
                &outside,
                at,
                Text {
                    text: line,
                    ..title.clone()
                },
                Some(title_lettering),
            );
        }
        let author_size = geo.fs(7.5);
        let author = Text {
            text: book.author.to_uppercase().into(),
            family: fonts.sans.clone(),
            weight: FontWeight::NORMAL,
            size: author_size,
            color: fade(with_alpha(ink, 0.78)),
            align: Align::Start,
        };
        // `letter-spacing: 0.2em`, wrapped as the cover's width allows, the last line at the bottom.
        let author_lettering = Lettering {
            spacing: 0.2,
            line_height: 1.5,
        };
        let author_lines = wrap(window, &author, author_lettering, w - left - right);
        let author_h = author_lines.len() as f32 * author_size * 1.5;
        for (n, line) in author_lines.iter().enumerate() {
            let at = (left, h - bottom - author_h + (n as f32 + 0.5) * author_size * 1.5);
            let line = Text {
                text: line.clone(),
                ..author.clone()
            };
            scene.lettered_text(group, &outside, at, line, Some(author_lettering));
        }
        let rule_y = h - bottom - author_h - 8. - 1.;
        scene.decal_local(
            group,
            &outside,
            &rounded_rect(left, rule_y, 28., 1., [0.; 4]),
            fade(with_alpha(ink, 0.4)),
        );
    }
    // The inside of the cover: the endpaper.
    let inside = Face::new(
        cover_t
            .translate(w / 2., h / 2., 0.)
            .rotate_y(180.)
            .translate(-w / 2., -h / 2., 0.),
        w,
        h,
    )
    .radii([6., 3., 3., 6.]);
    if let Some(group) = scene.group(&inside, false) {
        let paper = hex(0xf4eedf);
        let outline = rounded_rect(0., 0., w, h, inside.radii);
        // `16% 0 3px, 9% 3px 6px`.
        scene.decal_local(group, &inside, &outline, fade(motion::mix_css(paper, book.color, 0.16)));
        for band in repeating_bands(w, h, inside.radii, 135., 3., 6.) {
            scene.decal_local(group, &inside, &band, fade(motion::mix_css(paper, book.color, 0.09)));
        }
        // `inset -10px 0 14px -10px rgba(0,0,0,0.25)` along the right edge.
        for n in 0..5 {
            let (d0, d1) = (14. * n as f32 / 5., 14. * (n + 1) as f32 / 5.);
            let falloff = 1. - (d0 + d1) / 28.;
            let band = clip_convex(&rounded_rect(w - d1, 0., d1 - d0, h, [0.; 4]), &outline);
            if band.len() >= 3 {
                scene.decal_local(group, &inside, &band, fade(hexa(0x000000, 0.125 * falloff * falloff)));
            }
        }
    }

    scene.paint_ordered(window, cx);
}

fn with_alpha(color: Hsla, alpha: f32) -> Hsla {
    Hsla {
        a: color.a * alpha,
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_sizes_match_easyui() {
        // FNV-1a of "" is its offset basis; of "a", the published value.
        assert_eq!(hash(""), 2166136261);
        assert_eq!(hash("a"), 0xe40c292c);
        // easyui.site's demo at 840 px: the slots are a book's thickness plus the gap.
        let geo = Geometry::new(840.);
        assert_eq!((geo.w, geo.h, geo.gap), (143., 207., 6.));
        let gatsby = BookItem::new("gatsby", "The Great Gatsby", "", hex(0x1f3d36)).pages(280);
        let moby = BookItem::new("moby", "Moby-Dick", "", hex(0x1d2b4a)).pages(580);
        assert_eq!(geo.book(&gatsby).0 + geo.gap, 36.);
        assert_eq!(geo.book(&moby).0 + geo.gap, 69.);
    }

    #[test]
    fn neighbours_part_around_the_hovered_book() {
        let spread: Vec<f32> = (0..5).map(|i| spread_x(i, Some(2), false, 1.)).collect();
        assert_eq!(spread, vec![-15., -36., 0., 36., 15.]);
        assert_eq!(spread_x(0, Some(2), true, 1.), 0.);
    }

    #[test]
    fn ink_is_dark_on_light_covers() {
        assert_eq!(ink_for(hex(0xe8dcc3)), hex(0x1a1713));
        assert_eq!(ink_for(hex(0x1d2b4a)), hex(0xffffff));
    }
}
