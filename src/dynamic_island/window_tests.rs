// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A [`DynamicIsland`] in a window: the size and the place of what it shows, and what the pointer and the keys turn it
//! into.

use std::time::Duration;

use gpui::{
    Bounds, Context, Entity, Modifiers, Pixels, Point, Render, TestAppContext, VisualTestContext, Window, div, point,
    prelude::*, px, size,
};

use super::{DynamicIsland, DynamicIslandState};

/// Far from the island, which is at the top of the window.
const OUTSIDE: Point<Pixels> = Point {
    x: px(500.),
    y: px(600.),
};

type Build = fn(DynamicIsland) -> DynamicIsland;

/// An island, and the states it asked for.
struct Shown {
    build: Build,
    /// What it shows, when its parent keeps that.
    state: Option<DynamicIslandState>,
    asked: Vec<DynamicIslandState>,
}

impl Render for Shown {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let island = DynamicIsland::new("island").on_state_change(move |state, _, cx| {
            view.update(cx, |shown, cx| {
                shown.asked.push(*state);
                if shown.state.is_some() {
                    shown.state = Some(*state);
                }
                cx.notify();
            });
        });
        let island = match self.state {
            Some(state) => island.state(state),
            None => island,
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(20.))
            .child((self.build)(island))
    }
}

fn window(
    app: &mut TestAppContext,
    state: Option<DynamicIslandState>,
    build: Build,
) -> (Entity<Shown>, &mut VisualTestContext) {
    let (shown, cx) = app.add_window_view(|_, _| Shown {
        build,
        state,
        asked: Vec::new(),
    });
    cx.simulate_resize(size(px(1000.), px(700.)));
    move_to(cx, OUTSIDE);
    settle(cx);
    (shown, cx)
}

/// Runs the frames of the next `ms`.
fn run(cx: &mut VisualTestContext, ms: u64) {
    cx.run_until_parked();
    for _ in 0..ms / 10 {
        cx.executor().advance_clock(Duration::from_millis(10));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

/// Runs frames until every motion has come to its end.
fn settle(cx: &mut VisualTestContext) {
    run(cx, 1000);
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
}

fn press(cx: &mut VisualTestContext, at: Point<Pixels>) {
    move_to(cx, at);
    cx.simulate_click(at, Modifiers::none());
}

fn at(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is not drawn"))
}

fn island(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    at(cx, "dynamic-island")
}

/// The place `right` px from the island's right side, half way down its first row.
fn from_right(cx: &mut VisualTestContext, right: f32) -> Point<Pixels> {
    let island = island(cx);
    point(island.right() - px(right), island.top() + px(23.))
}

/// The bounds of `name` from the island's top left corner.
fn in_island(cx: &mut VisualTestContext, name: &'static str) -> [f32; 4] {
    let (bounds, island) = (at(cx, name), island(cx));
    let from = bounds.origin - island.origin;
    [from.x, from.y, bounds.size.width, bounds.size.height].map(|value| f32::from(value).round())
}

fn island_size(cx: &mut VisualTestContext) -> [f32; 2] {
    let size = island(cx).size;
    [size.width, size.height].map(|value| f32::from(value).round())
}

fn take_asked(shown: &Entity<Shown>, cx: &mut VisualTestContext) -> Vec<DynamicIslandState> {
    shown.update(cx, |shown, _| std::mem::take(&mut shown.asked))
}

// The places of EasyUI's buttons, from the island's right side.
const EXPAND: f32 = 23.;
const COLLAPSE: f32 = 27.;
const SHARE: f32 = 68.;
const PROFILE: f32 = 100.;

#[gpui::test]
fn without_the_added_options_the_island_is_easyui_s(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, None, |island| island);
    assert_eq!(island_size(cx), [82., 46.]);
    assert_eq!(in_island(cx, "dynamic-island-avatar"), [9., 9., 28., 28.]);

    // The pointer over it does nothing, and a press on `+` opens it.
    let expand = from_right(cx, EXPAND);
    move_to(cx, expand);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), []);
    press(cx, expand);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), [Expanded]);
    let expanded = island_size(cx);
    assert!(expanded[0] > 200. && expanded[1] == 46., "{expanded:?}");
    assert_eq!(in_island(cx, "dynamic-island-avatar"), [13., 9., 28., 28.]);

    // It stays open without the pointer, until a press outside it, Esc or its button.
    move_to(cx, OUTSIDE);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), []);
    press(cx, OUTSIDE);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), [Collapsed]);
    assert_eq!(island_size(cx), [82., 46.]);
    press(cx, expand);
    settle(cx);
    cx.simulate_keystrokes("escape");
    settle(cx);
    press(cx, expand);
    settle(cx);
    let collapse = from_right(cx, COLLAPSE);
    press(cx, collapse);
    settle(cx);
    assert_eq!(
        take_asked(&shown, cx),
        [Expanded, Collapsed, Expanded, Collapsed],
        "Esc, then the button"
    );

    // The profile card and the links, which a press outside collapses too.
    press(cx, expand);
    settle(cx);
    let profile = from_right(cx, PROFILE);
    press(cx, profile);
    settle(cx);
    assert_eq!(island_size(cx)[0], 382.);
    assert_eq!(in_island(cx, "dynamic-island-avatar"), [17., 17., 48., 48.]);
    press(cx, OUTSIDE);
    settle(cx);
    press(cx, expand);
    settle(cx);
    let share = from_right(cx, SHARE);
    press(cx, share);
    settle(cx);
    assert_eq!(island_size(cx)[1], 46.);
    assert!(cx.debug_bounds("dynamic-island-avatar").is_none());
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!(
        take_asked(&shown, cx),
        [Expanded, Profile, Collapsed, Expanded, Share, Collapsed]
    );
    assert_eq!(island_size(cx), [82., 46.]);
}
