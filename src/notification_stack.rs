//! EasyUI's Notification Stack (<https://easyui.site/components/notification-stack>): notifications stacked as cards,
//! each behind the one before it, that expand into a list; a card dragged right far enough is dismissed.
//!
//! The stack keeps its notifications: it starts from [`NotificationStack::initial_notifications`], and its header
//! adds a sample one ("+ Simulate") and expands or stacks the cards.
//!
//! # EasyUI との違い
//!
//! - A card's `scale` (smaller for each card behind, 0.95 entering and 0.9 leaving) is drawn by narrowing and
//!   shortening the card about its middle without shrinking its content, which the card clips: GPUI cannot scale a
//!   `div` and its text.
//! - A card let go without being dismissed stays where it was dropped, inside its 0 to 100px, with no momentum
//!   (framer-motion's `dragMomentum`) after it.
//! - The stack is as wide as `max-w-sm` (384px) lets it, also while the cards are stacked; on easyui.site it is then
//!   as wide as its header.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    App, BoxShadow, CursorStyle, ElementId, Entity, FocusHandle, FontWeight, Hsla, IntoElement, MouseButton,
    ParentElement, Pixels, Refineable, RenderOnce, SharedString, StyleRefinement, Styled, Window, black, canvas, div,
    point, prelude::*, px, relative, rgb,
};

use crate::focus::is_focus_visible;
use crate::icon::{Icon, IconName};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::overlay::{Ring, SpringValue, child_id, focus_rings, tab_stop, track_pointer};
use crate::tailwind::TailwindText;
use crate::theme::{ActiveTheme, Theme};

/// The kind of a [`NotificationItem`] (EasyUI's `type`): the icon at its left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotificationKind {
    /// A white check in a circle.
    Success,
    /// A light gray "i" (also the icon of a notification with no kind).
    Info,
    /// A gray "!" in a circle.
    Warning,
}

/// A notification of a [`NotificationStack`].
#[derive(Clone, Debug, PartialEq)]
pub struct NotificationItem {
    /// Tells it apart from the others.
    pub id: SharedString,
    /// The heading.
    pub title: SharedString,
    /// The text under the heading.
    pub description: SharedString,
    /// Its icon.
    pub kind: Option<NotificationKind>,
    /// When it came ("2m ago"), next to the heading.
    pub time: Option<SharedString>,
}

impl NotificationItem {
    /// A notification with no kind and no time.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: description.into(),
            kind: None,
            time: None,
        }
    }

    /// Its icon.
    pub fn kind(mut self, kind: NotificationKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// When it came.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }
}

/// EasyUI's three sample notifications, the default of [`NotificationStack::initial_notifications`].
pub fn sample_notifications() -> Vec<NotificationItem> {
    vec![
        NotificationItem::new(
            "1",
            "Deployment Successful",
            "Production build v2.4.0 deployed to edge nodes.",
        )
        .kind(NotificationKind::Success)
        .time("Just now"),
        NotificationItem::new(
            "2",
            "Component Synced",
            "magnetic-button synced from EasyUI GitHub registry.",
        )
        .kind(NotificationKind::Info)
        .time("2m ago"),
        NotificationItem::new("3", "API Limit Warning", "85% of monthly request quota utilized.")
            .kind(NotificationKind::Warning)
            .time("10m ago"),
    ]
}

/// A stack of notification cards. See the [module](self).
///
/// ```no_run
/// use egpui::NotificationStack;
/// # fn view() -> impl gpui::IntoElement {
/// NotificationStack::new("notifications").max_visible(3)
/// # }
/// ```
#[derive(IntoElement)]
pub struct NotificationStack {
    id: ElementId,
    initial_notifications: Vec<NotificationItem>,
    max_visible: usize,
    style: StyleRefinement,
}

