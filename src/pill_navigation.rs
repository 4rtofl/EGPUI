//! EasyUI's Pill Navigation (<https://easyui.site/components/pill-navigation>).
//!
//! ## EasyUI との違い
//!
//! - 選んだ項目の背景が動く `layoutId` は、項目の位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
//! - 押したときに縮む `whileTap`（`scale: 0.96`・`0.95`）と、下の段が出入りするときの `scale: 0.96` は無い（div は
//!   拡大・縮小できない）。下の段は opacity と上下の位置だけが動く。
//! - 全体の大きさが変わるときの `layout` の動きは無い（すぐ新しい大きさになる）。
//! - 上の段の `shadow-inner`（内側の影）と、下の段の `backdrop-blur-md` は無い。`prefers-reduced-motion` は見ない。
//! - `aria-*` と `role` は無い。
//! - 子の項目の `badge` は、EasyUI でも描かれないので持たない。

use std::rc::Rc;

use gpui::{
    App, BoxShadow, ElementId, FontWeight, Hsla, IntoElement, KeyDownEvent, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, point, prelude::*, px, rgb,
};

use crate::focus::{self, focus_ring};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Tween};
use crate::nav_layout::{
    Hover, animate_bounds, key, key_n, measure, presence_wait, use_focus, use_measured, use_tab_stop,
};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

/// An entry of a [`PillNavigationItem`]'s submenu.
#[derive(Clone)]
pub struct PillSubItem {
    id: SharedString,
    label: SharedString,
}

impl PillSubItem {
    /// An entry named `id` among its siblings, labelled `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// An item of a [`PillNavigation`]'s main bar.
#[derive(Clone)]
pub struct PillNavigationItem {
    id: SharedString,
    label: SharedString,
    children: Vec<PillSubItem>,
}

impl PillNavigationItem {
    /// An item named `id` among the others, labelled `label`, with no submenu.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
        }
    }

    /// The submenu shown under the bar while this item is picked.
    pub fn children(mut self, children: impl IntoIterator<Item = PillSubItem>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

/// What a [`PillNavigation`] passes to [`PillNavigation::on_change`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PillNavigationChange {
    /// The picked item of the main bar.
    pub id: SharedString,
    /// The picked entry of its submenu, if it has one.
    pub sub_id: Option<SharedString>,
}

type ChangeHandler = Rc<dyn Fn(&PillNavigationChange, &mut Window, &mut App) + 'static>;

/// EasyUI's items when none are given: Overview, Motion (with a submenu), Access, and Code (with a submenu).
pub fn default_items() -> Vec<PillNavigationItem> {
    vec![
        PillNavigationItem::new("overview", "Overview"),
        PillNavigationItem::new("motion", "Motion").children([
            PillSubItem::new("springs", "Spring Physics"),
            PillSubItem::new("caustics", "Liquid Caustics"),
            PillSubItem::new("gestures", "Gesture Drag"),
        ]),
        PillNavigationItem::new("access", "Access"),
        PillNavigationItem::new("code", "Code").children([
            PillSubItem::new("react", "React JSX"),
            PillSubItem::new("tailwind", "Tailwind v3"),
        ]),
    ]
}

