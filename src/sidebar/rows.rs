// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The rows a caller lays in a [`Sidebar`](super::Sidebar) itself ([`SidebarSection::content`](super::SidebarSection::content)):
//! [`SidebarRow`] is a row of the sidebar that the ground under the pointer and the ground of the open row glide
//! to, as they glide to its own items.
//!
//! The sidebar and its rows share a [`SidebarRows`] that the sidebar keeps (a row is drawn after the sidebar, deeper in
//! the tree, so it cannot share the sidebar's keyed state): rows write where they were laid out and when the pointer
//! came over them, and the sidebar reads that in its next frame and moves the grounds. For that frame, only the view the
//! sidebar is in and those its rows are in are drawn again, not the whole window.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, CursorStyle, ElementId, EntityId, FocusHandle, HoverListenerMode, Hsla,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement, Pixels, Point, RenderOnce, SharedString,
    Stateful, StyleRefinement, Styled, Window, canvas, div, point, prelude::*, px,
};

use super::options::{SidebarLook, SidebarPart};
use crate::focus;
use crate::motion::{self, Tween};
use crate::nav_layout::{key, key_n};
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

/// What the sidebar and the rows it holds tell each other. Cheap to clone: the clones share the state.
#[derive(Clone, Default)]
pub struct SidebarRows {
    inner: Rc<RefCell<RowsState>>,
}

#[derive(Default)]
struct RowsState {
    /// The view the sidebar is in, which draws the grounds and the tooltip.
    view: Option<EntityId>,
    /// Where the rows were laid out in this frame, and in the last one, in the order they are drawn: a row after
    /// another is over it. Each has the part it is in, its bounds, and the part of them that shows (not clipped by what
    /// scrolls it).
    laying: Vec<Laid>,
    laid: Vec<Laid>,
    /// The row whose tooltip a press took away, which shows no tooltip until the pointer has left it.
    muted: Option<SharedString>,
    /// The rows the pointer is over now, with what each tells in the tooltip.
    over: Vec<(SharedString, Option<SharedString>)>,
    /// The row the pointer came over last, and how many times a row has been come over.
    hovered: Option<SharedString>,
    hover_seq: u64,
    /// What the row came over tells in the tooltip, and how many times that was set.
    tip: Option<(SharedString, SharedString)>,
    /// The row under the pointer while the pointer is over the sidebar's list, which the sidebar sets each frame.
    lit: Option<SharedString>,
    /// The row that is open.
    active: Option<SharedString>,
    /// Whether the sidebar shows no ground under the pointer and no tooltip now ([`Sidebar::hover_enabled`](super::Sidebar::hover_enabled)).
    hover_off: bool,
}

#[derive(Clone)]
struct Laid {
    id: SharedString,
    /// The view the row is in: the sidebar's, or one of the caller's in it.
    view: EntityId,
    part: SidebarPart,
    bounds: Bounds<Pixels>,
    visible: Bounds<Pixels>,
}

impl SidebarRows {
    /// Starts a frame of the sidebar, in `view`: what was laid out in the last one is where the rows are now.
    pub(crate) fn next_frame(&self, view: EntityId) {
        let mut state = self.inner.borrow_mut();
        state.view = Some(view);
        // A frame that laid no row keeps what the last one did.
        if !state.laying.is_empty() {
            state.laid = std::mem::take(&mut state.laying);
        }
    }

    /// Draws again the view the sidebar is in and those its rows are in, which gpui may keep as they were drawn
    /// (`AnyView::cached`) while the sidebar's is drawn again.
    pub(crate) fn redraw(&self, cx: &mut App) {
        let views: HashSet<EntityId> = {
            let state = self.inner.borrow();
            let rows = state.laid.iter().chain(&state.laying).map(|row| row.view);
            state.view.into_iter().chain(rows).collect()
        };
        for view in views {
            cx.notify(view);
        }
    }

    fn lay(&self, row: Laid) {
        self.inner.borrow_mut().laying.push(row);
    }

    /// Where the row `id` was laid out in the last frame, in the window, and the part it is in.
    pub(crate) fn laid(&self, id: &str) -> Option<(SidebarPart, Bounds<Pixels>)> {
        let state = self.inner.borrow();
        let row = state.laid.iter().rev().find(|row| row.id == id)?;
        Some((row.part, row.bounds))
    }

    /// Whether `id` takes the pointer at `position`: it is the row drawn over the others there, or no row was laid out
    /// there yet.
    pub(crate) fn is_topmost(&self, id: &str, position: Point<Pixels>) -> bool {
        self.topmost_at(position).is_none_or(|top| top == id)
    }