impl NotificationStack {
    /// A stack of EasyUI's sample notifications. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            initial_notifications: sample_notifications(),
            max_visible: 3,
            style: StyleRefinement::default(),
        }
    }

    /// The notifications the stack starts with (read the first frame it is drawn).
    pub fn initial_notifications(mut self, notifications: Vec<NotificationItem>) -> Self {
        self.initial_notifications = notifications;
        self
    }

    /// How many cards show while stacked (3).
    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible;
        self
    }
}

impl Styled for NotificationStack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

// `motionTransitions.springResponsive`
const SPRING: Spring = Spring::RESPONSIVE;
// framer-motion's `dragElastic` default, past `dragConstraints={{ left: 0, right: 100 }}`.
const ELASTIC: f32 = 0.5;
const DRAG_MAX: f32 = 100.;
// Dragged right past this, a card is dismissed.
const DISMISS_OFFSET: f32 = 60.;
// The bounce back inside the constraints (`bounceStiffness`/`bounceDamping` with `dragElastic`).
const BOUNCE: Spring = Spring::new(200., 40., 1.);
// The height of a card before it is measured.
const CARD_HEIGHT: f32 = 63.;

/// A card drawn last frame, or leaving.
#[derive(Clone)]
struct Drawn {
    item: NotificationItem,
    /// Where the card's own layout put it (the top of the list while stacked).
    flow: f32,
    /// Where its `y` was going, from `flow`.
    y: f32,
    order: usize,
}

struct StackState {
    items: Vec<NotificationItem>,
    expanded: bool,
    /// The cards drawn the frame before, by id.
    drawn: Vec<Drawn>,
    /// The cards no longer listed or shown, leaving.
    leaving: Vec<Drawn>,
    x: HashMap<SharedString, SpringValue>,
    heights: HashMap<SharedString, f32>,
    width: f32,
    drag: Option<Drag>,
}

struct Drag {
    id: SharedString,
    start: Pixels,
    from: f32,
    offset: f32,
}

/// The card's `x` for a drag that would put it at `x`: free from 0 to 100px, half as far past them.
fn elastic(x: f32) -> f32 {
    if x < 0. {
        x * ELASTIC
    } else if x > DRAG_MAX {
        DRAG_MAX + (x - DRAG_MAX) * ELASTIC
    } else {
        x
    }
}

