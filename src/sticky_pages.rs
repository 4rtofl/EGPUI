// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Sticky Pages (<https://easyui.site/components/sticky-pages>).
//!
//! ## Differences from EasyUI
//!
//! - GPUI has no `position: sticky`, so the position of each page's place is measured every frame, and the page is
//!   drawn shifted down so that it stops at `top_offset + index × stack_offset` from the top edge of the scrolled
//!   element. It does not move past the bottom edge of the column of pages (the same as sticky). The scrolled element
//!   is taken as a [`ScrollHandle`]. The position where a page stops is measured from the outside of that element's
//!   border.
//! - In EasyUI, `rounded`, `shadow` and `border` are only declared and nothing is drawn for them. Here they are drawn
//!   as their descriptions say: the top corners are rounded with `rounded-t-3xl`, a shadow that is Tailwind's
//!   `shadow-2xl` turned upward is added, and a 1px line of `white/10` is drawn along the top edge.
//! - `pageHeight` is taken in px in place of a CSS string, and its default is the window's height (`100vh`).
//! - `className` is not offered.

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, ScrollHandle,
    SharedString, Styled, Window, div, px, relative, rgb,
};

use crate::layout::{slot_probe_in, use_slots};
use crate::nav_layout::key;
use crate::tailwind::TailwindText;
use crate::tailwind::{SKY_400, SKY_800, SKY_950, SLATE_400, WHITE};
use crate::text::TrackedText;
use crate::theme::ActiveTheme;

/// A page of a [`StickyPages`], given as data.
#[derive(Default)]
pub struct StickyPageItem {
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    description: Option<SharedString>,
    badge: Option<SharedString>,
    content: Option<AnyElement>,
    bg: Option<Hsla>,
}

impl StickyPageItem {
    /// A page with nothing on it yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The big heading.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The line over the heading, followed by the page's number.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// The text under the heading.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A tag at the top.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// What the page shows in place of the title, the subtitle, the description and the badge.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// The page's background (`#090A0F` by default).
    pub fn bg(mut self, bg: impl Into<Hsla>) -> Self {
        self.bg = Some(bg.into());
        self
    }
}

/// EasyUI's `StickyPage`: a page given as children of a [`StickyPages`], filling the page.
#[derive(IntoElement, Default)]
pub struct StickyPage {
    children: Vec<AnyElement>,
}

impl StickyPage {
    /// An empty page.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for StickyPage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StickyPage {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().relative().size_full().children(self.children)
    }
}

/// Pages that, as their scrolled element scrolls, stop at its top one after another and stack over each other.
///
/// ```no_run
/// use egpui::{StickyPageItem, StickyPages};
/// # fn view(scroll: gpui::ScrollHandle) -> impl gpui::IntoElement {
/// StickyPages::new("pages", scroll)
///     .pages([
///         StickyPageItem::new().title("First").subtitle("Intro"),
///         StickyPageItem::new().title("Second").subtitle("Details"),
///     ])
///     .stack_offset(24.)
/// # }
/// ```
#[derive(IntoElement)]
pub struct StickyPages {
    id: ElementId,
    scroll: ScrollHandle,
    pages: Vec<StickyPageItem>,
    children: Vec<AnyElement>,
    page_height: Option<Pixels>,
    top_offset: f32,
    stack_offset: f32,
    rounded: bool,
    shadow: bool,
    border: bool,
}

impl StickyPages {
    /// No pages yet, inside the element that `scroll` tracks. `id` tells them apart from the other elements of their
    /// parent.
    pub fn new(id: impl Into<ElementId>, scroll: ScrollHandle) -> Self {
        Self {
            id: id.into(),
            scroll,
            pages: Vec::new(),
            children: Vec::new(),
            page_height: None,
            top_offset: 0.,
            stack_offset: 0.,
            rounded: true,
            shadow: true,
            border: true,
        }
    }

    /// The pages, as data. Children given with `child` or `children` are drawn instead, one page each.
    pub fn pages(mut self, pages: impl IntoIterator<Item = StickyPageItem>) -> Self {
        self.pages = pages.into_iter().collect();
        self
    }

    /// The height of each page (the window's height by default).
    pub fn page_height(mut self, height: Pixels) -> Self {
        self.page_height = Some(height);
        self
    }

    /// How far (in px) under the scrolled element's top the first page stops (0 by default).
    pub fn top_offset(mut self, offset: f32) -> Self {
        self.top_offset = offset;
        self
    }

    /// How much lower (in px) each page stops than the one before: 0 covers it, 24 leaves its top showing.
    pub fn stack_offset(mut self, offset: f32) -> Self {
        self.stack_offset = offset;
        self
    }

    /// Whether the pages' top corners are rounded (true by default).
    pub fn rounded(mut self, rounded: bool) -> Self {
        self.rounded = rounded;
        self
    }

    /// Whether the pages cast a shadow up over the page under them (true by default).
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// Whether the pages have a faint line along their top edge (true by default).
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }
}

