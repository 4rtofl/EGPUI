//! EasyUI's Stepper (<https://easyui.site/components/stepper>), with its `StepPanels`.
//!
//! ## EasyUI との違い
//!
//! - 今の段の輪が段の間を動く `layoutId` は、丸の位置を毎フレーム測り、輪の位置と大きさを spring で動かす。
//! - 段の間の線が伸びる `scaleX`・`scaleY` は、線の幅・高さの割合を動かす。
//! - 済んだ段の✓（svg の `pathLength`）は、`canvas` に 2 本の角の丸い帯として、伸ばしながら描く。
//! - 横の向きで今の段のほかの名前を隠す `hidden sm:flex` は、ウィンドウの幅が 640px 未満のときに隠す。
//! - `aria-*`・`sr-only` の文と `className` は無い。

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, Point, RenderOnce, SharedString,
    Styled, Window, canvas, div, point, prelude::*, px, relative, rgb,
};

use crate::focus;
use crate::layout::{animate_bounds, slot_probe, use_slots};
use crate::motion::{self, Easing, Spring, Tween};
use crate::nav_layout::{capsule, key, key_n, presence_wait_from, ring, use_tab_stop};
use crate::tailwind::TailwindText;
use crate::tailwind::{
    BREAKPOINT_SM, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_700,
    NEUTRAL_800, NEUTRAL_900, WHITE,
};
use crate::theme::ActiveTheme;

const SPRING: Spring = Spring::new(420., 34., 0.8);
const EASE: Easing = Easing::CubicBezier(0.32, 0.72, 0., 1.);
const FILL: Tween = Tween::new(0.35, EASE);

/// A step of a [`Stepper`].
#[derive(Clone)]
pub struct Step {
    title: SharedString,
    description: Option<SharedString>,
}

impl Step {
    /// A step titled `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
        }
    }

    /// A line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Which way a [`Stepper`] lays out its steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum StepperOrientation {
    /// In a row, joined by lines.
    #[default]
    Horizontal,
    /// In a column, joined by a line down the left.
    Vertical,
}

type StepHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Numbered steps joined by lines that fill as they are done, with a ring gliding to the current one.
///
/// ```no_run
/// use egpui::{Step, Stepper};
/// # fn view(current: usize) -> impl gpui::IntoElement {
/// Stepper::new("steps")
///     .steps([Step::new("Account"), Step::new("Workspace"), Step::new("Launch")])
///     .current(current)
///     .on_step_change(|index, _, _| println!("back to {index}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    steps: Vec<Step>,
    current: usize,
    on_step_change: Option<StepHandler>,
    orientation: StepperOrientation,
}

