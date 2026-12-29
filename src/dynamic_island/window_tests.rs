// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A [`DynamicIsland`] in a window: the size and the place of what it shows, and what the pointer and the keys turn it
//! into.

use std::time::Duration;

use gpui::{
    Bounds, Context, Entity, Hsla, Modifiers, MouseButton, MouseExitEvent, Pixels, Point, Render, ScaledPixels,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, rgb, size,
};

use super::{DynamicIsland, DynamicIslandState};
use crate::theme::Theme;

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

fn show(shown: &Entity<Shown>, cx: &mut VisualTestContext, state: DynamicIslandState) {
    shown.update(cx, |shown, cx| {
        shown.state = Some(state);
        cx.notify();
    });
    settle(cx);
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

const CLOSE_DELAY: Duration = Duration::from_millis(250);

/// The color of the border of the avatar's content.
const MARK: u32 = 0xff5500;

/// The island with a part of the caller's in each place that takes one.
fn filled(island: DynamicIsland) -> DynamicIsland {
    island
        .avatar_content(
            div()
                .debug_selector(|| "mark".into())
                .size_full()
                .border_1()
                .border_color(rgb(MARK)),
        )
        .expanded_content(div().debug_selector(|| "row".into()).w(px(200.)).h(px(28.)))
        .list_title(div().debug_selector(|| "title".into()).child("GitHub"))
        .list_content(px(264.), div().debug_selector(|| "list".into()).w_full().h(px(180.)))
}

fn filled_with_hover(island: DynamicIsland) -> DynamicIsland {
    filled(island).expand_on_hover(CLOSE_DELAY)
}

#[gpui::test]
fn the_avatar_s_content_is_in_the_collapsed_and_the_expanded_island(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled);
    assert_eq!(island_size(cx), [82., 46.]);
    assert_eq!(in_island(cx, "mark"), [9., 9., 28., 28.]);
    show(&shown, cx, Expanded);
    assert_eq!(in_island(cx, "mark"), [13., 9., 28., 28.]);
    show(&shown, cx, List);
    assert_eq!(
        in_island(cx, "mark"),
        [13., 9., 28., 28.],
        "where the expanded island has it"
    );
}

#[gpui::test]
fn the_expanded_content_takes_the_place_of_the_greeting_and_the_buttons(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled);
    assert!(cx.debug_bounds("row").is_none());
    show(&shown, cx, Expanded);
    // The avatar, a gap of 10, the content, and nothing else.
    assert_eq!(in_island(cx, "row"), [51., 9., 200., 28.]);
    assert_eq!(island_size(cx), [264., 46.]);
}

#[gpui::test]
fn the_list_has_the_width_given_and_goes_back_to_expanded(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Expanded), filled);
    show(&shown, cx, List);
    // The title's row (32) and the line under it (6 + 1 + 6), in a padding of 6 and the border.
    assert_eq!(island_size(cx), [264., 239.]);
    assert_eq!(in_island(cx, "list"), [7., 52., 250., 180.]);
    assert!(cx.debug_bounds("title").is_some());
    assert!(cx.debug_bounds("row").is_none());

    // A press inside it, then one outside.
    let inside = at(cx, "list").center();
    press(cx, inside);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), []);
    press(cx, OUTSIDE);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), [Expanded]);
    assert_eq!(island_size(cx), [264., 46.]);
    assert!(cx.debug_bounds("list").is_none());

    show(&shown, cx, List);
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!(take_asked(&shown, cx), [Expanded]);

    show(&shown, cx, List);
    let back = from_right(cx, 21.);
    press(cx, back);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), [Expanded], "the title's button");
}

#[gpui::test]
fn a_list_without_a_title_is_its_content_alone(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (_, cx) = window(app, Some(List), |island| {
        island.list_content(px(200.), div().debug_selector(|| "list".into()).w_full().h(px(80.)))
    });
    assert_eq!(island_size(cx), [200., 94.]);
    assert_eq!(in_island(cx, "list"), [7., 7., 186., 80.]);
    assert!(cx.debug_bounds("dynamic-island-avatar").is_none());
}

#[gpui::test]
fn a_list_wider_than_the_window_stays_in_it(app: &mut TestAppContext) {
    let (_, cx) = window(app, Some(DynamicIslandState::List), |island| {
        island.list_content(px(3000.), div().w_full().h(px(80.)))
    });
    assert_eq!(island_size(cx)[0], 968.);
}

#[gpui::test]
fn the_size_springs_to_the_list_and_back(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Expanded), filled);
    for (state, from, to) in [(List, 46., 239.), (Expanded, 239., 46.)] {
        shown.update(cx, |shown, cx| {
            shown.state = Some(state);
            cx.notify();
        });
        run(cx, 80);
        let height = island_size(cx)[1];
        assert!(
            height > 50. && height < 235.,
            "{state:?}: on its way from {from} to {to}, at {height}"
        );
        settle(cx);
        assert_eq!(island_size(cx)[1], to, "{state:?}");
    }
}