/// A capsule of items with a white pill gliding to the picked one, and the picked item's submenu below it.
///
/// ```no_run
/// use egpui::PillNavigation;
/// # fn view() -> impl gpui::IntoElement {
/// PillNavigation::new("nav").on_change(|change, _, _| println!("{change:?}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct PillNavigation {
    id: ElementId,
    items: Vec<PillNavigationItem>,
    default_value: Option<SharedString>,
    default_sub_value: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl PillNavigation {
    /// A navigation of [`default_items`]. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: default_items(),
            default_value: None,
            default_sub_value: None,
            on_change: None,
        }
    }

    /// The items of the main bar.
    pub fn items(mut self, items: impl IntoIterator<Item = PillNavigationItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The item picked at first (the first one by default).
    pub fn default_value(mut self, id: impl Into<SharedString>) -> Self {
        self.default_value = Some(id.into());
        self
    }

    /// The submenu entry picked at first (none by default).
    pub fn default_sub_value(mut self, id: impl Into<SharedString>) -> Self {
        self.default_sub_value = Some(id.into());
        self
    }

    /// Runs `handler` when an item or a submenu entry is picked.
    pub fn on_change(mut self, handler: impl Fn(&PillNavigationChange, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

struct State {
    active: SharedString,
    active_sub: Option<SharedString>,
    submenu_open: bool,
}

impl State {
    fn active_item<'a>(&self, items: &'a [PillNavigationItem]) -> Option<&'a PillNavigationItem> {
        items.iter().find(|item| item.id == self.active).or(items.first())
    }

    /// Picks an item of the main bar: a second click on an item with a submenu opens or closes the submenu.
    fn select_main(&mut self, items: &[PillNavigationItem], id: &SharedString) -> Option<PillNavigationChange> {
        let item = items.iter().find(|item| item.id == *id);
        if *id == self.active && item.is_some_and(|item| !item.children.is_empty()) {
            self.submenu_open = !self.submenu_open;
            return None;
        }
        self.active = id.clone();
        self.submenu_open = true;
        self.active_sub = item
            .and_then(|item| item.children.first())
            .map(|child| child.id.clone());
        Some(PillNavigationChange {
            id: id.clone(),
            sub_id: self.active_sub.clone(),
        })
    }

    fn select_sub(&mut self, sub_id: &SharedString) -> PillNavigationChange {
        self.active_sub = Some(sub_id.clone());
        PillNavigationChange {
            id: self.active.clone(),
            sub_id: Some(sub_id.clone()),
        }
    }

    /// What a key does: ←/→ move along the bar, ↓/↑ along the submenu, Esc closes the submenu.
    fn key(&mut self, items: &[PillNavigationItem], key: &str) -> Option<Option<PillNavigationChange>> {
        let index = items.iter().position(|item| item.id == self.active)?;
        let count = items.len();
        let children = self
            .active_item(items)
            .map(|item| item.children.clone())
            .unwrap_or_default();
        let sub_index = || {
            children
                .iter()
                .position(|child| Some(&child.id) == self.active_sub.as_ref())
        };
        match key {
            "right" => Some(self.select_main(items, &items[(index + 1) % count].id.clone())),
            "left" => Some(self.select_main(items, &items[(index + count - 1) % count].id.clone())),
            "down" if !children.is_empty() => {
                // findIndex is -1 for none, so ↓ then picks the first.
                let next = sub_index().map_or(0, |sub| (sub + 1) % children.len());
                Some(Some(self.select_sub(&children[next].id)))
            }
            "up" if !children.is_empty() => {
                let len = children.len();
                // As JavaScript's `(-1 - 1 + len) % len` when none is picked.
                let previous = sub_index().map_or((2 * len - 2) % len, |sub| (sub + len - 1) % len);
                Some(Some(self.select_sub(&children[previous].id)))
            }
            "escape" => {
                self.submenu_open = false;
                Some(None)
            }
            _ => None,
        }
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

// The slot the main bar is measured in; its items are measured in the slots of their indices.
const MAIN: usize = usize::MAX;

/// The slot of the `entry`th entry of the submenu of the `item`th item (`None` for the submenu itself): each submenu
/// has slots of its own, so one entering never uses the bounds of the one that left.
fn sub_slot(item: usize, entry: Option<usize>) -> usize {
    const SUB: usize = 1 << 16;
    const ENTRIES: usize = 1 << 8;
    SUB + item * ENTRIES + entry.map_or(ENTRIES - 1, |entry| entry)
}

impl RenderOnce for PillNavigation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id;
        let items = Rc::new(self.items);
        let first = items.first().map(|item| item.id.clone()).unwrap_or_default();
        let (default_value, default_sub_value) = (self.default_value, self.default_sub_value);
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            active: default_value.unwrap_or(first),
            active_sub: default_sub_value,
            submenu_open: true,
        });
        let measured = use_measured(window, cx, key(&id, "bounds"));
        // The `tabIndex={0}` root, which takes the arrow keys and Escape from the items too.
        let focus = use_tab_stop(window, cx, key(&id, "focus"));
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let on_change = self.on_change;

        let (active, active_sub, submenu_open, active_item) = {
            let state = state.read(cx);
            (
                state.active.clone(),
                state.active_sub.clone(),
                state.submenu_open,
                state.active_item(&items).cloned(),
            )
        };
        let has_submenu = active_item.as_ref().is_some_and(|item| !item.children.is_empty());

        let notify = {
            let on_change = on_change.clone();
            move |change: Option<PillNavigationChange>, window: &mut Window, cx: &mut App| {
                if let (Some(change), Some(on_change)) = (change, &on_change) {
                    on_change(&change, window, cx);
                }
            }
        };
        let notify = Rc::new(notify);

        let ink = hsla(0x050505);
        let mut bar = div()
            .relative()
            .flex()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme.bg)
            .p_1()
            .child(measure(&measured, MAIN));
        let active_index = items.iter().position(|item| item.id == active);
        if let Some(target) = active_index.and_then(|index| measured.read(cx).relative(index, MAIN)) {
            let bounds = animate_bounds(window, cx, &key(&id, "main-indicator"), target, Spring::MORPH);
            bar = bar.child(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded_full()
                    .bg(hsla(0xfafafa))
                    .shadow(vec![BoxShadow {
                        color: gpui::black().alpha(0.35),
                        offset: point(px(0.), px(2.)),
                        blur_radius: px(8.),
                        spread_radius: px(0.),
                    }]),
            );
        }
        for (index, item) in items.iter().enumerate() {
            let is_active = item.id == active;
            let hover = Hover::colors(window, cx, key_n(&id, "item", index));
            let activeness = motion::animate(
                window,
                cx,
                key_n(&id, "item-active", index),
                if is_active { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let color = motion::mix_css(hover.mix(theme.text_secondary, theme.text_primary), ink, activeness);
            // `tabIndex={active ? 0 : -1}`
            let item_focus = use_focus(window, cx, key_n(&id, "item-focus", index)).tab_stop(is_active);
            let item_visible = focus::is_focus_visible(&item_focus, window, cx);
            let turn = motion::animate(
                window,
                cx,
                key_n(&id, "chevron", index),
                if is_active && submenu_open { 180. } else { 0. },
                Tween::tailwind(0.2),
            );
            let item_id = item.id.clone();
            let (state, items, notify) = (state.clone(), items.clone(), notify.clone());
            bar = bar.child(
                div()
                    .id(key_n(&id, "item-button", index))
                    .track_focus(&item_focus)
                    .relative()
                    .flex()
                    .min_h_8()
                    .items_center()
                    .gap_1p5()
                    .rounded_full()
                    .px_4()
                    .py_1p5()
                    .tw_text_xs()
                    .font_weight(if is_active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(color)
                    .cursor_pointer()
                    .child(measure(&measured, index))
                    .on_hover(hover.listener())
                    .on_click(move |_, window, cx| {
                        let change = state.update(cx, |state, cx| {
                            cx.notify();
                            state.select_main(&items, &item_id)
                        });
                        notify(change, window, cx);
                    })
                    .child(div().relative().child(item.label.clone()))
                    .when(!item.children.is_empty(), |button| {
                        button.child(
                            Icon::new(IconName::ChevronDown)
                                .size(px(12.))
                                .color(if is_active { ink } else { theme.text_subtle })
                                .rotate(gpui::Radians(turn.to_radians())),
                        )
                    })
                    // `.focus-ring:focus-visible`
                    .when(item_visible, |button| {
                        button.child(focus_ring(px(9999.), theme.accent_ring))
                    }),
            );
        }

        let submenu = presence_wait(
            window,
            cx,
            &id,
            (has_submenu && submenu_open)
                .then(|| active_item.clone())
                .flatten()
                .map(|item| item.id),
            |item| key(&id, &format!("submenu-{item}")),
            Spring::GENTLE,
        );
        let submenu = submenu.and_then(|(item_id, progress, leaving)| {
            let item_index = items.iter().position(|item| item.id == item_id)?;
            let item = items[item_index].clone();
            let y = if leaving { -4. } else { -6. } * (1. - progress);
            let mut row = div()
                .relative()
                .top(px(y))
                .opacity(progress.clamp(0., 1.))
                .flex()
                .items_center()
                .gap_1()
                .rounded_full()
                .border_1()
                .border_color(hsla(0x171717))
                .bg(theme.bg.alpha(0.9))
                .p_1()
                .shadow(vec![BoxShadow {
                    color: gpui::black().alpha(0.35),
                    offset: point(px(0.), px(8.)),
                    blur_radius: px(20.),
                    spread_radius: px(0.),
                }])
                .child(measure(&measured, sub_slot(item_index, None)));
            let sub_index = item
                .children
                .iter()
                .position(|child| Some(&child.id) == active_sub.as_ref());
            if let Some(target) = sub_index.and_then(|index| {
                measured
                    .read(cx)
                    .relative(sub_slot(item_index, Some(index)), sub_slot(item_index, None))
            }) {
                let bounds = animate_bounds(
                    window,
                    cx,
                    &key(&id, &format!("sub-indicator-{item_id}")),
                    target,
                    Spring::MORPH,
                );
                row = row.child(
                    div()
                        .absolute()
                        .left(bounds.origin.x)
                        .top(bounds.origin.y)
                        .w(bounds.size.width)
                        .h(bounds.size.height)
                        .rounded_full()
                        .bg(hsla(0x2e2e2e))
                        .border_1()
                        .border_color(hsla(0x404040))
                        .tw_shadow_xs(),
                );
            }
            for (index, child) in item.children.iter().enumerate() {
                let is_active = Some(&child.id) == active_sub.as_ref();
                let hover = Hover::colors(window, cx, key(&id, &format!("sub-{item_id}-{index}")));
                let color = if is_active {
                    theme.text_primary
                } else {
                    hover.mix(theme.text_subtle, theme.text_secondary)
                };
                let child_id = child.id.clone();
                let (state, notify) = (state.clone(), notify.clone());
                let sub_focus = use_tab_stop(window, cx, key(&id, &format!("sub-focus-{item_id}-{index}")));
                let sub_visible = focus::is_focus_visible(&sub_focus, window, cx);
                row = row.child(
                    div()
                        .id(SharedString::from(format!("{id}-sub-{item_id}-{index}")))
                        .track_focus(&sub_focus)
                        .relative()
                        .flex()
                        .min_h_7()
                        .items_center()
                        .rounded_full()
                        .px_3()
                        .py_1()
                        .text_size(px(11.))
                        .font_weight(if is_active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(color)
                        .cursor_pointer()
                        .child(measure(&measured, sub_slot(item_index, Some(index))))
                        .on_hover(hover.listener())
                        .on_click(move |_, window, cx| {
                            let change = state.update(cx, |state, cx| {
                                cx.notify();
                                state.select_sub(&child_id)
                            });
                            notify(Some(change), window, cx);
                        })
                        .child(div().relative().child(child.label.clone()))
                        .when(sub_visible, |button| {
                            button.child(focus_ring(px(9999.), theme.accent_ring))
                        }),
                );
            }
            Some(row)
        });

        let on_key = {
            let (state, items, notify) = (state.clone(), items.clone(), notify.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let handled = state.update(cx, |state, cx| {
                    let handled = state.key(&items, &event.keystroke.key);
                    if handled.is_some() {
                        cx.notify();
                    }
                    handled
                });
                if let Some(change) = handled {
                    cx.stop_propagation();
                    notify(change, window, cx);
                }
            }
        };

        div()
            .id(key(&id, "nav"))
            .track_focus(&focus)
            .on_key_down(on_key)
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(bar)
            .children(submenu)
            // `:where([tabindex]):focus-visible` of `index.css`
            .when(focus_visible, |nav| {
                nav.child(focus::focus_visible(px(0.), theme.indicator_active))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State {
            active: "motion".into(),
            active_sub: Some("springs".into()),
            submenu_open: true,
        }
    }

    // The keys wrap around both bars; a slip in the modular arithmetic still compiles.
    #[test]
    fn keys_move_along_the_bars_and_wrap() {
        let items = default_items();
        let mut state = state();
        state.key(&items, "up");
        assert_eq!(state.active_sub.as_ref().map(|sub| sub.as_ref()), Some("gestures"));
        state.key(&items, "down");
        assert_eq!(state.active_sub.as_ref().map(|sub| sub.as_ref()), Some("springs"));
        state.key(&items, "left");
        assert_eq!(state.active.as_ref(), "overview");
        state.key(&items, "left");
        assert_eq!(state.active.as_ref(), "code");
        assert_eq!(state.active_sub.as_ref().map(|sub| sub.as_ref()), Some("react"));
    }

    #[test]
    fn a_second_click_toggles_the_submenu() {
        let items = default_items();
        let mut state = state();
        assert_eq!(state.select_main(&items, &"motion".into()), None);
        assert!(!state.submenu_open);
        state.select_main(&items, &"motion".into());
        assert!(state.submenu_open);
    }
}