    /// The row drawn over the others at `position`, in the last frame: the one that takes the pointer there, as the
    /// topmost element does in a browser. A row clipped at `position` (scrolled out of its list) is not there.
    pub(crate) fn topmost_at(&self, position: Point<Pixels>) -> Option<SharedString> {
        let state = self.inner.borrow();
        state
            .laid
            .iter()
            .rev()
            .find(|row| row.visible.contains(&position))
            .map(|row| row.id.clone())
    }

    /// The pointer came over (`over`) or left the row `id`, which tells `tip` beside it. Where rows overlap, the row
    /// under the pointer is the one drawn over the others. Whether that is news: the row under the pointer is not the
    /// one the ground is at.
    fn over(&self, id: &SharedString, over: bool, tip: Option<SharedString>) -> bool {
        let mut state = self.inner.borrow_mut();
        state.over.retain(|(row, _)| row != id);
        if over {
            // A row pressed tells nothing until the pointer has left it.
            let tip = tip.filter(|_| state.muted.as_ref() != Some(id));
            state.over.push((id.clone(), tip));
        } else if state.muted.as_ref() == Some(id) {
            state.muted = None;
        }
        if let Some((top, _)) = topmost_over(&state)
            && state.hovered.as_ref() == Some(&top)
            && state.lit.as_ref() == Some(&top)
        {
            return false;
        }
        settle(&mut state)
    }

    /// Tells whether the sidebar shows the ground under the pointer and the tooltips now. When they come back, the row
    /// the pointer is over is the one they go to. Whether that is news.
    pub(crate) fn set_hover_enabled(&self, enabled: bool) -> bool {
        let mut state = self.inner.borrow_mut();
        let was_off = std::mem::replace(&mut state.hover_off, !enabled);
        was_off && enabled && settle(&mut state)
    }

    /// A press on the row `id` took its tooltip away. Whether that changed what shows.
    fn mute(&self, id: &SharedString) -> bool {
        let mut state = self.inner.borrow_mut();
        state.muted = Some(id.clone());
        for (row, tip) in state.over.iter_mut() {
            if row == id {
                *tip = None;
            }
        }
        if state.tip.as_ref().is_some_and(|(row, _)| row == id) {
            state.tip = None;
            state.hover_seq += 1;
            return true;
        }
        false
    }

    /// The row the pointer came over last and how many times a row was come over, for the sidebar to tell a new one.
    pub(crate) fn hovered(&self) -> (Option<SharedString>, u64) {
        let state = self.inner.borrow();
        (state.hovered.clone(), state.hover_seq)
    }

    /// What the row last come over tells in the tooltip.
    pub(crate) fn tip(&self) -> Option<(SharedString, SharedString)> {
        self.inner.borrow().tip.clone()
    }

    /// The sidebar sets which row is open.
    pub(crate) fn set_active(&self, active: Option<SharedString>) {
        self.inner.borrow_mut().active = active;
    }

    /// The sidebar sets which row is under the pointer.
    pub(crate) fn set_lit(&self, lit: Option<SharedString>) {
        self.inner.borrow_mut().lit = lit;
    }

    fn lit(&self) -> Option<SharedString> {
        self.inner.borrow().lit.clone()
    }

    fn active(&self) -> Option<SharedString> {
        self.inner.borrow().active.clone()
    }
}

/// The row the pointer is over that is drawn over the others, with what it tells in the tooltip.
fn topmost_over(state: &RowsState) -> Option<(SharedString, Option<SharedString>)> {
    let order = if state.laying.is_empty() {
        &state.laid
    } else {
        &state.laying
    };
    let drawn_at = |row: &SharedString| order.iter().rposition(|laid| &laid.id == row);
    state
        .over
        .iter()
        .max_by_key(|(row, _)| drawn_at(row).map_or(-1, |at| at as isize))
        .cloned()
}

/// The ground and the tooltip go to the row the pointer is over that is drawn over the others. Whether that is news.
fn settle(state: &mut RowsState) -> bool {
    let Some((top, tip)) = topmost_over(state) else {
        return false;
    };
    state.tip = tip.map(|tip| (top.clone(), tip));
    state.hovered = Some(top);
    state.hover_seq += 1;
    true
}

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type Press = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;
type Key = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) + 'static>;
type Content = Box<dyn FnOnce(Hsla) -> AnyElement + 'static>;

