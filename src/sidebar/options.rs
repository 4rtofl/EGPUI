// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! What a caller changes of a [`Sidebar`](super::Sidebar): its colors, sizes and ways, and the names a window test
//! finds its parts by. All of them start as EasyUI's.

use std::rc::Rc;

use gpui::{Hsla, SharedString, rgb};

use super::rows::SidebarRows;
use crate::motion::{Easing, Tween};
use crate::tailwind::{
    NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800, NEUTRAL_900, NEUTRAL_950,
};

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors of a [`Sidebar`](super::Sidebar), as [`Sidebar::colors`](super::Sidebar::colors) changes them. They
/// start as EasyUI's, from Tailwind's neutral scale and its `dark:` variants.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SidebarColors {
    /// The ground of the sidebar and of the drawer.
    pub background: Hsla,
    /// The line at the sidebar's edge, above its foot, and at the left of the children of an item.
    pub border: Hsla,
    /// The text and the icon of the item that is open or under the pointer.
    pub primary: Hsla,
    /// The text and the icon of the other items.
    pub muted: Hsla,
    /// The ground that glides to the item under the pointer.
    pub hover_background: Hsla,
    /// The ground that glides to the item that is open, and the ground of a badge.
    pub active_background: Hsla,
    /// The title of a section.
    pub title: Hsla,
    /// The chevron, the key hint ("⌘B") and the badge of a child.
    pub faint: Hsla,
    /// The text of a badge.
    pub badge_text: Hsla,
    /// The ground of a badge. It is [`active_background`](Self::active_background) as EasyUI has it.
    pub badge_background: Hsla,
    /// The ring a key has the focus with.
    pub ring: Hsla,
    /// The ground behind the drawer of a narrow window.
    pub scrim: Hsla,
    /// The ground of the tooltip.
    pub tip_background: Hsla,
    /// The text of the tooltip.
    pub tip_text: Hsla,
    /// The line at the top of the list while it is scrolled under the part that stays (see
    /// [`SidebarMetrics::scroll_edge`]).
    pub scroll_edge_line: Hsla,
    /// The shadow under that line.
    pub scroll_edge_shadow: Hsla,
}

impl SidebarColors {
    pub(crate) fn of(dark: bool) -> Self {
        let pick = |light: u32, dark_color: u32| hsla(if dark { dark_color } else { light });
        let active_background = if dark {
            hsla(NEUTRAL_800)
        } else {
            hsla(NEUTRAL_200).alpha(0.7)
        };
        Self {
            background: pick(0xffffff, NEUTRAL_950),
            border: pick(NEUTRAL_200, NEUTRAL_800),
            primary: pick(NEUTRAL_900, 0xffffff),
            muted: pick(NEUTRAL_500, NEUTRAL_400),
            hover_background: pick(NEUTRAL_100, NEUTRAL_900),
            active_background,
            title: pick(NEUTRAL_400, NEUTRAL_500),
            faint: hsla(NEUTRAL_400),
            badge_text: pick(NEUTRAL_600, NEUTRAL_300),
            badge_background: active_background,
            // `focus-visible:ring-neutral-400/50 dark:focus-visible:ring-neutral-600/60`
            ring: if dark {
                hsla(NEUTRAL_600).alpha(0.6)
            } else {
                hsla(NEUTRAL_400).alpha(0.5)
            },
            scrim: hsla(NEUTRAL_950).alpha(0.4),
            tip_background: if dark { hsla(0xffffff) } else { hsla(NEUTRAL_900) },
            tip_text: if dark { hsla(NEUTRAL_900) } else { hsla(0xffffff) },
            // `dark:shadow-[0_1px_0_rgba(255,255,255,0.07),0_8px_16px_-12px_rgba(0,0,0,0.25)]`
            scroll_edge_line: if dark {
                gpui::white().alpha(0.07)
            } else {
                gpui::black().alpha(0.07)
            },
            scroll_edge_shadow: gpui::black().alpha(0.25),
        }
    }
}

