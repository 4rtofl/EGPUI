// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is done over a [`Sidebar`] draws again only the view it is in and the views its rows are in, and not a view
//! beside them that gpui caches (`AnyView::cached`). Nothing here calls `Window::refresh`, which draws every view.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyView, Bounds, Context, Entity, Hsla, Modifiers, MouseButton, MouseMoveEvent, Pixels, Point, Render, ScrollDelta,
    ScrollEvent, StyleRefinement, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};

use super::{Sidebar, SidebarItem, SidebarLook, SidebarRow, SidebarSection};
use crate::icon::IconName;

const ROWS: usize = 30;

/// Which views the sidebar and its rows are in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Views {
    /// Both in one view, which is cached.
    One,
    /// The rows in a cached view of their own, in the sidebar's cached view.
    RowsApart,
    /// The same, and the sidebar's view is not cached: gpui draws the rows' view again only when it is told to.
    RowsApartInAnUncachedView,
}

const EVERY: [Views; 3] = [Views::One, Views::RowsApart, Views::RowsApartInAnUncachedView];

/// What the views share, and what they tell the test.
#[derive(Default)]
struct Shared {
    look: RefCell<Option<SidebarLook>>,
    /// The color the text of each row was last drawn in.
    colors: RefCell<Vec<Hsla>>,
    /// The row that is dragged, and how far down.
    dragged: Cell<Option<(usize, Pixels)>>,
    pressed_at: Cell<Pixels>,
    beside_drawn: Cell<usize>,
}

fn rows(shared: &Rc<Shared>, look: &SidebarLook) -> impl IntoElement + use<> {
    shared.colors.borrow_mut().resize(ROWS, Hsla::default());
    div().flex().flex_col().children((0..ROWS).map(|n| {
        let (told, pressed) = (shared.clone(), shared.clone());
        let dragged = shared.dragged.get().filter(|(row, _)| *row == n);
        SidebarRow::new(look, format!("row-{n}"))
            .selector(format!("row-{n}"))
            .focusable(false)
            .tip((n % 2 == 1).then(|| format!("tip {n}")))
            .tip_hides_on_press(true)
            .lit(dragged.is_some())
            .when_some(dragged, |row, (_, by)| row.top(by))
            .on_mouse_down(MouseButton::Left, move |event, _, _| {
                pressed.pressed_at.set(event.position.y);
                pressed.dragged.set(Some((n, px(0.))));
            })
            .content(move |color| {
                told.colors.borrow_mut()[n] = color;
                div().size_0()
            })
    }))
}

struct RowsView(Rc<Shared>);

impl Render for RowsView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let look = self.0.look.borrow().clone().expect("the sidebar is drawn first");
        rows(&self.0, &look)
    }
}

struct SidebarView {
    shared: Rc<Shared>,
    rows: Option<Entity<RowsView>>,
}

impl SidebarView {
    fn redraw(&self, cx: &mut Context<Self>) {
        cx.notify();
        if let Some(rows) = &self.rows {
            rows.update(cx, |_, cx| cx.notify());
        }
    }
}

impl Render for SidebarView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (shared, rows_view) = (self.shared.clone(), self.rows.clone());
        let sidebar = Sidebar::new("sb")
            .sections([
                SidebarSection::new([
                    SidebarItem::new("home", "Home").icon(IconName::House),
                    SidebarItem::new("inbox", "Inbox").icon(IconName::Inbox),
                ])
                .pinned(true),
                SidebarSection::new([]).content(move |look, _, _| match &rows_view {
                    None => rows(&shared, look).into_any_element(),
                    Some(view) => {
                        *shared.look.borrow_mut() = Some(look.clone());
                        AnyView::from(view.clone())
                            .cached(StyleRefinement::default().w_full().h(px(36. * ROWS as f32)))
                            .into_any_element()
                    }
                }),
            ])
            .active_id("home")
            .hover_enabled(self.shared.dragged.get().is_none())
            .metrics(|m| m.list_min_height = Some(100.))
            .selectors(|s| {
                s.item = Some("item".into());
                s.hover = Some("hover".into());
                s.tip = Some("tip".into());
            });
        div()
            .size_full()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if let Some((row, _)) = this.shared.dragged.get() {
                    let by = event.position.y - this.shared.pressed_at.get();
                    this.shared.dragged.set(Some((row, by)));
                    this.redraw(cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.shared.dragged.set(None);
                    this.redraw(cx);
                }),
            )
            .child(sidebar)
    }
}

struct Beside(Rc<Shared>);

impl Render for Beside {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.beside_drawn.set(self.0.beside_drawn.get() + 1);
        div().size_full()
    }
}

struct Root {
    sidebar: Entity<SidebarView>,
    caches_sidebar: bool,
    beside: Entity<Beside>,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sidebar = AnyView::from(self.sidebar.clone());
        let sidebar = if self.caches_sidebar {
            sidebar
                .cached(StyleRefinement::default().size_full())
                .into_any_element()
        } else {
            sidebar.into_any_element()
        };
        div()
            .size_full()
            .flex()
            .child(div().w(px(248.)).h(px(600.)).child(sidebar))
            .child(
                div()
                    .flex_1()
                    .h(px(600.))
                    .child(AnyView::from(self.beside.clone()).cached(StyleRefinement::default().size_full())),
            )
    }
}

fn window(app: &mut TestAppContext, views: Views) -> (Rc<Shared>, &mut VisualTestContext) {
    let shared = Rc::new(Shared::default());
    let (_, cx) = app.add_window_view(|_, cx| {
        let rows = (views != Views::One).then(|| cx.new(|_| RowsView(shared.clone())));
        Root {
            sidebar: cx.new(|_| SidebarView {
                shared: shared.clone(),
                rows,
            }),
            caches_sidebar: views != Views::RowsApartInAnUncachedView,
            beside: cx.new(|_| Beside(shared.clone())),
        }
    });
    move_to(cx, OUTSIDE);
    frames(cx);
    (shared, cx)
}