/// A row of a [`Sidebar`](super::Sidebar) that a caller fills: 36px tall, its text going from the muted color to the
/// primary one as the pointer comes over it and as it becomes the open row ([`Sidebar::active_id`](super::Sidebar::active_id)
/// is its id), and the sidebar's grounds gliding to it. Make it from the [`SidebarLook`] a section's content is given.
///
/// Whether it is a tab stop, where its focus is, and what its keys do are the caller's:
/// [`focusable`](Self::focusable), [`focus_handle`](Self::focus_handle) and [`on_key_down`](Self::on_key_down). A
/// press of the mouse on it does not move the focus by itself when it is not focusable; the page's own root calls
/// [`focus::note_mouse_down`] as for any other component.
#[derive(IntoElement)]
pub struct SidebarRow {
    look: SidebarLook,
    id: SharedString,
    tip: Option<SharedString>,
    tip_hides_on_press: bool,
    lit: bool,
    selector: Option<SharedString>,
    held: bool,
    focusable: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<Click>,
    on_press: Vec<(MouseButton, Press)>,
    on_key_down: Option<Key>,
    content: Option<Content>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SidebarRow {
    /// A row told apart by `id`, which [`Sidebar::active_id`](super::Sidebar::active_id) names when it is open.
    pub fn new(look: &SidebarLook, id: impl Into<SharedString>) -> Self {
        Self {
            look: look.clone(),
            id: id.into(),
            tip: None,
            tip_hides_on_press: false,
            lit: false,
            selector: None,
            held: false,
            focusable: true,
            focus_handle: None,
            on_click: None,
            on_press: Vec::new(),
            on_key_down: None,
            content: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// What the tooltip beside the row tells once the pointer comes over it (the tooltip shows while the sidebar is
    /// folded, or for a row that has this). `None` tells nothing.
    pub fn tip(mut self, tip: Option<impl Into<SharedString>>) -> Self {
        self.tip = tip.map(Into::into);
        self
    }

    /// Whether a press of the left button on the row takes its tooltip away (true), until the pointer has left the row
    /// and come back, as the tooltip of a `title` does in a browser. False (the default): the tooltip stays where it is.
    pub fn tip_hides_on_press(mut self, hides: bool) -> Self {
        self.tip_hides_on_press = hides;
        self
    }

    /// Whether the text of the row is lit as it is under the pointer, with no ground of its own: for the row a caller
    /// lifts to drag, while [`Sidebar::hover_enabled`](super::Sidebar::hover_enabled) is off.
    pub fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// Names the row for a window test to find it by.
    pub fn selector(mut self, name: impl Into<SharedString>) -> Self {
        self.selector = Some(name.into());
        self
    }

    /// Whether the row has the ground of the hovered row, as a row does whose menu is open.
    pub fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    /// Whether Tab stops at the row, as it does at a `<button>` (true), or the row takes no focus of its own (false), as
    /// for an app whose root keeps the focus and handles the keys. A [`focus_handle`](Self::focus_handle) the caller gives
    /// is tracked either way.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Tracks `handle` for the row's focus instead of one the row makes: where the app keeps its focus.
    pub fn focus_handle(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Runs `handler` when the row is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when `button` goes down on the row.
    pub fn on_mouse_down(
        mut self,
        button: MouseButton,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_press.push((button, Rc::new(handler)));
        self
    }

    /// Runs `handler` for a key that goes down while the row has the focus (Enter, the arrows and Tab are not taken
    /// by the row: it moves nothing itself).
    pub fn on_key_down(mut self, handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_key_down = Some(Rc::new(handler));
        self
    }

    /// The content of the row, made from the color its text has now (for the icons, which take no color from the text
    /// in GPUI).
    pub fn content<E: IntoElement>(mut self, content: impl FnOnce(Hsla) -> E + 'static) -> Self {
        self.content = Some(Box::new(move |color| content(color).into_any_element()));
        self
    }
}

impl Styled for SidebarRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for SidebarRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = self.look;
        let colors = look.colors.clone();
        let metrics = look.metrics.clone();
        let rows = look.rows.clone();
        let theme = cx.theme().clone();
        let radius = look.radius;
        let element_id = ElementId::Name(self.id.clone());
        // The text lights up as the ground comes to the row, and goes out as it leaves.
        let lit = self.lit || rows.lit().as_ref() == Some(&self.id);
        let lit = motion::animate(
            window,
            cx,
            key(&element_id, "lit"),
            f32::from(u8::from(lit)),
            if look.animated {
                metrics.color_fade
            } else {
                Tween::tailwind(0.001)
            },
        );
        let active = rows.active().as_ref() == Some(&self.id);
        let color = if active {
            colors.primary
        } else {
            motion::mix_css(colors.muted, colors.primary, lit)
        };
        // The handle the caller gives is the row's focus, whether or not the row is a tab stop of its own.
        let focus = match self.focus_handle.clone() {
            Some(handle) => Some(handle),
            None => self
                .focusable
                .then(|| focus::keyed_focus(window, cx, key_n(&element_id, "focus", 0), true)),
        };
        let focus_visible = focus
            .as_ref()
            .is_some_and(|focus| focus::is_focus_visible(focus, window, cx));
        let id = self.id.clone();
        let tip = self.tip.clone();
        let (part, laid_rows) = (look.part, rows.clone());
        let mut row: Stateful<gpui::Div> = div()
            .id(element_id)
            .when_some(self.selector.clone(), |el, name| {
                el.debug_selector(move || name.to_string())
            })
            .relative()
            .flex()
            .items_center()
            .min_h(px(36.))
            .gap_3()
            .px_2p5()
            .rounded(radius)
            .cursor(CursorStyle::PointingHand)
            .tw_text_sm()
            .text_color(color)
            .when(self.held && !active, |row| row.bg(colors.hover_background))
            .child(
                canvas(
                    {
                        let id = id.clone();
                        move |bounds, window, _| {
                            let visible = bounds.intersect(&window.content_mask().bounds);
                            laid_rows.lay(Laid {
                                id,
                                view: window.current_view(),
                                part,
                                bounds,
                                visible,
                            })
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            // As the pointer comes over the row or leaves it, also while the rows move under a still pointer (the list
            // scrolls, the sidebar is drawn again) and after a key is pressed.
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover({
                let (rows, id) = (rows.clone(), id.clone());
                move |hovered, _, cx| {
                    if rows.over(&id, *hovered, tip.clone()) {
                        rows.redraw(cx);
                    }
                }
            });
        if let Some(focus) = &focus {
            row = row.track_focus(focus);
        }
        if let Some(on_click) = self.on_click {
            let (rows, id) = (rows.clone(), id.clone());
            row = row.on_click(move |event, window, cx| {
                // A click by a key has no place; one by the pointer goes to the row drawn over the others there.
                if event.mouse_position().is_none_or(|at| rows.is_topmost(&id, at)) {
                    on_click(event, window, cx);
                }
            });
        }
        for (button, handler) in self.on_press {
            let (rows, id) = (rows.clone(), id.clone());
            row = row.on_mouse_down(button, move |event, window, cx| {
                if rows.is_topmost(&id, event.position) {
                    handler(event, window, cx);
                }
            });
        }
        if self.tip_hides_on_press {
            let (rows, id) = (rows.clone(), id.clone());
            row = row.on_mouse_down(MouseButton::Left, move |event, _, cx| {
                if rows.is_topmost(&id, event.position) && rows.mute(&id) {
                    rows.redraw(cx);
                }
            });
        }
        if let Some(on_key_down) = self.on_key_down {
            row = row.on_key_down(move |event, window, cx| on_key_down(event, window, cx));
        }
        row.style().refine(&self.style);
        let content = self.content.map(|content| content(color));
        row.children(content)
            .children(self.children)
            .when(focus_visible, |row| {
                row.children(super::options::focus_marks(
                    radius,
                    &metrics,
                    colors.ring,
                    theme.indicator_active,
                ))
            })
    }
}

/// Where a ground glides to: one of the sidebar's own items, or a [`SidebarRow`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Owner {
    Slot(usize),
    Row(SharedString),
}

struct Glide {
    owner: Owner,
    offset: Point<Pixels>,
    /// How many times the owner changed: each change starts motions of its own.
    turns: usize,
}

/// framer-motion's `layoutId` for the ground of the open row: when it moves to another `owner`, it glides there from
/// where it was drawn; when only its owner moves, it moves with it. The offset to draw it at, from its place in its
/// owner. `bounds` tells where an owner was laid out in the last frame, in the window.
pub(crate) fn glide(
    window: &mut Window,
    cx: &mut App,
    name: &ElementId,
    owner: Owner,
    bounds: impl Fn(&Owner, &App) -> Option<Bounds<Pixels>>,
    spring: impl Into<motion::Transition>,
) -> Point<Pixels> {
    let transition = spring.into();
    let state = window.use_keyed_state(key(name, "glide"), cx, |_, _| Glide {
        owner: owner.clone(),
        offset: Point::default(),
        turns: 0,
    });
    let (from, offset, mut turns) = {
        let state = state.read(cx);
        (state.owner.clone(), state.offset, state.turns)
    };
    let start = if from == owner {
        Point::default()
    } else {
        turns += 1;
        match (bounds(&from, cx), bounds(&owner, cx)) {
            (Some(from), Some(to)) => from.origin + offset - to.origin,
            _ => Point::default(),
        }
    };
    let x = motion::animate_from(
        window,
        cx,
        key_n(name, "glide-x", turns),
        f32::from(start.x),
        0.,
        transition,
    );
    let y = motion::animate_from(
        window,
        cx,
        key_n(name, "glide-y", turns),
        f32::from(start.y),
        0.,
        transition,
    );
    let offset = point(px(x), px(y));
    state.update(cx, |state, _| {
        state.owner = owner;
        state.offset = offset;
        state.turns = turns;
    });
    offset
}