/// The sizes and ways of a [`Sidebar`](super::Sidebar), as [`Sidebar::metrics`](super::Sidebar::metrics) changes them.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SidebarMetrics {
    /// The width beside the page while it is unfolded, in px (`w-[248px]`).
    pub expanded_width: f32,
    /// The width beside the page while it is folded to its icons, in px.
    pub collapsed_width: f32,
    /// The width of the drawer of a narrow window, in px (`w-[17rem]`), at most [`drawer_share`](Self::drawer_share)
    /// of the window.
    pub drawer_width: f32,
    /// The most of the window's width the drawer takes (`max-w-[85%]`).
    pub drawer_share: f32,
    /// The window width, in px, from which the sidebar is beside the page; below it, it is the drawer (`md:`).
    pub breakpoint: f32,
    /// How tall the header is, in px (`h-14`).
    pub header_height: f32,
    /// The space at the header's left and right, in px, folded and unfolded. `None` is EasyUI's: 16px unfolded, and
    /// folded the header is as wide as [`collapsed_width`](Self::collapsed_width) with its element in the middle.
    pub header_padding_x: Option<f32>,
    /// The radius of an item, its hover and open grounds, and the buttons of the foot, in px. `None` is the theme's
    /// `rounded-lg`.
    pub radius: Option<f32>,
    /// The radius of a child, a badge and the tooltip, in px. `None` is the theme's `rounded-md`.
    pub radius_small: Option<f32>,
    /// How the text of an item changes color as the pointer comes and goes, and as it becomes the open one.
    pub color_fade: Tween,
    /// How the labels fade as the sidebar folds and unfolds, and the ground under the pointer as it comes and goes.
    pub fade: Tween,
    /// How the tooltip comes and goes.
    pub tip: Tween,
    /// How far the tooltip is from the item it tells of, in px.
    pub tip_gap: f32,
    /// None (the default): the tooltip's opacity and its 4px slide in from the left go along the one curve of
    /// [`tip`](Self::tip). Some: the opacity goes along `tip`'s easing, the slide along this easing, over the same
    /// time, and leaving the tooltip only fades.
    pub tip_slide: Option<Easing>,
    /// Whether the drawer is closed by dragging it to the left (framer-motion's `drag`).
    pub drawer_drag: bool,
    /// Whether the backdrop closes the drawer as it is pressed (true), not once the press is let go over it (false).
    pub drawer_closes_on_press: bool,
    /// Whether the badges have digits as wide as each other (OpenType `tnum`, Tailwind's `tabular-nums`), so that a
    /// number keeps its place as it changes.
    pub tabular_nums: bool,
    /// The width of the ring (`ring-2`, in [`SidebarColors::ring`]) round a row, an item or a button the keyboard
    /// brought the focus to; 0 for none.
    pub ring_width: f32,
    /// Whether the ring is inside the edge of the row (`ring-inset`: its width is taken from the row) in place of
    /// outside it.
    pub ring_inset: bool,
    /// Whether the outline of `:focus-visible` (2px of the theme's `indicator_active`, 2px out from the row) is drawn
    /// as well as the ring.
    pub focus_indicator: bool,
    /// Whether the foot of the drawer shows what [`Sidebar::footer`](super::Sidebar::footer) makes. The collapse
    /// button is never in it.
    pub drawer_footer: bool,
    /// Whether ⌘B (or Ctrl+B) folds the sidebar and opens the drawer, and Esc closes it, wherever the focus is. Off
    /// for an app that handles those keys itself.
    pub window_keys: bool,
    /// Whether the foot has the button that folds the sidebar ("Collapse", ⌘B).
    pub collapse_button: bool,
    /// Whether a line and a shadow fall on the list while it is scrolled under the sections that
    /// [`pinned`](super::SidebarSection::pinned) stay above it.
    pub scroll_edge: bool,
    /// The height the list keeps at least while some sections are pinned, in px: with less room, the pinned sections
    /// scroll with the list as one. `None` never joins them.
    pub list_min_height: Option<f32>,
    /// The space under the pinned sections, in px.
    pub pinned_padding_bottom: f32,
    /// The space above the list's sections, in px.
    pub list_padding_top: f32,
}

impl SidebarMetrics {
    pub(crate) fn of() -> Self {
        Self {
            expanded_width: 248.,
            collapsed_width: 56.,
            drawer_width: 272.,
            drawer_share: 0.85,
            breakpoint: 768.,
            header_height: 56.,
            header_padding_x: None,
            radius: None,
            radius_small: None,
            color_fade: Tween::TAILWIND,
            fade: super::FADE,
            tip: super::TIP,
            tip_gap: 10.,
            tip_slide: None,
            drawer_drag: true,
            drawer_closes_on_press: false,
            tabular_nums: false,
            ring_width: 2.,
            ring_inset: false,
            focus_indicator: true,
            drawer_footer: true,
            window_keys: true,
            collapse_button: true,
            scroll_edge: false,
            list_min_height: None,
            pinned_padding_bottom: 8.,
            list_padding_top: 8.,
        }
    }
}