#[gpui::test]
fn the_pointer_over_the_island_opens_it_until_it_leaves(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    for state in [None, Some(Collapsed)] {
        let (shown, cx) = window(app, state, filled_with_hover);
        let over = island(cx).center();
        move_to(cx, over);
        run(cx, 20);
        assert_eq!(take_asked(&shown, cx), [Expanded]);
        settle(cx);
        assert_eq!(island_size(cx), [264., 46.]);

        // It closes once the pointer has been away for as long as was given.
        move_to(cx, OUTSIDE);
        run(cx, 200);
        assert_eq!(take_asked(&shown, cx), []);
        run(cx, 100);
        assert_eq!(take_asked(&shown, cx), [Collapsed]);
        settle(cx);
        assert_eq!(island_size(cx), [82., 46.]);

        // The pointer that comes back before that keeps it open.
        move_to(cx, over);
        settle(cx);
        move_to(cx, OUTSIDE);
        run(cx, 200);
        move_to(cx, over);
        settle(cx);
        assert_eq!(take_asked(&shown, cx), [Expanded]);
    }
}

/// The faintest the avatar's content is drawn in the frames of the next `ms`: 0 when it is not drawn in one of them.
fn faintest_mark(cx: &mut VisualTestContext, ms: u64) -> f32 {
    let color = Hsla::from(rgb(MARK));
    let mut faintest = 1_f32;
    for _ in 0..ms / 10 {
        run(cx, 10);
        let drawn = cx.update(|window, _| {
            let quads = window.painted_quads();
            let mark = quads
                .iter()
                .map(|quad| quad.border_color)
                .find(|border| border.a > 0. && (border.h - color.h).abs() < 1e-3 && (border.s - color.s).abs() < 1e-3);
            mark.map_or(0., |mark| mark.a)
        });
        faintest = faintest.min(drawn);
    }
    faintest
}

#[gpui::test]
fn the_avatar_stays_as_the_pointer_opens_and_closes_the_island(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    let over = island(cx).center();
    move_to(cx, over);
    assert!(faintest_mark(cx, 600) > 0.99, "as it opens");
    assert_eq!(in_island(cx, "mark"), [13., 9., 28., 28.]);
    move_to(cx, OUTSIDE);
    assert!(faintest_mark(cx, 800) > 0.99, "as it closes");
    assert_eq!(in_island(cx, "mark"), [9., 9., 28., 28.]);
    // The pointer that comes back while the island closes.
    move_to(cx, over);
    settle(cx);
    move_to(cx, OUTSIDE);
    run(cx, 320);
    move_to(cx, over);
    assert!(faintest_mark(cx, 600) > 0.99, "as it opens again on its way");
    assert_eq!(
        take_asked(&shown, cx),
        [Expanded, Collapsed, Expanded, Collapsed, Expanded]
    );
}

/// Shows `state`, without waiting for the motion to it.
fn start(shown: &Entity<Shown>, cx: &mut VisualTestContext, state: DynamicIslandState) {
    shown.update(cx, |shown, cx| {
        shown.state = Some(state);
        cx.notify();
    });
}

#[gpui::test]
fn the_avatar_stays_as_the_island_turns_into_a_list_with_a_title_and_back(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Expanded), filled_with_hover);
    for state in [List, Expanded] {
        start(&shown, cx, state);
        assert!(faintest_mark(cx, 800) > 0.99, "to {state:?}");
        assert_eq!(in_island(cx, "mark"), [13., 9., 28., 28.], "{state:?}");
    }
    // Back before it has become the list.
    start(&shown, cx, List);
    run(cx, 80);
    start(&shown, cx, Expanded);
    assert!(faintest_mark(cx, 800) > 0.99, "back on its way");
}

#[gpui::test]
fn the_avatar_goes_as_the_island_turns_into_a_list_without_a_title(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Expanded), |island| {
        let mut island = filled_with_hover(island);
        island.list_title = None;
        island
    });
    start(&shown, cx, List);
    settle(cx);
    assert!(cx.debug_bounds("mark").is_none());
    start(&shown, cx, Expanded);
    assert!(faintest_mark(cx, 600) < 0.5, "it fades in with the expanded island");
    assert!(faintest_mark(cx, 100) > 0.99);
}

#[gpui::test]
fn without_expand_on_hover_the_avatar_fades_in_with_what_is_shown(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled);
    for state in [Expanded, List, Expanded] {
        start(&shown, cx, state);
        assert!(faintest_mark(cx, 600) < 0.5, "to {state:?}");
    }
}

#[gpui::test]
fn a_pointer_that_only_crosses_the_island_leaves_it_closed(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    let over = island(cx).center();
    // Both moves before the next frame.
    move_to(cx, over);
    move_to(cx, OUTSIDE);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), [Expanded, Collapsed]);
}

