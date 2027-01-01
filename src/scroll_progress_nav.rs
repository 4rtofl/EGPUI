// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Scroll Progress Navigation (<https://easyui.site/components/scroll-progress-nav>).
//!
//! ## Differences from EasyUI
//!
//! - The bar's ground is 95% opaque, and it is a little darker as the shadow shows through from under it: GPUI's
//!   `BoxShadow` is also drawn under the element, while CSS's `box-shadow` is drawn only outside it.
//! - The page (`window`) does not scroll, so the [`ScrollHandle`] of the scrolled element is always required
//!   (`containerRef`). In place of looking the sections up by `#id`, the children of that element are taken as the
//!   sections in order (the i-th of `sections` is the i-th child).
//! - The `behavior: "smooth"` of scrolling to a section or to the top moves the offset with an ease-in-out of 0.45
//!   seconds (how fast a browser does it is not specified). It stops when the user scrolls on the way.
//! - The `fixed` of `mode` is placed as `absolute` in the parent (the same as `fixed` when the parent fills the
//!   screen). `sticky` is shifted every frame so that it stops 12px below the top of the scrolled element (it does not
//!   stop at the parent's bottom edge). To lie over the elements behind it (`z-20`), it is drawn last in the window,
//!   clipped to the area of the scrolled element. So Tab also reaches it after the other elements of the page.
//! - The progress line along the top edge is drawn without the parts at its left and right that lie in the rounded
//!   corners, in place of being clipped by those corners.
//! - The `layout` motion as the size changes and `transition-all` are left out. `backdrop-blur-md` and `aria-*` are
//!   left out too.
//! - `md:`, which changes to a small display below 768px, goes by the window's width.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, ScrollHandle, SharedString, Styled,
    Window, div, prelude::*, px, rgb,
};

use crate::focus::{self, focus_ring, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{animate_bounds, slot_probe, slot_probe_in, use_slots};
use crate::motion::{self, Spring, Tween};
use crate::nav_layout::{
    key, key_n, on_top, scroll_smoothly, scroll_top, step_smooth_scroll, sticky_offset, use_smooth_scroll,
};
use crate::pointer::Hover;
use crate::tailwind::TailwindText;
use crate::tailwind::{BREAKPOINT_MD, TailwindShadow};
use crate::theme::ActiveTheme;

/// A section of a [`ScrollProgressNav`].
#[derive(Clone)]
pub struct NavSectionItem {
    id: SharedString,
    label: SharedString,
    index: Option<SharedString>,
}

impl NavSectionItem {
    /// A section named `id` among the others, labelled `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            index: None,
        }
    }

    /// The number shown before the label (`0` and its place by default: `01`, `02`…).
    pub fn index(mut self, index: impl Into<SharedString>) -> Self {
        self.index = Some(index.into());
        self
    }
}

/// How a [`ScrollProgressNav`] is placed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollProgressNavMode {
    /// Over its parent at [`ScrollProgressNavPosition`], turning into a floating pill past the threshold.
    #[default]
    Fixed,
    /// Where it is laid out, centered.
    Inline,
    /// Centered, and kept 12px under the top of the scrolled element as it scrolls.
    Sticky,
}

/// Where a [`ScrollProgressNavMode::Fixed`] navigation sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollProgressNavPosition {
    /// 24px from the top, centered.
    #[default]
    TopCenter,
    /// 24px from the bottom, centered.
    BottomCenter,
    /// 24px from the top and the right.
    TopRight,
}

/// EasyUI's sections when none are given.
pub fn default_sections() -> Vec<NavSectionItem> {
    [
        ("overview", "01", "Overview"),
        ("features", "02", "Features"),
        ("components", "03", "Components"),
        ("documentation", "04", "Documentation"),
        ("pricing", "05", "Pricing"),
    ]
    .into_iter()
    .map(|(id, index, label)| NavSectionItem::new(id, label).index(index))
    .collect()
}

type SectionHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// A table of contents for a scrolled element: a pill on the section in view, and a line along its top edge showing
/// how far it is scrolled.
///
/// ```no_run
/// use egpui::{NavSectionItem, ScrollProgressNav, ScrollProgressNavMode};
/// # fn view(scroll: gpui::ScrollHandle) -> impl gpui::IntoElement {
/// ScrollProgressNav::new("toc", scroll)
///     .mode(ScrollProgressNavMode::Inline)
///     .sections([NavSectionItem::new("intro", "Intro"), NavSectionItem::new("usage", "Usage")])
/// # }
/// ```
#[derive(IntoElement)]
pub struct ScrollProgressNav {
    id: ElementId,
    scroll: ScrollHandle,
    sections: Vec<NavSectionItem>,
    scroll_threshold: f32,
    active_id: Option<SharedString>,
    mode: ScrollProgressNavMode,
    on_section_click: Option<SectionHandler>,
    position: ScrollProgressNavPosition,
}