impl Stepper {
    /// No steps yet, the first one current. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            steps: Vec::new(),
            current: 0,
            on_step_change: None,
            orientation: StepperOrientation::default(),
        }
    }

    /// The steps.
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step>) -> Self {
        self.steps = steps.into_iter().collect();
        self
    }

    /// The index (from 0) of the current step: those before it are done.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    /// Makes the steps done clickable, to go back to them: runs `handler` with the index clicked.
    pub fn on_step_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_step_change = Some(Rc::new(handler));
        self
    }

    /// Which way the steps are laid out.
    pub fn orientation(mut self, orientation: StepperOrientation) -> Self {
        self.orientation = orientation;
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
enum StepState {
    Complete,
    Current,
    Upcoming,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The check of a step done (`M5 12.5l4.5 4.5L19 7.5` in a 24-unit box, stroke 3), drawn `progress` of its length.
fn paint_check(origin: Point<Pixels>, side: f32, progress: f32, color: Hsla, window: &mut Window) {
    let unit = side / 24.;
    let at = |x: f32, y: f32| (x * unit, y * unit);
    let points = [at(5., 12.5), at(9.5, 17.), at(19., 7.5)];
    let lengths: Vec<f32> = points
        .windows(2)
        .map(|pair| ((pair[1].0 - pair[0].0).powi(2) + (pair[1].1 - pair[0].1).powi(2)).sqrt())
        .collect();
    let mut left = lengths.iter().sum::<f32>() * progress.clamp(0., 1.);
    for (pair, length) in points.windows(2).zip(&lengths) {
        if left <= 0. {
            break;
        }
        let drawn = left.min(*length);
        left -= drawn;
        let (dx, dy) = ((pair[1].0 - pair[0].0) / length, (pair[1].1 - pair[0].1) / length);
        let middle = point(
            origin.x + px(pair[0].0 + dx * drawn / 2.),
            origin.y + px(pair[0].1 + dy * drawn / 2.),
        );
        // A capsule `stroke` long covers `drawn` of the line with its round caps, as `stroke-linecap: round` does.
        let stroke = 3. * unit;
        if let Some(path) = capsule(middle, drawn + stroke, stroke, dy.atan2(dx)) {
            window.paint_path(path, color);
        }
    }
}

// The slot the list is measured in; the steps' circles are measured in the slots of their indices.
const LIST: usize = usize::MAX;

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let radius_lg = cx.theme().rounded_lg();
        let indicator_active = cx.theme().indicator_active;
        let pick = |light: u32, dark_color: u32| hsla(if dark { dark_color } else { light });
        let id = self.id;
        let vertical = self.orientation == StepperOrientation::Vertical;
        let count = self.steps.len();
        let current = self.current;
        let wide = window.viewport_size().width >= BREAKPOINT_SM;
        let measured = use_slots(window, cx, key(&id, "bounds"));
        // The checks of the steps already done when first drawn are not drawn again.
        let ready_state = window.use_keyed_state(key(&id, "ready"), cx, |_, _| false);
        let ready = *ready_state.read(cx);
        ready_state.update(cx, |ready, _| *ready = true);

        let mut list = div()
            .relative()
            .flex()
            .when(vertical, |list| list.flex_col())
            .when(!vertical, |list| list.w_full().items_center())
            .child(slot_probe(&measured, LIST));

        // The ring around the current step, drawn first so the steps are drawn over it.
        if let Some(target) = measured.read(cx).relative(current, LIST) {
            let ring = gpui::Bounds {
                origin: target.origin - point(px(5.), px(5.)),
                size: target.size + gpui::size(px(10.), px(10.)),
            };
            let bounds = animate_bounds(window, cx, &key(&id, "ring"), ring, SPRING);
            list = list.child(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded_full()
                    .border_1()
                    .border_color(pick(NEUTRAL_300, NEUTRAL_700)),
            );
        }

        for (index, step) in self.steps.into_iter().enumerate() {
            let state = match index.cmp(&current) {
                std::cmp::Ordering::Less => StepState::Complete,
                std::cmp::Ordering::Equal => StepState::Current,
                std::cmp::Ordering::Greater => StepState::Upcoming,
            };
            let colors = Tween::tailwind(0.3);
            let color = |name: &str, target: Hsla, window: &mut Window, cx: &mut App| {
                let channel = |channel: &str, value: f32, window: &mut Window, cx: &mut App| {
                    motion::animate(
                        window,
                        cx,
                        key_n(&id, &format!("{name}-{channel}"), index),
                        value,
                        colors,
                    )
                };
                // A CSS transition mixes the colors with the alpha premultiplied: a transparent end takes no color.
                let rgba = gpui::Rgba::from(target);
                let a = channel("a", rgba.a, window, cx);
                let premultiplied = |name: &str, value: f32, window: &mut Window, cx: &mut App| {
                    let value = channel(name, value * rgba.a, window, cx);
                    if a > 0. { (value / a).clamp(0., 1.) } else { 0. }
                };
                gpui::Rgba {
                    r: premultiplied("r", rgba.r, window, cx),
                    g: premultiplied("g", rgba.g, window, cx),
                    b: premultiplied("b", rgba.b, window, cx),
                    a,
                }
                .into()
            };
            let (border, bg, text) = match state {
                StepState::Complete => (
                    pick(NEUTRAL_900, WHITE),
                    pick(NEUTRAL_900, WHITE),
                    pick(WHITE, NEUTRAL_900),
                ),
                StepState::Current => (
                    pick(NEUTRAL_900, WHITE),
                    pick(NEUTRAL_900, WHITE).alpha(0.),
                    pick(NEUTRAL_900, WHITE),
                ),
                StepState::Upcoming => (
                    pick(NEUTRAL_200, NEUTRAL_800),
                    pick(NEUTRAL_200, NEUTRAL_800).alpha(0.),
                    pick(NEUTRAL_400, NEUTRAL_500),
                ),
            };
            let border = color("border", border, window, cx);
            let bg = color("bg", bg, window, cx);
            let text = color("text", text, window, cx);
            let title_color = color(
                "title",
                if state == StepState::Upcoming {
                    pick(NEUTRAL_400, NEUTRAL_500)
                } else {
                    pick(NEUTRAL_900, NEUTRAL_100)
                },
                window,
                cx,
            );

            let check = (state == StepState::Complete).then(|| {
                motion::animate_from(
                    window,
                    cx,
                    key_n(&id, "check", index),
                    if ready { 0. } else { 1. },
                    1.,
                    motion::Transition::from(Tween::new(0.3, Easing::EASE_OUT)).delay(0.08),
                )
            });
            let indicator = div()
                .relative()
                .flex()
                .flex_none()
                .size_7()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(border)
                .bg(bg)
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(text)
                .child(slot_probe(&measured, index))
                .child(match check {
                    Some(progress) => canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| paint_check(bounds.origin, 14., progress, text, window),
                    )
                    .size(px(14.))
                    .into_any_element(),
                    None => (index + 1).to_string().into_any_element(),
                });

            let label = (vertical || state == StepState::Current || wide).then(|| {
                div()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .tw_text_sm()
                            .text_color(title_color)
                            .when(state != StepState::Upcoming, |title| {
                                title.font_weight(FontWeight::MEDIUM)
                            })
                            .child(step.title.clone()),
                    )
                    .children(step.description.clone().map(|description| {
                        div()
                            .truncate()
                            .tw_text_xs()
                            .text_color(pick(NEUTRAL_400, NEUTRAL_500))
                            .child(description)
                    }))
            });

            let clickable = self.on_step_change.is_some() && state == StepState::Complete;
            // A done step is a `<button>`, a tab stop, with `outline-none focus-visible:ring-2
            // focus-visible:ring-neutral-400/50 dark:focus-visible:ring-neutral-600/60` and `index.css`'s outline.
            let focus = use_tab_stop(window, cx, key_n(&id, "row-focus", index));
            let focus_visible = clickable && focus::is_focus_visible(&focus, window, cx);
            let row = div()
                .id(key_n(&id, "row", index))
                .relative()
                .flex()
                .gap_3()
                .rounded(radius_lg)
                .map(|row| {
                    if vertical {
                        row.items_start()
                    } else {
                        row.items_center()
                    }
                })
                .child(indicator)
                .children(label)
                .when_some(self.on_step_change.clone().filter(|_| clickable), |row, on_change| {
                    row.track_focus(&focus)
                        .cursor_pointer()
                        .on_click(move |_, window, cx| on_change(&index, window, cx))
                })
                .when(focus_visible, |row| {
                    row.child(ring(
                        radius_lg,
                        2.,
                        pick(NEUTRAL_400, NEUTRAL_600).alpha(if dark { 0.6 } else { 0.5 }),
                    ))
                    .child(focus::focus_visible(radius_lg, indicator_active))
                });

            let filled = motion::animate(
                window,
                cx,
                key_n(&id, "fill", index),
                if index < current { 1. } else { 0. },
                FILL,
            );
            let connector = (index + 1 < count).then(|| {
                let fill = div().absolute().top_0().left_0().bg(pick(NEUTRAL_900, WHITE));
                let line = div().overflow_hidden().bg(pick(NEUTRAL_200, NEUTRAL_800));
                if vertical {
                    line.absolute()
                        .bottom_1()
                        .left(px(13.5))
                        .top(px(34.))
                        .w_px()
                        .child(fill.w_full().h(relative(filled)))
                } else {
                    line.relative()
                        .mx_3()
                        .h_px()
                        .flex_1()
                        .child(fill.h_full().w(relative(filled)))
                }
            });

            let item = div()
                .map(|item| {
                    if vertical {
                        item.relative().when(index + 1 < count, |item| item.pb_7())
                    } else {
                        item.flex().items_center().when(index + 1 < count, |item| item.flex_1())
                    }
                })
                .child(row)
                .children(connector);
            list = list.child(item);
        }
        list
    }
}