/// Where each card goes: `y` and `scale` of the card at `index` of `heights`' cards.
fn target(index: usize, heights: &[f32], expanded: bool) -> (f32, f32) {
    if expanded {
        // Expanded, the cards are in the list's flow and moved down 74px more for each before them.
        let flow: f32 = heights[..index].iter().sum();
        (flow + index as f32 * 74., 1.)
    } else {
        (index as f32 * 12., 1. - index as f32 * 0.04)
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn kind_icon(kind: Option<NotificationKind>, theme: &Theme) -> Icon {
    match kind {
        Some(NotificationKind::Success) => Icon::new(IconName::CircleCheck).color(hex(0xffffff)),
        Some(NotificationKind::Warning) => Icon::new(IconName::CircleAlert).color(theme.text_secondary),
        _ => Icon::new(IconName::Info).color(hex(0xececec)),
    }
}

/// A notification "+ Simulate" adds.
fn simulated() -> NotificationItem {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_nanos())
        .unwrap_or_default();
    let (kind, title) = match nanos / 1000 % 3 {
        0 => (NotificationKind::Success, "Cache Invalidation Done"),
        1 => (NotificationKind::Info, "New Webhook Triggered"),
        _ => (NotificationKind::Warning, "High Memory Usage"),
    };
    NotificationItem::new(
        SharedString::from(nanos.to_string()),
        title,
        "Triggered by automated pipeline workflow #841.",
    )
    .kind(kind)
    .time("Just now")
}

impl RenderOnce for NotificationStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let initial = self.initial_notifications;
        let state = window.use_keyed_state(child_id(&id, "state"), cx, |_, _| StackState {
            items: initial,
            expanded: false,
            drawn: Vec::new(),
            leaving: Vec::new(),
            x: HashMap::new(),
            heights: HashMap::new(),
            width: 384.,
            drag: None,
        });
        let theme = cx.theme().clone();

        // The cards shown now; those drawn before but not shown now start leaving.
        let (shown, expanded, count, width) = state.update(cx, |state, _| {
            let shown_count = if state.expanded {
                state.items.len()
            } else {
                state.items.len().min(self.max_visible)
            };
            let shown: Vec<NotificationItem> = state.items[..shown_count].to_vec();
            let gone: Vec<Drawn> = state
                .drawn
                .iter()
                .filter(|drawn| !shown.iter().any(|item| item.id == drawn.item.id))
                .filter(|drawn| !state.leaving.iter().any(|leaving| leaving.item.id == drawn.item.id))
                .cloned()
                .collect();
            for drawn in &gone {
                state
                    .x
                    .entry(drawn.item.id.clone())
                    .or_insert_with(|| SpringValue::new(0.))
                    .spring_to(80., SPRING);
            }
            state.leaving.extend(gone);
            state
                .leaving
                .retain(|leaving| !shown.iter().any(|item| item.id == leaving.item.id));
            (shown, state.expanded, state.items.len(), state.width)
        });

        let heights: Vec<f32> = {
            let state = state.read(cx);
            shown
                .iter()
                .map(|item| state.heights.get(&item.id).copied().unwrap_or(CARD_HEIGHT))
                .collect()
        };

        // Each card, with where it is now: (item, y, scale, opacity, x, order, leaving).
        let mut cards = Vec::new();
        let mut drawn = Vec::new();
        for (index, item) in shown.iter().enumerate() {
            let key =
                |name: &'static str| ElementId::NamedChild(Box::new(child_id(&id, "card")), item.id.clone()).pipe(name);
            let (target_y, target_scale) = target(index, &heights, expanded);
            let flow: f32 = if expanded { heights[..index].iter().sum() } else { 0. };
            let opacity = motion::presence(window, cx, key("presence"), true, SPRING).unwrap_or(0.);
            let y = motion::animate_from(window, cx, key("y"), -20., target_y - flow, SPRING);
            let scale = motion::animate_from(window, cx, key("scale"), 0.95, target_scale, SPRING);
            let order = count - index;
            drawn.push(Drawn {
                item: item.clone(),
                flow,
                y: target_y - flow,
                order,
            });
            cards.push((item.clone(), flow + y, scale, opacity, order, false));
        }
        let leaving: Vec<Drawn> = state.read(cx).leaving.clone();
        let mut left = Vec::new();
        for leaving_card in leaving {
            let item = &leaving_card.item;
            let key =
                |name: &'static str| ElementId::NamedChild(Box::new(child_id(&id, "card")), item.id.clone()).pipe(name);
            let Some(opacity) = motion::presence(window, cx, key("presence"), false, SPRING) else {
                left.push(item.id.clone());
                continue;
            };
            // The motions of `y` keep going; `scale` and `x` move to where it leaves to.
            let y = motion::animate(window, cx, key("y"), leaving_card.y, SPRING);
            let scale = motion::animate(window, cx, key("scale"), 0.9, SPRING);
            cards.push((
                item.clone(),
                leaving_card.flow + y,
                scale,
                opacity,
                leaving_card.order,
                true,
            ));
        }

        let mut moving = false;
        let dragging = state.read(cx).drag.as_ref().map(|drag| drag.id.clone());
        let card_x: HashMap<SharedString, f32> = state.update(cx, |state, _| {
            state.leaving.retain(|leaving| !left.contains(&leaving.item.id));
            for id in &left {
                state.x.remove(id);
                state.heights.remove(id);
            }
            state.drawn = drawn;
            cards
                .iter()
                .map(|(item, ..)| {
                    let x = match &state.drag {
                        Some(drag) if drag.id == item.id => elastic(drag.from + drag.offset),
                        _ => {
                            let (x, still) = state.x.get(&item.id).map(SpringValue::value).unwrap_or((0., false));
                            moving |= still;
                            x
                        }
                    };
                    (item.id.clone(), x)
                })
                .collect()
        });
        if moving {
            window.request_animation_frame();
        }

        // The first card is drawn over the second, and so on; a leaving card stays at its place among them.
        cards.sort_by_key(|card| card.4);
        let flow_height: f32 = heights.iter().sum();

        let natural_heights = state.read(cx).heights.clone();
        let card_elements: Vec<_> = cards
            .into_iter()
            .map(|(item, y, scale, opacity, _, leaving)| {
                let natural = natural_heights.get(&item.id).copied().unwrap_or(CARD_HEIGHT);
                let x = card_x.get(&item.id).copied().unwrap_or(0.);
                let inset_x = (1. - scale) * width / 2.;
                let inset_y = (1. - scale) * natural / 2.;
                let grabbed = dragging.as_ref() == Some(&item.id);
                let item_id = item.id.clone();
                let card_key = ElementId::NamedChild(Box::new(child_id(&id, "card")), item.id.clone());

                let measure = {
                    let state = state.clone();
                    let item_id = item.id.clone();
                    canvas(
                        move |bounds, window, cx| {
                            let height = f32::from(bounds.size.height) + 2.;
                            let changed = state.update(cx, |state, _| {
                                state.heights.insert(item_id.clone(), height) != Some(height)
                            });
                            // Drawn with the height it had before: draw again with this one.
                            if changed {
                                window.request_animation_frame();
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full()
                };

                let dismiss_group = SharedString::from(format!("notification-stack-dismiss-{}", item.id));
                let dismiss_focus = tab_stop(window, cx, card_key.clone().pipe("dismiss-focus"));
                let dismiss = {
                    let state = state.clone();
                    let item_id = item.id.clone();
                    div()
                        .id("dismiss")
                        .group(dismiss_group.clone())
                        .flex_none()
                        .p_0p5()
                        .rounded(theme.rounded())
                        .cursor_pointer()
                        .on_click(move |_, _, cx| {
                            state.update(cx, |state, cx| {
                                state.items.retain(|item| item.id != item_id);
                                cx.notify();
                            })
                        })
                        .child(
                            Icon::new(IconName::X)
                                .size(px(14.))
                                .color(theme.text_subtle)
                                .group_hover_color(dismiss_group, theme.text_primary),
                        )
                        .children(focus_rings(
                            is_focus_visible(&dismiss_focus, window, cx),
                            theme.rounded(),
                            0.,
                            &[Ring::page(&theme)],
                        ))
                };

                let content = div()
                    .absolute()
                    .left(px(-inset_x))
                    .top(px(-inset_y))
                    .w(px(width - 2.))
                    .p(px(14.))
                    .child(measure)
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_start()
                                    .gap_2p5()
                                    .child(div().mt_0p5().flex_none().child(kind_icon(item.kind, &theme)))
                                    .child(
                                        div()
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        div()
                                                            .tw_text_xs()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(theme.text_primary)
                                                            .child(item.title.clone()),
                                                    )
                                                    .children(item.time.clone().map(|time| {
                                                        div()
                                                            .text_size(px(10.))
                                                            .text_color(theme.text_subtle)
                                                            .child(time)
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .mt_0p5()
                                                    .text_size(px(11.))
                                                    .line_height(relative(1.375))
                                                    .text_color(theme.text_secondary)
                                                    .child(item.description.clone()),
                                            ),
                                    ),
                            )
                            .child(dismiss),
                    );

                let start_drag = {
                    let state = state.clone();
                    move |event: &gpui::MouseDownEvent, _: &mut Window, cx: &mut App| {
                        state.update(cx, |state, cx| {
                            let from = state.x.get(&item_id).map(|x| x.value().0).unwrap_or(0.);
                            state.drag = Some(Drag {
                                id: item_id.clone(),
                                start: event.position.x,
                                from,
                                offset: 0.,
                            });
                            cx.notify();
                        })
                    }
                };

                div()
                    .id(card_key)
                    .absolute()
                    .top(px(y + inset_y))
                    .left(px(inset_x + x))
                    .w(px(width * scale))
                    .h(px(natural * scale))
                    .opacity(opacity.clamp(0., 1.))
                    .overflow_hidden()
                    .rounded(theme.rounded_xl())
                    .border_1()
                    .border_color(theme.border)
                    .hover(|style| style.border_color(theme.border_hover))
                    .bg(theme.surface)
                    .shadow(vec![
                        BoxShadow {
                            color: black().opacity(0.1),
                            offset: point(px(0.), px(4.)),
                            blur_radius: px(6.),
                            spread_radius: px(-1.),
                        },
                        BoxShadow {
                            color: black().opacity(0.1),
                            offset: point(px(0.), px(2.)),
                            blur_radius: px(4.),
                            spread_radius: px(-2.),
                        },
                    ])
                    .cursor(if grabbed {
                        CursorStyle::ClosedHand
                    } else {
                        CursorStyle::OpenHand
                    })
                    .when(!leaving, |card| card.on_mouse_down(MouseButton::Left, start_drag))
                    .child(content)
            })
            .collect();

        let drag_tracker = dragging.is_some().then(|| {
            let moved = state.clone();
            let released = state.clone();
            track_pointer(
                move |event, _, cx| {
                    moved.update(cx, |state, cx| {
                        if let Some(drag) = &mut state.drag {
                            drag.offset = f32::from(event.position.x - drag.start);
                            cx.notify();
                        }
                    })
                },
                move |event, _, cx| {
                    released.update(cx, |state, cx| {
                        let Some(drag) = state.drag.take() else { return };
                        let offset = f32::from(event.position.x - drag.start);
                        let x = elastic(drag.from + offset);
                        let value = state.x.entry(drag.id.clone()).or_insert_with(|| SpringValue::new(0.));
                        value.set(x);
                        if offset > DISMISS_OFFSET {
                            state.items.retain(|item| item.id != drag.id);
                        } else if x > DRAG_MAX {
                            value.spring_to(DRAG_MAX, BOUNCE);
                        } else if x < 0. {
                            value.spring_to(0., BOUNCE);
                        }
                        cx.notify();
                    })
                },
            )
        });

        let measure_width = {
            let state = state.clone();
            canvas(
                move |bounds, window, cx| {
                    let width = f32::from(bounds.size.width);
                    let changed = state.update(cx, |state, _| std::mem::replace(&mut state.width, width) != width);
                    if changed {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        };

        let empty = (count == 0).then(|| {
            let opacity = motion::animate_from(window, cx, child_id(&id, "empty"), 0., 1., Tween::FRAMER_DEFAULT);
            div()
                .opacity(opacity)
                .p_6()
                .rounded(theme.rounded_xl())
                .border_1()
                .border_color(theme.border)
                .bg(theme.surface)
                .flex()
                .justify_center()
                .tw_text_xs()
                .text_color(theme.text_subtle)
                .child("No pending notifications")
        });

        // The dismiss buttons take Tab in the cards' order, the first card's first, as in EasyUI's DOM. The cards are
        // drawn the other way round (the first over the second), so each button's focus is held by an empty element
        // drawn here, before them, which clicks the button for Enter and Space.
        let dismiss_stops: Vec<_> = shown
            .iter()
            .map(|item| {
                let card_key = ElementId::NamedChild(Box::new(child_id(&id, "card")), item.id.clone());
                let focus = tab_stop(window, cx, card_key.clone().pipe("dismiss-focus"));
                let state = state.clone();
                let item_id = item.id.clone();
                div()
                    .id(card_key.pipe("dismiss-stop"))
                    .absolute()
                    .size_0()
                    .track_focus(&focus)
                    .on_click(move |_, _, cx| {
                        state.update(cx, |state, cx| {
                            state.items.retain(|item| item.id != item_id);
                            cx.notify();
                        })
                    })
            })
            .collect();

        let simulate_focus = tab_stop(window, cx, child_id(&id, "simulate-focus"));
        let expand_focus = tab_stop(window, cx, child_id(&id, "expand-focus"));
        let header = header(
            &id,
            &state,
            count,
            expanded,
            &theme,
            [
                (simulate_focus.clone(), is_focus_visible(&simulate_focus, window, cx)),
                (expand_focus.clone(), is_focus_visible(&expand_focus, window, cx)),
            ],
        );
        let list_height = if expanded { flow_height.max(140.) } else { 140. };

        let mut root = div()
            .flex()
            .flex_col()
            .gap_3()
            .max_w(px(384.))
            .w_full()
            .child(header)
            .child(
                div()
                    .relative()
                    .min_h(px(140.))
                    .when(count > 0, |list| list.h(px(list_height)))
                    .child(measure_width)
                    .children(empty)
                    .children(dismiss_stops)
                    .children(card_elements)
                    .children(drag_tracker),
            );
        root.style().refine(&self.style);
        root
    }
}

/// The row over the cards: their count, "+ Simulate" and "Expand" or "Stack".
fn header(
    id: &ElementId,
    state: &Entity<StackState>,
    count: usize,
    expanded: bool,
    theme: &Theme,
    [(simulate_focus, simulate_visible), (expand_focus, expand_visible)]: [(FocusHandle, bool); 2],
) -> impl IntoElement {
    let simulate = {
        let state = state.clone();
        div()
            .id(child_id(id, "simulate"))
            .track_focus(&simulate_focus)
            .text_size(px(11.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text_primary)
            .hover(|style| style.text_color(hex(0xffffff)))
            .cursor_pointer()
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| {
                    state.items.insert(0, simulated());
                    cx.notify();
                })
            })
            .child("+ Simulate")
            .children(focus_rings(simulate_visible, px(0.), 0., &[Ring::page(theme)]))
    };
    let toggle = {
        let state = state.clone();
        div()
            .id(child_id(id, "expand"))
            .track_focus(&expand_focus)
            .text_size(px(11.))
            .text_color(theme.text_subtle)
            .hover(|style| style.text_color(theme.text_secondary))
            .cursor_pointer()
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| {
                    state.expanded = !state.expanded;
                    cx.notify();
                })
            })
            .child(if expanded { "Stack" } else { "Expand" })
            .children(focus_rings(expand_visible, px(0.), 0., &[Ring::page(theme)]))
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .px_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_secondary)
                .child(Icon::new(IconName::Bell).size(px(14.)).color(theme.text_subtle))
                .child(format!("Notifications ({count})")),
        )
        .child(div().flex().items_center().gap_2().child(simulate).child(toggle))
}

trait Pipe {
    fn pipe(self, name: &'static str) -> ElementId;
}

impl Pipe for ElementId {
    fn pipe(self, name: &'static str) -> ElementId {
        ElementId::NamedChild(Box::new(self), name.into())
    }
}

#[cfg(test)]
mod tests {
    use super::{elastic, target};

    // Expanded cards are moved down 74px more for each card before them, on top of their place in the list.
    #[test]
    fn cards_stack_and_expand_where_easyui_puts_them() {
        let heights = [63., 63., 80.];
        assert_eq!(target(2, &heights, false), (24., 1. - 2. * 0.04));
        assert_eq!(target(0, &heights, true), (0., 1.));
        assert_eq!(target(2, &heights, true), (63. + 63. + 148., 1.));
    }

    #[test]
    fn a_drag_follows_freely_inside_its_constraints_and_half_as_far_past_them() {
        assert_eq!(elastic(50.), 50.);
        assert_eq!(elastic(-20.), -10.);
        assert_eq!(elastic(140.), 120.);
    }
}
