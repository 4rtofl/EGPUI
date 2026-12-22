// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Breadcrumb (<https://easyui.site/components/breadcrumb>).
//!
//! ## Differences from EasyUI
//!
//! - Instead of links (`<a>` and `as`), the `href` of the link that was pressed is passed to
//!   [`Breadcrumb::on_navigate`].
//! - An item's `icon` (a ReactNode) takes an [`IconName`], so that it can be painted to match the text color (GPUI's
//!   svg does not use its parent's text color).
//! - The `layoutId` that moves the hover background between the items is done by measuring the items' positions every
//!   frame and moving the background's position and size with a spring.
//! - There is no `layout="position"`, which moves the later items to their new positions when the hidden items are
//!   opened (they appear in their new positions at once).
//! - There is no `aria-*`.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{animate_bounds, slot_probe, use_slots};
use crate::motion::{self, Spring};
use crate::nav_layout::{focus_after_click, key, key_n, ring};
use crate::pointer::Hover;
use crate::tailwind::TailwindText;
use crate::tailwind::{
    NEUTRAL_100, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_700, NEUTRAL_800, NEUTRAL_900, WHITE,
};
use crate::theme::ActiveTheme;

const SPRING: Spring = Spring::new(500., 40., 0.6);

/// What a [`Breadcrumb`] draws between its items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BreadcrumbSeparator {
    /// A chevron pointing right.
    #[default]
    Chevron,
    /// A `/`.
    Slash,
}

/// A page of a [`Breadcrumb`]'s trail.
pub struct BreadcrumbItem {
    label: SharedString,
    href: Option<SharedString>,
    icon: Option<IconName>,
}

impl BreadcrumbItem {
    /// A page named `label`, with no link: the current page, or one that cannot be opened.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            href: None,
            icon: None,
        }
    }

    /// Where the page is; makes the item a link (unless it is the last).
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

type NavigateHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// A trail of pages, with a pill gliding under the hovered link, that collapses its middle into "…" when it is long.
///
/// ```no_run
/// use egpui::{Breadcrumb, BreadcrumbItem, IconName};
/// # fn view() -> impl gpui::IntoElement {
/// Breadcrumb::new("trail")
///     .items([
///         BreadcrumbItem::new("Home").href("/").icon(IconName::LayoutGrid),
///         BreadcrumbItem::new("Projects").href("/projects"),
///         BreadcrumbItem::new("Breadcrumb"),
///     ])
///     .on_navigate(|href, _, _| println!("open {href}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    separator: BreadcrumbSeparator,
    max_items: usize,
    on_navigate: Option<NavigateHandler>,
}

impl Breadcrumb {
    /// An empty trail. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            separator: BreadcrumbSeparator::default(),
            max_items: 4,
            on_navigate: None,
        }
    }

    /// The pages, from the first to the current one.
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// What is drawn between the items.
    pub fn separator(mut self, separator: BreadcrumbSeparator) -> Self {
        self.separator = separator;
        self
    }

    /// Collapses the middle into "…" when there are more items than this (4 by default).
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = max_items;
        self
    }

    /// Runs `handler` with the `href` of the link that was clicked.
    pub fn on_navigate(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_navigate = Some(Rc::new(handler));
        self
    }
}

#[derive(Default)]
struct State {
    expanded: bool,
    hover: Option<usize>,
    /// The link that had the focus in the last frame, for `onFocus` and `onBlur`.
    focused: Option<usize>,
}

enum Entry {
    Item(usize),
    More,
}

