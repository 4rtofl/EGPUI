// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's SlidePagination (<https://easyui.site/components/slide-pagination>).
//!
//! ## Differences from EasyUI
//!
//! - For the `layoutId` that moves the current page's background, the buttons' positions are measured every frame, and
//!   the background's position and size are moved by a spring.
//! - `aria-*` and `className` are not offered.

use std::rc::Rc;

use gpui::{App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Styled, Window, div, prelude::*, px};

use crate::focus::{self, focus_ring, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{animate_bounds, slot_probe, use_slots};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::nav_layout::{key, key_n};
use crate::pointer::Hover;
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Page buttons, with the current page's background sliding to the page picked, and the far pages collapsed into
/// "…".
///
/// ```no_run
/// use egpui::SlidePagination;
/// # fn view(page: usize) -> impl gpui::IntoElement {
/// SlidePagination::new("pages", 12)
///     .page(page)
///     .on_change(|page, _, _| println!("page {page}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct SlidePagination {
    id: ElementId,
    page_count: usize,
    page: Option<usize>,
    default_page: usize,
    sibling_count: usize,
    on_change: Option<ChangeHandler>,
    show_controls: bool,
}

impl SlidePagination {
    /// `page_count` pages, from 1. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>, page_count: usize) -> Self {
        Self {
            id: id.into(),
            page_count,
            page: None,
            default_page: 1,
            sibling_count: 1,
            on_change: None,
            show_controls: true,
        }
    }

    /// The current page, kept by the parent: a click then only calls [`SlidePagination::on_change`].
    pub fn page(mut self, page: usize) -> Self {
        self.page = Some(page);
        self
    }

    /// The page shown at first (1 by default), while [`SlidePagination::page`] is not given.
    pub fn default_page(mut self, page: usize) -> Self {
        self.default_page = page;
        self
    }

    /// How many pages are shown on each side of the current one (1 by default).
    pub fn sibling_count(mut self, sibling_count: usize) -> Self {
        self.sibling_count = sibling_count;
        self
    }

    /// Runs `handler` with the page picked.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Whether the previous and next buttons are shown (true by default).
    pub fn show_controls(mut self, show_controls: bool) -> Self {
        self.show_controls = show_controls;
        self
    }
}

/// A page button, or `None` for "…".
fn range(page_count: usize, current: usize, siblings: usize) -> Vec<Option<usize>> {
    let total = siblings * 2 + 5;
    if page_count <= total {
        return (1..=page_count).map(Some).collect();
    }
    let left = current.saturating_sub(siblings).max(1);
    let right = (current + siblings).min(page_count);
    let (left_ellipsis, right_ellipsis) = (left > 2, right + 1 < page_count);
    let run = |from: usize, count: usize| (from..from + count).map(Some);
    let mut items = Vec::new();
    match (left_ellipsis, right_ellipsis) {
        (false, true) => {
            items.extend(run(1, 3 + siblings * 2));
            items.extend([None, Some(page_count)]);
        }
        (true, false) => {
            items.extend([Some(1), None]);
            items.extend(run(page_count + 1 - (3 + siblings * 2), 3 + siblings * 2));
        }
        (true, true) => {
            items.extend([Some(1), None]);
            items.extend(run(left, siblings * 2 + 1));
            items.extend([None, Some(page_count)]);
        }
        (false, false) => {}
    }
    items
}

// The slot the list is measured in; the page buttons are measured in the slots of their pages.
const LIST: usize = usize::MAX;