/// Over the view beside the sidebar.
const OUTSIDE: Point<Pixels> = Point {
    x: px(900.),
    y: px(300.),
};

/// Runs the frames of the next second as a window does, which draws only the views that asked for it: every motion
/// comes to its end.
fn frames(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    for _ in 0..63 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn at(cx: &mut VisualTestContext, name: &str) -> Bounds<Pixels> {
    // gpui looks up only a `&'static str`.
    cx.debug_bounds(name.to_owned().leak())
        .unwrap_or_else(|| panic!("{name} is not drawn"))
}

fn row(cx: &mut VisualTestContext, n: usize) -> Bounds<Pixels> {
    at(cx, &format!("row-{n}"))
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
}

/// How many times the view beside the sidebar was drawn as `act` was done and every motion it starts went on.
fn beside_drawn_by(shared: &Shared, cx: &mut VisualTestContext, act: impl FnOnce(&mut VisualTestContext)) -> usize {
    let before = shared.beside_drawn.get();
    act(cx);
    frames(cx);
    shared.beside_drawn.get() - before
}

/// The rows whose text is lit.
fn lit(shared: &Shared) -> Vec<usize> {
    let colors = shared.colors.borrow();
    // The last row is out of the window: the pointer never comes over it.
    let muted = colors[ROWS - 1];
    (0..ROWS).filter(|n| colors[*n] != muted).collect()
}

#[gpui::test]
fn the_pointer_over_the_rows_draws_nothing_beside_the_sidebar(app: &mut TestAppContext) {
    for views in EVERY {
        let (shared, cx) = window(app, views);
        assert!(lit(&shared).is_empty(), "{views:?}");
        for n in [2, 3, 4, 5] {
            let place = row(cx, n);
            let drawn = beside_drawn_by(&shared, cx, |cx| move_to(cx, place.center()));
            assert_eq!(drawn, 0, "{views:?}: over row {n}");
            assert_eq!(at(cx, "hover-list").origin.y, place.origin.y, "{views:?}: the ground");
            assert_eq!(lit(&shared), [n], "{views:?}: the text");
            assert_eq!(cx.debug_bounds("tip").is_some(), n % 2 == 1, "{views:?}: the tooltip");
        }
        // To an item of the sidebar's own, back to a row, and out of the sidebar.
        let item = at(cx, "item-inbox").center();
        assert_eq!(beside_drawn_by(&shared, cx, |cx| move_to(cx, item)), 0, "{views:?}");
        assert!(lit(&shared).is_empty(), "{views:?}: over an item");
        assert!(cx.debug_bounds("tip").is_none(), "{views:?}: over an item");
        let place = row(cx, 1).center();
        assert_eq!(beside_drawn_by(&shared, cx, |cx| move_to(cx, place)), 0, "{views:?}");
        assert_eq!(lit(&shared), [1], "{views:?}: back over a row");
        assert_eq!(beside_drawn_by(&shared, cx, |cx| move_to(cx, OUTSIDE)), 0, "{views:?}");
        assert!(lit(&shared).is_empty(), "{views:?}: out of the sidebar");
        assert!(cx.debug_bounds("tip").is_none(), "{views:?}: out of the sidebar");
    }
}

#[gpui::test]
fn the_list_scrolled_under_the_pointer_draws_nothing_beside_the_sidebar(app: &mut TestAppContext) {
    for views in EVERY {
        let (shared, cx) = window(app, views);
        let position = row(cx, 4).center();
        move_to(cx, position);
        frames(cx);
        let drawn = beside_drawn_by(&shared, cx, |cx| {
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(-108.))),
                ..Default::default()
            })
        });
        assert_eq!(drawn, 0, "{views:?}");
        let place = row(cx, 7);
        assert!(place.contains(&position), "{views:?}: three rows on");
        assert_eq!(at(cx, "hover-list").origin.y, place.origin.y, "{views:?}: the ground");
        assert_eq!(lit(&shared), [7], "{views:?}: the text");
        assert_eq!(at(cx, "tip").center().y, place.center().y, "{views:?}: the tooltip");
    }
}

// gpui itself draws the whole window as a button goes down or up over an element with an id (`:active`), so nothing is
// said of the view beside the sidebar for the press and the release.
#[gpui::test]
fn a_row_dragged_draws_nothing_beside_the_sidebar(app: &mut TestAppContext) {
    for views in EVERY {
        let (shared, cx) = window(app, views);
        let from = row(cx, 3).center();
        move_to(cx, from);
        frames(cx);
        assert!(cx.debug_bounds("tip").is_some(), "{views:?}");
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        frames(cx);
        assert!(cx.debug_bounds("tip").is_none(), "{views:?}: pressed");
        for n in [4, 5, 6] {
            let to = from + point(px(0.), px(36. * (n - 3) as f32));
            let drawn = beside_drawn_by(&shared, cx, |cx| {
                cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none())
            });
            assert_eq!(drawn, 0, "{views:?}: dragged over row {n}");
            assert_eq!(row(cx, 3).center().y, to.y, "{views:?}: it follows the pointer");
            assert_eq!(lit(&shared), [3], "{views:?}: dragged over row {n}");
        }
        let to = row(cx, 6);
        cx.simulate_mouse_up(to.center(), MouseButton::Left, Modifiers::none());
        frames(cx);
        // The row went back, and the pointer is over the one that is there.
        assert_eq!(at(cx, "hover-list").origin.y, to.origin.y, "{views:?}: let go");
        assert_eq!(lit(&shared), [6], "{views:?}: let go");
    }
}
