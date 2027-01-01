// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The list over the composer that offers what the text typed could be: the skills after a "/", the emoji after a ":".
//! It comes in from below its place and fades; one highlight glides to the row that is picked.
//!
//! [`PromptSuggestions`] draws the list from the rows the caller gives ([`PromptSuggestionRow`]): what a row shows is the
//! caller's, and so are the keys that pick (the arrows, Tab, Enter, Escape) and what a click does. The list keeps the
//! rows it last showed while it goes.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement, IntoElement, MouseMoveEvent, ParentElement,
    RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, deferred, div, prelude::*, px,
};

use crate::motion::{self, Easing, Spring, Tween};
use crate::pressable::child_id;
use crate::tailwind::TailwindShadow;
use crate::theme::ActiveTheme;

use super::{hex, tone};

type Content = Rc<dyn Fn() -> AnyElement>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type MoveHandler = Rc<dyn Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static>;

/// A row of a [`PromptSuggestions`] list.
#[derive(Clone)]
pub struct PromptSuggestionRow {
    id: ElementId,
    content: Content,
    note: bool,
    selector: Option<SharedString>,
    on_click: Option<ClickHandler>,
    on_mouse_move: Option<MoveHandler>,
}

impl PromptSuggestionRow {
    /// A row `id` tells apart from the others, that shows what `content` builds, between its padding.
    pub fn new(id: impl Into<ElementId>, content: impl Fn() -> AnyElement + 'static) -> Self {
        Self {
            id: id.into(),
            content: Rc::new(content),
            note: false,
            selector: None,
            on_click: None,
            on_mouse_move: None,
        }
    }

    /// A line that says something in place of rows, as why there are none: it fills the list to its edges, outside the
    /// padding the rows have, and is picked by nothing. Give the list no active row.
    pub fn note(id: impl Into<ElementId>, content: impl Fn() -> AnyElement + 'static) -> Self {
        Self {
            note: true,
            ..Self::new(id, content)
        }
    }

    /// Names the row for a window test.
    pub fn selector(mut self, name: impl Into<SharedString>) -> Self {
        self.selector = Some(name.into());
        self
    }

    /// Runs `handler` when the row is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` as the pointer moves over the row: the place to pick it.
    pub fn on_mouse_move(mut self, handler: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_mouse_move = Some(Rc::new(handler));
        self
    }
}

/// The colors of a [`PromptSuggestions`] list.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct PromptSuggestionsColors {
    /// The list's ground.
    pub background: Hsla,
    /// The border round it.
    pub border: Hsla,
    /// The ground of the row that is picked.
    pub highlight: Hsla,
}

/// The sizes and motions of a [`PromptSuggestions`] list.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct PromptSuggestionsMetrics {
    /// The list's corners.
    pub radius: f32,
    /// The room round the rows.
    pub padding: f32,
    /// A row's height.
    pub row_height: f32,
    /// A row's corners.
    pub row_radius: f32,
    /// The room between what a row holds.
    pub gap: f32,
    /// The room at a row's sides.
    pub row_padding_x: f32,
    /// The room over and under what a row holds.
    pub row_padding_y: f32,
    /// The room between the list and the box it is over.
    pub offset: f32,
    /// The tallest the list is before it scrolls.
    pub max_height: f32,
    /// How far below its place the list is as it comes in.
    pub rise: f32,
    /// How far below its place it is as it goes.
    pub fall: f32,
    /// How the list comes in.
    pub enter: Tween,
    /// How the list goes.
    pub exit: Tween,
    /// The spring the highlight glides to the row picked by.
    pub glide: Spring,
}

/// The names a window test finds a [`PromptSuggestions`] list by. None has a name by default.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PromptSuggestionsSelectors {
    /// The list.
    pub list: Option<SharedString>,
}

type Edit<T> = Box<dyn Fn(&mut T)>;

/// What the list showed last, for it to go with.
#[derive(Default)]
struct Memory {
    rows: Vec<PromptSuggestionRow>,
    active: Option<usize>,
}

/// The list. See the [module](self).
#[derive(IntoElement)]
pub struct PromptSuggestions {
    id: ElementId,
    rows: Vec<PromptSuggestionRow>,
    shown: bool,
    active: Option<usize>,
    scroll: Option<ScrollHandle>,
    animated: bool,
    colors: Option<Edit<PromptSuggestionsColors>>,
    metrics: Option<Edit<PromptSuggestionsMetrics>>,
    selectors: Option<Edit<PromptSuggestionsSelectors>>,
}

impl PromptSuggestions {
    /// A list `id` tells apart from the others, over the box it is a child of (which must be `relative`).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rows: Vec::new(),
            shown: false,
            active: None,
            scroll: None,
            animated: true,
            colors: None,
            metrics: None,
            selectors: None,
        }
    }

    /// The rows, and with them that the list is shown. Give none while it is not: it goes, with the rows it showed.
    pub fn rows(mut self, rows: impl IntoIterator<Item = PromptSuggestionRow>) -> Self {
        self.rows = rows.into_iter().collect();
        self.shown = !self.rows.is_empty();
        self
    }

    /// The row picked, by its place among the rows (none while none is).
    pub fn active(mut self, active: Option<usize>) -> Self {
        self.active = active;
        self
    }

    /// The scroll handle of the list, kept by the caller: the arrows scroll to the row they pick with
    /// [`PromptSuggestions::scroll_to_row`]. Its own otherwise.
    pub fn scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    /// Scrolls the list of `scroll` to its row `row`. The highlight is the list's first child, before the rows.
    pub fn scroll_to_row(scroll: &ScrollHandle, row: usize) {
        scroll.scroll_to_item(row + 1);
    }

    /// Whether the list moves as it comes and goes, and the highlight glides (`true`).
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Changes the theme's colors of the list.
    pub fn colors(mut self, edit: impl Fn(&mut PromptSuggestionsColors) + 'static) -> Self {
        self.colors = Some(Box::new(edit));
        self
    }

    /// Changes the sizes and motions of the list.
    pub fn metrics(mut self, edit: impl Fn(&mut PromptSuggestionsMetrics) + 'static) -> Self {
        self.metrics = Some(Box::new(edit));
        self
    }

    /// Names the list for a window test.
    pub fn selectors(mut self, edit: impl Fn(&mut PromptSuggestionsSelectors) + 'static) -> Self {
        self.selectors = Some(Box::new(edit));
        self
    }
}