impl RenderOnce for SlidePagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id;
        let page_count = self.page_count;
        let clamp = move |page: usize| page.max(1).min(page_count);
        let default_page = clamp(self.default_page);
        let state = window.use_keyed_state(key(&id, "page"), cx, |_, _| default_page);
        let controlled = self.page.is_some();
        let current = self.page.unwrap_or(*state.read(cx));
        let measured = use_slots(window, cx, key(&id, "bounds"));

        let set = {
            let (state, on_change) = (state.clone(), self.on_change.clone());
            Rc::new(move |next: usize, window: &mut Window, cx: &mut App| {
                let next = clamp(next);
                if !controlled {
                    state.update(cx, |page, cx| {
                        *page = next;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(&next, window, cx);
                }
            })
        };

        let control = |name: &str, icon: IconName, disabled: bool, target: usize, window: &mut Window, cx: &mut App| {
            let hover = Hover::colors(window, cx, key(&id, name));
            let shown = if disabled { 0. } else { hover.progress };
            let set = set.clone();
            // A `<button>`: a tab stop unless disabled.
            let focus = keyed_focus(window, cx, key(&id, &format!("{name}-focus")), true);
            let focus_visible = !disabled && focus::is_focus_visible(&focus, window, cx);
            div()
                .id(key(&id, &format!("{name}-button")))
                .relative()
                .flex()
                .flex_none()
                .size_8()
                .items_center()
                .justify_center()
                .rounded(theme.rounded_md())
                .border_1()
                .border_color(motion::mix_css(theme.border, theme.border_hover, shown))
                .bg(motion::mix_css(
                    theme.surface_raised.alpha(0.),
                    theme.surface_raised,
                    shown,
                ))
                .on_hover(hover.listener())
                .map(|button| {
                    if disabled {
                        button.opacity(0.3).cursor_not_allowed()
                    } else {
                        button
                            .track_focus(&focus)
                            .cursor_pointer()
                            .on_click(move |_, window, cx| set(target, window, cx))
                    }
                })
                .child(Icon::new(icon).size(px(14.)).color(motion::mix_css(
                    theme.text_secondary,
                    theme.text_primary,
                    shown,
                )))
                // `.focus-ring:focus-visible`
                .when(focus_visible, |button| {
                    // The button has a border: the ring goes outside it.
                    button.child(focus::outline_with_border(
                        theme.rounded_md(),
                        1.,
                        1.,
                        1.,
                        theme.accent_ring,
                    ))
                })
        };
        let previous = self.show_controls.then(|| {
            control(
                "previous",
                IconName::ChevronLeft,
                current <= 1,
                current.saturating_sub(1),
                window,
                cx,
            )
        });
        let next = self.show_controls.then(|| {
            control(
                "next",
                IconName::ChevronRight,
                current >= page_count,
                current + 1,
                window,
                cx,
            )
        });

        let mut list = div()
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .child(slot_probe(&measured, LIST));
        if let Some(target) = measured.read(cx).relative(current, LIST) {
            let bounds = animate_bounds(window, cx, &key(&id, "indicator"), target, Spring::SNAPPY);
            list = list.child(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded(theme.rounded_md())
                    .bg(theme.text_primary)
                    .border_1()
                    .border_color(theme.text_primary)
                    .tw_shadow_xs(),
            );
        }
        for item in range(page_count, current, self.sibling_count) {
            let Some(page) = item else {
                list = list.child(
                    div()
                        .flex()
                        .size_8()
                        .items_center()
                        .justify_center()
                        .tw_text_xs()
                        .text_color(theme.text_muted)
                        .child("…"),
                );
                continue;
            };
            let active = page == current;
            let hover = Hover::colors(window, cx, key_n(&id, "page", page));
            let activeness = motion::animate(
                window,
                cx,
                key_n(&id, "page-active", page),
                if active { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let idle = 1. - activeness;
            let set = set.clone();
            let focus = keyed_focus(window, cx, key_n(&id, "page-focus", page), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            list = list.child(
                div()
                    .id(key_n(&id, "page-button", page))
                    .track_focus(&focus)
                    .relative()
                    .flex()
                    .size_8()
                    .items_center()
                    .justify_center()
                    .rounded(theme.rounded_md())
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .text_color(motion::mix_css(
                        hover.mix(theme.text_secondary, theme.text_primary),
                        theme.bg,
                        activeness,
                    ))
                    .bg(theme.surface_raised.alpha(hover.progress * idle))
                    .child(slot_probe(&measured, page))
                    .on_hover(hover.listener())
                    .on_click(move |_, window, cx| set(page, window, cx))
                    .child(div().relative().child(page.to_string()))
                    .when(focus_visible, |button| {
                        button.child(focus_ring(theme.rounded_md(), theme.accent_ring))
                    }),
            );
        }

        div()
            .flex()
            .items_center()
            .gap_1()
            .children(previous)
            .child(list)
            .children(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages(page_count: usize, current: usize) -> String {
        range(page_count, current, 1)
            .into_iter()
            .map(|item| item.map_or("…".to_owned(), |page| page.to_string()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    // The same ranges as EasyUI's for 12 pages and one sibling.
    #[test]
    fn collapses_far_pages() {
        assert_eq!(pages(7, 4), "1 2 3 4 5 6 7");
        assert_eq!(pages(12, 1), "1 2 3 4 5 … 12");
        assert_eq!(pages(12, 3), "1 2 3 4 5 … 12");
        assert_eq!(pages(12, 4), "1 … 3 4 5 … 12");
        assert_eq!(pages(12, 6), "1 … 5 6 7 … 12");
        assert_eq!(pages(12, 10), "1 … 8 9 10 11 12");
        assert_eq!(pages(12, 12), "1 … 8 9 10 11 12");
    }
}