/// EasyUI's `StepPanels`: one child per step, the current one sliding in from the way the steps moved.
///
/// ```no_run
/// use egpui::StepPanels;
/// use gpui::ParentElement;
/// # fn view(current: usize) -> impl gpui::IntoElement {
/// StepPanels::new("panels", current).child("Account").child("Workspace")
/// # }
/// ```
#[derive(IntoElement)]
pub struct StepPanels {
    id: ElementId,
    current: usize,
    children: Vec<AnyElement>,
}

impl StepPanels {
    /// Panels showing the `current`th child (from 0). `id` tells them apart from the other elements of their parent.
    pub fn new(id: impl Into<ElementId>, current: usize) -> Self {
        Self {
            id: id.into(),
            current,
            children: Vec::new(),
        }
    }
}

impl ParentElement for StepPanels {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

struct Direction {
    previous: usize,
    direction: f32,
}

impl RenderOnce for StepPanels {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let current = self.current;
        let direction = window.use_keyed_state(key(&id, "direction"), cx, |_, _| Direction {
            previous: current,
            direction: 1.,
        });
        let direction = direction.update(cx, |state, _| {
            if state.previous != current {
                state.direction = if current >= state.previous { 1. } else { -1. };
                state.previous = current;
            }
            state.direction
        });
        let drawn = presence_wait_from(
            window,
            cx,
            &id,
            Some(current),
            |index| key_n(&id, "panel", *index),
            Tween::new(0.18, EASE),
            false,
        );
        let mut panels = div();
        if let Some((index, progress, leaving)) = drawn
            && index < self.children.len()
        {
            let x = if leaving { -24. } else { 24. } * direction * (1. - progress);
            panels = panels.child(
                div()
                    .relative()
                    .left(px(x))
                    .opacity(progress.clamp(0., 1.))
                    .child(self.children.swap_remove(index)),
            );
        }
        panels
    }
}