impl ScrollProgressNav {
    /// The navigation of the element that `scroll` tracks, whose children are the sections. `id` tells it apart from
    /// the other elements of its parent.
    pub fn new(id: impl Into<ElementId>, scroll: ScrollHandle) -> Self {
        Self {
            id: id.into(),
            scroll,
            sections: default_sections(),
            scroll_threshold: 150.,
            active_id: None,
            mode: ScrollProgressNavMode::default(),
            on_section_click: None,
            position: ScrollProgressNavPosition::default(),
        }
    }

    /// The sections, one per child of the scrolled element, in order.
    pub fn sections(mut self, sections: impl IntoIterator<Item = NavSectionItem>) -> Self {
        self.sections = sections.into_iter().collect();
        self
    }

    /// How far (in px) the element scrolls before a [`ScrollProgressNavMode::Fixed`] navigation floats (150 by
    /// default).
    pub fn scroll_threshold(mut self, threshold: f32) -> Self {
        self.scroll_threshold = threshold;
        self
    }

    /// The active section, overriding the one in view.
    pub fn active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.active_id = Some(id.into());
        self
    }

    /// How the navigation is placed.
    pub fn mode(mut self, mode: ScrollProgressNavMode) -> Self {
        self.mode = mode;
        self
    }

    /// Runs `handler` with the id of the section clicked.
    pub fn on_section_click(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_section_click = Some(Rc::new(handler));
        self
    }

    /// Where a [`ScrollProgressNavMode::Fixed`] navigation sits.
    pub fn position(mut self, position: ScrollProgressNavPosition) -> Self {
        self.position = position;
        self
    }
}

struct State {
    floating: bool,
    progress: f32,
    active: SharedString,
    expanded: bool,
    controlled: Option<SharedString>,
    /// The scroll last handled, and whether the sections had been laid out then: `handleScroll` runs on a scroll
    /// and once the sections are first laid out.
    handled: Option<(f32, f32, bool)>,
}