impl RenderOnce for PromptSuggestions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let mut colors = PromptSuggestionsColors {
            background: tone(dark, gpui::white(), hex(0x161617)),
            border: tone(dark, gpui::black().opacity(0.08), gpui::white().opacity(0.1)),
            highlight: tone(dark, gpui::black().opacity(0.05), gpui::white().opacity(0.07)),
        };
        if let Some(edit) = &self.colors {
            edit(&mut colors);
        }
        let mut metrics = PromptSuggestionsMetrics {
            radius: 16.,
            padding: 6.,
            row_height: 38.,
            row_radius: 12.,
            gap: 12.,
            row_padding_x: 12.,
            row_padding_y: 6.,
            offset: 8.,
            max_height: 256.,
            rise: 6.,
            fall: 4.,
            enter: Tween::new(0.14, Easing::CubicBezier(0.23, 1., 0.32, 1.)),
            exit: Tween::new(0.1, Easing::EASE_IN_OUT),
            glide: Spring::new(520., 40., 0.6),
        };
        if let Some(edit) = &self.metrics {
            edit(&mut metrics);
        }
        let mut selectors = PromptSuggestionsSelectors::default();
        if let Some(edit) = &self.selectors {
            edit(&mut selectors);
        }
        let memory = window.use_keyed_state(child_id(&self.id, "memory"), cx, |_, _| Memory::default());
        if self.shown {
            let (rows, active) = (self.rows.clone(), self.active);
            memory.update(cx, |memory, _| {
                memory.rows = rows;
                memory.active = active;
            });
        }
        let progress = motion::presence(
            window,
            cx,
            child_id(&self.id, "presence"),
            self.shown,
            if self.shown { metrics.enter } else { metrics.exit },
        );
        let Some(progress) = progress.filter(|_| self.animated || self.shown) else {
            return gpui::Empty.into_any_element();
        };
        let progress = if self.animated { progress } else { 1. };
        let (rows, active) = if self.shown {
            (self.rows, self.active)
        } else {
            let memory = memory.read(cx);
            (memory.rows.clone(), memory.active)
        };
        let below = if self.shown { metrics.rise } else { metrics.fall } * (1. - progress);
        let highlight = match active.filter(|_| rows.iter().all(|row| !row.note)) {
            Some(row) => {
                let top = motion::animate(
                    window,
                    cx,
                    child_id(&self.id, "glide"),
                    metrics.padding + metrics.row_height * row as f32,
                    metrics.glide,
                );
                div()
                    .absolute()
                    .left(px(metrics.padding))
                    .right(px(metrics.padding))
                    .top(px(top))
                    .h(px(metrics.row_height))
                    .rounded(px(metrics.row_radius))
                    .bg(colors.highlight)
                    .into_any_element()
            }
            None => div().absolute().into_any_element(),
        };
        let rows: Vec<AnyElement> = rows
            .into_iter()
            .map(|row| {
                let content = (row.content)();
                if row.note {
                    return div()
                        .id(row.id)
                        .m(px(-metrics.padding))
                        .px_4()
                        .py_3()
                        .when_some(row.selector, |note, name| note.debug_selector(move || name.to_string()))
                        .child(content)
                        .into_any_element();
                }
                div()
                    .id(row.id)
                    .h(px(metrics.row_height))
                    .flex()
                    .items_center()
                    .gap(px(metrics.gap))
                    .px(px(metrics.row_padding_x))
                    .py(px(metrics.row_padding_y))
                    .rounded(px(metrics.row_radius))
                    .cursor_pointer()
                    .when_some(row.selector, |element, name| {
                        element.debug_selector(move || name.to_string())
                    })
                    .when_some(row.on_mouse_move, |element, handler| {
                        element.on_mouse_move(move |event, window, cx| handler(event, window, cx))
                    })
                    .when_some(row.on_click, |element, handler| {
                        element.on_click(move |event, window, cx| handler(event, window, cx))
                    })
                    .child(content)
                    .into_any_element()
            })
            .collect();
        let scroll = self.scroll.unwrap_or_else(|| {
            window
                .use_keyed_state(child_id(&self.id, "scroll"), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let mut list = div()
            .id(self.id.clone())
            .track_scroll(&scroll)
            .absolute()
            .bottom_full()
            .left_0()
            .right_0()
            .mb(px(metrics.offset - below))
            .max_h(px(metrics.max_height))
            .overflow_y_scroll()
            .occlude()
            .rounded(px(metrics.radius))
            .bg(colors.background)
            .border_1()
            .border_color(colors.border)
            .tw_shadow_xl()
            .p(px(metrics.padding))
            .flex()
            .flex_col()
            .opacity(progress.clamp(0., 1.))
            .child(highlight)
            .children(rows);
        if let Some(selector) = selectors.list.clone() {
            let selector = selector.to_string();
            list = list.debug_selector(move || selector.clone());
        }
        deferred(list).with_priority(1).into_any_element()
    }
}