#[gpui::test]
fn the_pointer_that_leaves_the_window_from_the_island_closes_it(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    let over = island(cx).center();
    // Twice: the pointer that comes back opens it again.
    for _ in 0..2 {
        move_to(cx, over);
        settle(cx);
        // No move tells of it, and gpui goes on giving the pointer's last place in the window.
        cx.simulate_event(MouseExitEvent {
            position: over,
            ..Default::default()
        });
        settle(cx);
        assert_eq!(take_asked(&shown, cx), [Expanded, Collapsed]);
    }
}

#[gpui::test]
fn a_drag_over_the_island_leaves_it_closed(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    let over = island(cx).center();
    cx.simulate_mouse_down(OUTSIDE, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(over, Some(MouseButton::Left), Modifiers::none());
    settle(cx);
    assert_eq!(take_asked(&shown, cx), []);
}

#[gpui::test]
fn the_list_stays_without_the_pointer(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    let over = island(cx).center();
    move_to(cx, over);
    settle(cx);
    show(&shown, cx, List);
    take_asked(&shown, cx);
    move_to(cx, OUTSIDE);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), []);
    // Back in the expanded island that the pointer opened, nothing holds it open.
    press(cx, OUTSIDE);
    run(cx, 200);
    assert_eq!(take_asked(&shown, cx), [Expanded]);
    run(cx, 100);
    assert_eq!(take_asked(&shown, cx), [Collapsed]);
}

#[gpui::test]
fn an_island_opened_by_its_button_stays_without_the_pointer(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    // As a finger does: a press with no move before it.
    let expand = from_right(cx, EXPAND);
    cx.simulate_click(expand, Modifiers::none());
    settle(cx);
    move_to(cx, OUTSIDE);
    settle(cx);
    press(cx, OUTSIDE);
    settle(cx);
    assert_eq!(shown.read_with(cx, |shown, _| shown.state), Some(Expanded));

    // Also after the list.
    show(&shown, cx, List);
    press(cx, OUTSIDE);
    settle(cx);
    assert_eq!(shown.read_with(cx, |shown, _| shown.state), Some(Expanded));

    // Once closed, the pointer opens and closes it again.
    cx.simulate_keystrokes("escape");
    settle(cx);
    take_asked(&shown, cx);
    move_to(cx, expand);
    settle(cx);
    move_to(cx, OUTSIDE);
    settle(cx);
    assert_eq!(take_asked(&shown, cx), [Expanded, Collapsed]);
}

#[gpui::test]
fn an_island_its_parent_opened_stays_without_the_pointer(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    show(&shown, cx, Expanded);
    assert_eq!(take_asked(&shown, cx), []);
}

#[gpui::test]
fn an_island_closed_under_the_pointer_stays_closed(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    let (shown, cx) = window(app, Some(Collapsed), filled_with_hover);
    let over = island(cx).center();
    move_to(cx, over);
    settle(cx);
    take_asked(&shown, cx);
    show(&shown, cx, Collapsed);
    move_to(cx, over + point(px(2.), px(0.)));
    settle(cx);
    assert_eq!(take_asked(&shown, cx), []);
}

/// The ground the island is drawn on: that of the painted box with the island's bounds.
fn ground(cx: &mut VisualTestContext) -> Hsla {
    let bounds = island(cx);
    let near = |a: ScaledPixels, b: ScaledPixels| (a.as_f32() - b.as_f32()).abs() < 1.;
    cx.update(|window, _| {
        let bounds = bounds.scale(window.scale_factor());
        let grounds: Vec<_> = window
            .painted_quads()
            .iter()
            .filter(|quad| near(quad.bounds.size.width, bounds.size.width))
            .filter(|quad| near(quad.bounds.origin.y, bounds.origin.y))
            .filter_map(|quad| quad.background.as_solid())
            .filter(|ground| ground.a > 0.)
            .collect();
        // gpui paints a rounded box in pieces side by side, each with the box's bounds.
        let ground = *grounds.first().expect("the island has a ground");
        assert!(grounds.iter().all(|piece| *piece == ground), "{grounds:?}");
        ground
    })
}

#[gpui::test]
fn opaque_fills_the_same_ground_all_the_way(app: &mut TestAppContext) {
    use DynamicIslandState::*;
    for (theme, color) in [(Theme::dark(), 0x141416), (Theme::light(), 0xffffff)] {
        app.update(|cx| cx.set_global(theme));
        let color = Hsla::from(rgb(color));
        for (build, alpha) in [
            (filled as Build, 0.95),
            (|island| filled(island).opaque(false), 0.95),
            (|island| filled(island).opaque(true), 1.),
        ] {
            let (shown, cx) = window(app, Some(Collapsed), build);
            for state in [Collapsed, Expanded, List, Expanded, Profile, Share] {
                start(&shown, cx, state);
                run(cx, 80);
                assert_eq!(ground(cx), color.alpha(alpha), "on the way to {state:?}");
                settle(cx);
                assert_eq!(ground(cx), color.alpha(alpha), "{state:?}");
            }
        }
    }
}