/// The section at the top of `scroll`: the last one whose top is at most 120px under the element's top.
fn section_in_view(scroll: &ScrollHandle, count: usize) -> Option<usize> {
    let (top, _) = scroll_top(scroll);
    let container = scroll.bounds();
    (0..count).rev().find(|index| {
        scroll
            .bounds_for_item(*index)
            .is_some_and(|bounds| f32::from(bounds.top() - container.top()) - top <= 120.)
    })
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

// The slots the list and the nav are measured in; the buttons are measured in the slots of their indices.
const LIST: usize = usize::MAX;
const NAV: usize = usize::MAX - 1;
const WRAPPER: usize = usize::MAX - 2;

impl RenderOnce for ScrollProgressNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id;
        let scroll = self.scroll;
        let sections = Rc::new(self.sections);
        let mode = self.mode;
        let first = sections.first().map(|section| section.id.clone()).unwrap_or_default();
        let controlled = self.active_id.clone();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            floating: mode != ScrollProgressNavMode::Inline,
            progress: 0.,
            active: controlled.clone().unwrap_or(first),
            expanded: false,
            controlled: None,
            handled: None,
        });
        let smooth = use_smooth_scroll(window, cx, key(&id, "smooth"));
        step_smooth_scroll(window, cx, &smooth, &scroll);
        let measured = use_slots(window, cx, key(&id, "bounds"));

        let (top, max) = scroll_top(&scroll);
        let laid_out = scroll.bounds_for_item(0).is_some();
        state.update(cx, |state, _| {
            if state.controlled != self.active_id {
                if let Some(active) = &self.active_id {
                    state.active = active.clone();
                }
                state.controlled = self.active_id.clone();
            }
            let handled = Some((top, max, laid_out));
            if state.handled == handled {
                return;
            }
            let moved = state.handled.is_none_or(|(last, _, _)| last != top);
            let first_layout = laid_out && state.handled.is_none_or(|(_, _, was)| !was);
            state.handled = handled;
            if !moved && !first_layout {
                return;
            }
            if max > 0. {
                state.progress = (top / max * 100.).clamp(0., 100.);
            }
            if mode == ScrollProgressNavMode::Fixed {
                state.floating = top > self.scroll_threshold;
            }
            if self.active_id.is_none()
                && let Some(index) = section_in_view(&scroll, sections.len())
            {
                state.active = sections[index].id.clone();
            }
        });
        let (floating, progress, active, expanded) = {
            let state = state.read(cx);
            (state.floating, state.progress, state.active.clone(), state.expanded)
        };
        let compact = window.viewport_size().width < BREAKPOINT_MD;

        let go_to = {
            let (state, smooth, scroll, sections) = (state.clone(), smooth.clone(), scroll.clone(), sections.clone());
            let on_click = self.on_section_click.clone();
            Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
                let section = sections[index].id.clone();
                state.update(cx, |state, cx| {
                    state.active = section.clone();
                    state.expanded = false;
                    cx.notify();
                });
                if let Some(on_click) = &on_click {
                    on_click(&section, window, cx);
                }
                if let Some(bounds) = scroll.bounds_for_item(index) {
                    let (top, _) = scroll_top(&scroll);
                    let visible = f32::from(bounds.top() - scroll.bounds().top()) - top;
                    scroll_smoothly(&smooth, &scroll, top + visible - 20., cx);
                }
            })
        };

        let mut list = div()
            .relative()
            .flex()
            .items_center()
            .gap_0p5()
            .child(slot_probe(&measured, LIST));
        if compact && expanded {
            list = list
                .absolute()
                .top_12()
                .left_0()
                .right_0()
                .flex_col()
                .p_2()
                .rounded(theme.rounded_2xl())
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border);
        }
        let active_index = sections.iter().position(|section| section.id == active);
        if let Some(target) = active_index.and_then(|index| measured.read(cx).relative(index, LIST)) {
            let bounds = animate_bounds(window, cx, &key(&id, "pill"), target, Spring::MORPH);
            list = list.child(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded_full()
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .tw_shadow_xs(),
            );
        }
        for (index, section) in sections.iter().enumerate() {
            let is_active = section.id == active;
            let hover = Hover::colors(window, cx, key_n(&id, "section", index));
            let activeness = motion::animate(
                window,
                cx,
                key_n(&id, "section-active", index),
                if is_active { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let color = motion::mix_css(
                hover.mix(theme.text_subtle, theme.text_secondary),
                theme.text_primary,
                activeness,
            );
            let focus = keyed_focus(window, cx, key_n(&id, "section-focus", index), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            let number = section
                .index
                .clone()
                .unwrap_or_else(|| format!("0{}", index + 1).into());
            let go_to = go_to.clone();
            list = list.child(
                div()
                    .id(key_n(&id, "section-button", index))
                    .track_focus(&focus)
                    .relative()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .text_color(color)
                    .cursor_pointer()
                    .child(slot_probe(&measured, index))
                    .on_hover(hover.listener())
                    .on_click(move |_, window, cx| go_to(index, window, cx))
                    .child(
                        div()
                            .relative()
                            .text_size(px(10.))
                            .font_family(theme.font_mono.clone())
                            .text_color(if is_active {
                                theme.text_primary.alpha(0.8)
                            } else {
                                theme.text_subtle
                            })
                            .child(number),
                    )
                    .child(div().relative().child(section.label.clone()))
                    // `.focus-ring:focus-visible`
                    .when(focus_visible, |button| {
                        button.child(focus_ring(px(9999.), theme.accent_ring))
                    }),
            );
        }

        let compact_row = compact.then(|| {
            let current = sections
                .iter()
                .find(|section| section.id == active)
                .or(sections.first());
            let hover = Hover::colors(window, cx, key(&id, "toggle"));
            let turn = motion::animate(
                window,
                cx,
                key(&id, "toggle-turn"),
                if expanded { 90. } else { 0. },
                Tween::TAILWIND,
            );
            let state = state.clone();
            // No focus class: `index.css`'s outline.
            let focus = keyed_focus(window, cx, key(&id, "toggle-focus"), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            div()
                .flex()
                .items_center()
                .px_2()
                .py_1()
                .gap_2()
                .child(
                    div()
                        .text_size(px(10.))
                        .font_family(theme.font_mono.clone())
                        .text_color(gpui::white().alpha(0.5))
                        .children(current.and_then(|section| section.index.clone())),
                )
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_primary)
                        .children(current.map(|section| section.label.clone())),
                )
                .child(
                    div()
                        .id(key(&id, "toggle-button"))
                        .track_focus(&focus)
                        .relative()
                        .p_1()
                        .rounded_full()
                        .cursor_pointer()
                        .on_hover(hover.listener())
                        .on_click(move |_, _, cx| {
                            state.update(cx, |state, cx| {
                                state.expanded = !state.expanded;
                                cx.notify();
                            })
                        })
                        .child(
                            Icon::new(IconName::ChevronRight)
                                .size(px(14.))
                                .rotate(gpui::Radians(turn.to_radians()))
                                .color(hover.mix(theme.text_subtle, gpui::white())),
                        )
                        .when(focus_visible, |button| {
                            button.child(focus::focus_visible(px(9999.), theme.indicator_active))
                        }),
                )
        });

        let to_top = floating.then(|| {
            let hover = Hover::colors(window, cx, key(&id, "top"));
            let (smooth, scroll) = (smooth.clone(), scroll.clone());
            let focus = keyed_focus(window, cx, key(&id, "top-focus"), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            div()
                .id(key(&id, "top-button"))
                .track_focus(&focus)
                .relative()
                .flex()
                .flex_none()
                .size_6()
                .ml_0p5()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(hover.mix(theme.surface_raised, theme.surface))
                .border_1()
                .border_color(hover.mix(theme.border, theme.border_hover))
                .cursor_pointer()
                .on_hover(hover.listener())
                .on_click(move |_, _, cx| scroll_smoothly(&smooth, &scroll, 0., cx))
                .child(
                    Icon::new(IconName::ArrowUp)
                        .size(px(12.))
                        .color(hover.mix(theme.text_subtle, theme.text_primary)),
                )
                .when(focus_visible, |button| {
                    // The button has a border: the ring goes outside it.
                    button.child(focus::outline_with_border(px(9999.), 1., 1., 1., theme.accent_ring))
                })
        });

        // The line along the top edge: `width: progress%` with `transition-all duration-150`, clipped by the
        // rounded corners, which take about the radius less a 1.5px-high sliver of the circle off each end.
        let shown = motion::animate(window, cx, key(&id, "progress"), progress, Tween::TAILWIND);
        let line = measured.read(cx).get(NAV).map(|nav| {
            let width = f32::from(nav.size.width);
            let radius = f32::from(nav.size.height) / 2.;
            let inset = radius - (radius * radius - (radius - 0.75).powi(2)).max(0.).sqrt();
            let end = (width * shown / 100.).min(width - inset);
            div()
                .absolute()
                .top_0()
                .left(px(inset))
                .w(px((end - inset).max(0.)))
                .h(px(1.5))
                .bg(hsla(0xfafafa))
        });

        let shadows = vec![crate::theme::shadow(0., 10., 30., 0., gpui::black().alpha(0.6))];
        let nav = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .p_1()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface.alpha(0.95))
            .shadow(shadows)
            .font_family(theme.font_sans.clone())
            .child(slot_probe(&measured, NAV))
            .children(line)
            .children(compact_row)
            .when(!compact || expanded, |nav| nav.child(list))
            .children(to_top)
            // `ring-1 ring-white/5`: a line outside the border, which leaves the translucent ground as it is.
            .when(floating, |nav| {
                nav.child(focus::outline_with_border(
                    px(9999.),
                    1.,
                    1.,
                    0.,
                    gpui::white().alpha(0.05),
                ))
            });

        match mode {
            ScrollProgressNavMode::Fixed => {
                let row = div().absolute().flex().max_w(window.viewport_size().width * 0.95);
                match self.position {
                    ScrollProgressNavPosition::TopCenter => row.top_6().left_0().w_full().justify_center(),
                    ScrollProgressNavPosition::BottomCenter => row.bottom_6().left_0().w_full().justify_center(),
                    ScrollProgressNavPosition::TopRight => row.top_6().right_6(),
                }
                .child(nav)
            }
            ScrollProgressNavMode::Inline => div().relative().flex().justify_center().child(nav),
            ScrollProgressNavMode::Sticky => {
                // `sticky top-3 z-20`: moved down to stay 12px under the scrolled element's top, drawn over what
                // follows it.
                let offset = sticky_offset(measured.read(cx), WRAPPER, &scroll, 12.);
                div()
                    .relative()
                    .child(slot_probe_in(&measured, WRAPPER, &scroll))
                    .child(on_top(
                        scroll.bounds(),
                        div().relative().top(px(offset)).flex().justify_center().child(nav),
                    ))
            }
        }
    }
}