impl ParentElement for StickyPages {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// How far a page laid out from `top` to `bottom` is moved down to stop at `stop`, without leaving its column, which
/// ends at `end` (all in the same coordinates).
fn sticky_shift(top: f32, bottom: f32, stop: f32, end: f32) -> f32 {
    (stop - top).min(end - bottom).max(0.)
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// EasyUI's `DefaultPageContent`.
fn default_content(page: StickyPageItem, index: usize, total: usize, mono: SharedString) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size_full()
        .px_12()
        .text_center()
        .max_w(px(896.))
        .mx_auto()
        .children(page.badge.map(|badge| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .px_3()
                .py_1()
                .mb_6()
                .rounded_full()
                .tw_text_xs()
                .font_family(mono.clone())
                .font_weight(FontWeight::MEDIUM)
                .text_color(hsla(SKY_400))
                .bg(hsla(SKY_950).alpha(0.6))
                .border_1()
                .border_color(hsla(SKY_800).alpha(0.6))
                .child(badge)
        }))
        .children(page.subtitle.map(|subtitle| {
            div()
                .mb_2()
                .tw_text_xs()
                .font_family(mono.clone())
                .text_color(hsla(SLATE_400))
                // `tracking-widest`
                .child(TrackedText::new(format!("{} • 0{} / 0{total}", subtitle.to_uppercase(), index + 1), 0.1).wrap())
        }))
        .children(page.title.map(|title| {
            div()
                .text_size(px(60.))
                .line_height(relative(1.25))
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_color(hsla(WHITE))
                // `tracking-tight`
                .child(TrackedText::new(title, -0.025).wrap())
        }))
        .children(page.description.map(|description| {
            div()
                .mt_4()
                .tw_text_lg()
                .max_w(px(576.))
                .text_color(hsla(SLATE_400))
                .child(description)
        }))
        .into_any_element()
}

// The slot the column of pages is measured in; each page's place is measured in the slot of its index.
const COLUMN: usize = usize::MAX;

impl RenderOnce for StickyPages {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = cx.theme().radius * 2.2;
        let mono = cx.theme().font_mono.clone();
        let id = self.id;
        let scroll = self.scroll;
        let measured = use_slots(window, cx, key(&id, "bounds"));
        let page_height = self.page_height.unwrap_or(window.viewport_size().height);

        let pages: Vec<(AnyElement, Option<Hsla>)> = if self.children.is_empty() {
            let total = self.pages.len();
            self.pages
                .into_iter()
                .enumerate()
                .map(|(index, mut page)| {
                    let bg = page.bg;
                    let content = page
                        .content
                        .take()
                        .unwrap_or_else(|| default_content(page, index, total, mono.clone()));
                    (content, bg)
                })
                .collect()
        } else {
            self.children.into_iter().map(|child| (child, None)).collect()
        };

        let offset = f32::from(scroll.offset().y);
        let stop_at = f32::from(scroll.bounds().top()) + self.top_offset;
        let column_end = measured
            .read(cx)
            .get(COLUMN)
            .map(|column| f32::from(column.bottom()) + offset);

        let mut column = div()
            .relative()
            .w_full()
            .child(slot_probe_in(&measured, COLUMN, &scroll));
        for (index, (content, bg)) in pages.into_iter().enumerate() {
            let shift = match (measured.read(cx).get(index), column_end) {
                (Some(place), Some(end)) => sticky_shift(
                    f32::from(place.top()) + offset,
                    f32::from(place.bottom()) + offset,
                    stop_at + index as f32 * self.stack_offset,
                    end,
                ),
                _ => 0.,
            };
            let mut page = div()
                .relative()
                .size_full()
                .overflow_hidden()
                .bg(bg.unwrap_or(hsla(0x090a0f)));
            if self.rounded {
                page = page.rounded_t(radius);
            }
            if self.shadow {
                page = page.shadow(vec![crate::theme::shadow(
                    0.,
                    -25.,
                    50.,
                    -12.,
                    gpui::black().alpha(0.25),
                )]);
            }
            if self.border {
                page = page.border_t_1().border_color(gpui::white().alpha(0.1));
            }
            column = column.child(
                div()
                    .relative()
                    .w_full()
                    .h(page_height)
                    .child(slot_probe_in(&measured, index, &scroll))
                    .child(
                        div()
                            .absolute()
                            .top(px(shift))
                            .left_0()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(page.child(div().relative().size_full().flex().flex_col().child(content))),
                    ),
            );
        }
        column
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // As CSS's sticky: no move before the page reaches its stop, then as far as the scroll, until the column ends.
    #[test]
    fn pages_stop_until_their_column_ends() {
        assert_eq!(sticky_shift(100., 400., 0., 1000.), 0.);
        assert_eq!(sticky_shift(-50., 250., 0., 1000.), 50.);
        assert_eq!(sticky_shift(-50., 250., 16., 1000.), 66.);
        assert_eq!(sticky_shift(-900., -600., 0., 100.), 700.);
    }
}