/// The entries drawn for `count` items: the middle collapsed into [`Entry::More`] while `collapsed`.
fn entries(count: usize, max_items: usize, collapsed: bool) -> Vec<Entry> {
    let tail = max_items.saturating_sub(2).max(1);
    let (hidden_from, hidden_to) = (1, count.saturating_sub(tail));
    let mut entries = Vec::new();
    for index in 0..count {
        if collapsed && (hidden_from..hidden_to).contains(&index) {
            if index == hidden_from {
                entries.push(Entry::More);
            }
        } else {
            entries.push(Entry::Item(index));
        }
    }
    entries
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

// The slot the list itself is measured in; the links are measured in the slots of their indices.
const LIST: usize = usize::MAX;

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let radius = cx.theme().rounded_md();
        let pick = |light: u32, dark_color: u32| hsla(if dark { dark_color } else { light });
        let text = pick(NEUTRAL_500, NEUTRAL_400);
        let text_hover = pick(NEUTRAL_900, WHITE);
        let pill = pick(NEUTRAL_100, NEUTRAL_800);
        let separator_color = pick(NEUTRAL_300, NEUTRAL_700);
        let current = pick(NEUTRAL_900, NEUTRAL_100);

        let id = self.id;
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State::default());
        let measured = use_slots(window, cx, key(&id, "bounds"));
        // Each crumb's `<a href>` and the "…" `<button>` are tab stops.
        let focus: Vec<_> = (0..self.items.len())
            .map(|index| keyed_focus(window, cx, key_n(&id, "link-focus", index), true))
            .collect();
        let more_focus = keyed_focus(window, cx, key(&id, "more-focus"), true);
        // `onFocus={() => setHover(entry)}` and `onBlur={() => setHover(null)}`.
        let focused = focus.iter().position(|focus| focus.is_focused(window));
        state.update(cx, |state, cx| {
            if state.focused != focused {
                if focused.is_some() || state.focused.is_some() {
                    state.hover = focused;
                }
                state.focused = focused;
                cx.notify();
            }
        });
        let (expanded, hover) = {
            let state = state.read(cx);
            (state.expanded, state.hover)
        };

        let count = self.items.len();
        let can_collapse = count > self.max_items;
        let tail = self.max_items.saturating_sub(2).max(1);
        let hidden = 1..count.saturating_sub(tail);
        let collapsed = can_collapse && !expanded;

        let separator = |separator: BreadcrumbSeparator| {
            let element = div().flex_none().text_color(separator_color);
            match separator {
                BreadcrumbSeparator::Slash => element.tw_text_sm().child("/"),
                BreadcrumbSeparator::Chevron => {
                    element.child(Icon::new(IconName::ChevronRight).size(px(14.)).color(separator_color))
                }
            }
        };
        // `outline-none focus-visible:ring-2 focus-visible:ring-neutral-400/50
        // dark:focus-visible:ring-neutral-600/60`, with `index.css`'s outline, which `outline-none` keeps.
        let indicator = cx.theme().indicator_active;
        let ring_color = if dark {
            hsla(NEUTRAL_600).alpha(0.6)
        } else {
            hsla(NEUTRAL_400).alpha(0.5)
        };
        let focus_outline = move |element: gpui::Stateful<gpui::Div>, visible: bool| {
            element.when(visible, |element| {
                element
                    .child(ring(radius, 2., ring_color))
                    .child(focus::focus_visible(radius, indicator))
            })
        };
        let link_base = |element: gpui::Stateful<gpui::Div>| {
            element
                .relative()
                .flex()
                .h_7()
                .items_center()
                .gap_1p5()
                .rounded(radius)
                .px_2()
                .tw_text_sm()
        };

        let mut list = div()
            .id(key(&id, "list"))
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_0p5()
            .gap_y_1()
            .text_color(text)
            .child(slot_probe(&measured, LIST))
            .on_hover({
                let state = state.clone();
                move |hovered, _, cx| {
                    if !hovered {
                        state.update(cx, |state, cx| {
                            state.hover = None;
                            cx.notify();
                        });
                    }
                }
            });

        // The pill under the hovered link, drawn first so the links are drawn over it.
        if let Some(target) = hover.and_then(|index| measured.read(cx).relative(index, LIST)) {
            let bounds = animate_bounds(window, cx, &key(&id, "pill"), target, SPRING);
            list = list.child(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded(radius)
                    .bg(pill),
            );
        }

        for (n, entry) in entries(count, self.max_items, collapsed).into_iter().enumerate() {
            let index = match entry {
                Entry::More => {
                    let more = Hover::colors(window, cx, key(&id, "more"));
                    let state = state.clone();
                    let more_visible = focus::is_focus_visible(&more_focus, window, cx);
                    // `useEffect` on `expanded`: the focus moves to the first crumb revealed.
                    let first_revealed = focus.get(hidden.start).cloned();
                    list = list.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_0p5()
                            .child(separator(self.separator))
                            .child(focus_outline(
                                div()
                                    .id(key(&id, "more-button"))
                                    .track_focus(&more_focus)
                                    .relative()
                                    .flex()
                                    .h_7()
                                    .w_8()
                                    .items_center()
                                    .justify_center()
                                    .rounded(radius)
                                    .cursor_pointer()
                                    .bg(more.mix(pill.alpha(0.), pill))
                                    .on_hover(more.listener())
                                    .on_click(move |event, window, cx| {
                                        state.update(cx, |state, cx| {
                                            state.expanded = true;
                                            cx.notify();
                                        });
                                        if let Some(first) = &first_revealed {
                                            focus_after_click(first, event, window, cx);
                                        }
                                    })
                                    .child(Icon::new(IconName::Ellipsis).color(more.mix(text, text_hover))),
                                more_visible,
                            )),
                    );
                    continue;
                }
                Entry::Item(index) => index,
            };

            let item = &self.items[index];
            let last = index == count - 1;
            let revealed = expanded && can_collapse && hidden.contains(&index);
            // `initial={{ opacity: 0, x: -6 }}` only for the crumbs that the "…" reveals.
            let shown = motion::animate_from(
                window,
                cx,
                key_n(&id, "crumb", index),
                if revealed { 0. } else { 1. },
                1.,
                SPRING,
            );

            let link = !last && item.href.is_some();
            let hovered = Hover::colors(window, cx, key_n(&id, "link", index));
            let color = if last {
                current
            } else if link {
                hovered.mix(text, text_hover)
            } else {
                text
            };
            let body = div()
                .relative()
                .flex()
                .items_center()
                .gap_1p5()
                .children(item.icon.map(|icon| Icon::new(icon).color(color)))
                .child(item.label.clone());

            let mut crumb = link_base(div().id(key_n(&id, "crumb-link", index)))
                .text_color(color)
                .when(last, |crumb| crumb.font_weight(FontWeight::MEDIUM));
            if link {
                let href = item.href.clone().unwrap_or_default();
                let on_navigate = self.on_navigate.clone();
                let state = state.clone();
                let on_hover = hovered.listener();
                let visible = focus::is_focus_visible(&focus[index], window, cx);
                crumb = crumb
                    .track_focus(&focus[index])
                    .cursor_pointer()
                    .child(slot_probe(&measured, index))
                    .on_hover(move |hovered, window, cx| {
                        on_hover(hovered, window, cx);
                        if *hovered {
                            state.update(cx, |state, cx| {
                                state.hover = Some(index);
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |event, window, cx| {
                        if crate::focus::clicked_by(event, gpui::KeyboardButton::Enter)
                            && let Some(on_navigate) = &on_navigate
                        {
                            on_navigate(&href, window, cx);
                        }
                    });
                crumb = focus_outline(crumb.child(body), visible);
            } else {
                crumb = crumb.child(body);
            }

            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_0p5()
                    .relative()
                    .left(px(motion::lerp(-6., 0., shown)))
                    .opacity(shown.clamp(0., 1.))
                    .when(n > 0, |crumb| crumb.child(separator(self.separator)))
                    .child(crumb),
            );
        }

        div().child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(count: usize, max_items: usize, collapsed: bool) -> Vec<Option<usize>> {
        entries(count, max_items, collapsed)
            .into_iter()
            .map(|entry| match entry {
                Entry::Item(index) => Some(index),
                Entry::More => None,
            })
            .collect()
    }

    // The collapse keeps the first item and `max_items - 2` (at least 1) at the end, as EasyUI's.
    #[test]
    fn collapses_the_middle() {
        assert_eq!(shown(5, 4, true), [Some(0), None, Some(3), Some(4)]);
        assert_eq!(shown(5, 4, false), [Some(0), Some(1), Some(2), Some(3), Some(4)]);
        assert_eq!(shown(6, 3, true), [Some(0), None, Some(5)]);
        assert_eq!(shown(3, 4, false), [Some(0), Some(1), Some(2)]);
    }
}