/// The names a window test finds the parts of a [`Sidebar`](super::Sidebar) by (GPUI's `debug_selector`), as
/// [`Sidebar::selectors`](super::Sidebar::selectors) sets them. None has a name by default.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SidebarSelectors {
    /// The sidebar itself, beside the page.
    pub root: Option<SharedString>,
    /// The header.
    pub header: Option<SharedString>,
    /// The part that stays above the list, when sections are pinned.
    pub pinned: Option<SharedString>,
    /// The part that stays and the list together, when sections are pinned.
    pub area: Option<SharedString>,
    /// The list that scrolls.
    pub list: Option<SharedString>,
    /// The foot.
    pub footer: Option<SharedString>,
    /// The collapse button.
    pub toggle: Option<SharedString>,
    /// An item: its name is this, then its id.
    pub item: Option<SharedString>,
    /// A child of an item: its name is this, then its id.
    pub child: Option<SharedString>,
    /// The title of a section: its name is this, then its index.
    pub title: Option<SharedString>,
    /// The tooltip.
    pub tip: Option<SharedString>,
    /// The drawer.
    pub drawer: Option<SharedString>,
    /// The ground behind the drawer.
    pub backdrop: Option<SharedString>,
    /// The shadow that falls on the list scrolled under the pinned sections.
    pub scroll_edge: Option<SharedString>,
    /// The ground that glides to the item under the pointer: its name is this, then `-pinned` or `-list`, by the part
    /// it is in.
    pub hover: Option<SharedString>,
    /// The ground of the open item or row.
    pub active: Option<SharedString>,
}

/// Which part of the sidebar a section is in: the part that stays, or the list that scrolls under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SidebarPart {
    /// The sections [`pinned`](super::SidebarSection::pinned): they stay while the list scrolls.
    Pinned,
    /// The other sections.
    List,
}

/// What the content a caller makes for a section ([`SidebarSection::content`](super::SidebarSection::content)) is
/// drawn with: whether the sidebar is folded, how far its labels have faded, and what its rows are made from.
#[derive(Clone)]
pub struct SidebarLook {
    /// Whether the sidebar is folded to its icons (or is folding).
    pub collapsed: bool,
    /// The opacity of the labels: they fade out as the sidebar folds and in as it unfolds. 0 once folded.
    pub labels: f32,
    /// The part the content is in.
    pub part: SidebarPart,
    /// Whether the sidebar's motion runs ([`Sidebar::animated`](super::Sidebar::animated)).
    pub animated: bool,
    pub(crate) colors: Rc<SidebarColors>,
    pub(crate) metrics: Rc<SidebarMetrics>,
    pub(crate) radius: gpui::Pixels,
    pub(crate) rows: SidebarRows,
}

impl SidebarLook {
    /// Whether the labels are drawn: unfolded, or folded while they fade out.
    pub fn labelled(&self) -> bool {
        !self.collapsed || self.labels > 0.
    }

    /// The colors the sidebar is drawn with.
    pub fn colors(&self) -> &SidebarColors {
        &self.colors
    }
}

/// What marks a row, an item or a button the keyboard brought the focus to, by the metrics: the ring in `ring` and the
/// outline in `indicator`, to be children of the row's element, which has corners of `radius`.
pub(crate) fn focus_marks(
    radius: gpui::Pixels,
    metrics: &SidebarMetrics,
    ring: Hsla,
    indicator: Hsla,
) -> Vec<gpui::Div> {
    use gpui::{Styled, div, px};

    let mut marks = Vec::new();
    if metrics.ring_width > 0. {
        marks.push(if metrics.ring_inset {
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .rounded(radius)
                .border(px(metrics.ring_width))
                .border_color(ring)
        } else {
            crate::nav_layout::ring(radius, metrics.ring_width, ring)
        });
    }
    if metrics.focus_indicator {
        marks.push(crate::focus::focus_visible(radius, indicator));
    }
    marks
}
