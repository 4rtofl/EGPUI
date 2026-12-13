//! EasyUI's Animated Tabs (<https://easyui.site/components/animated-tabs>).
//!
//! ## EasyUI との違い
//!
//! - 選んだタブの背景が動く `layoutId` は、タブの位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
//!   別の Animated Tabs と背景を共有する `layoutId` の prop は無い。
//! - タブの `icon`（ReactNode）は [`IconName`] で受け、タブの文字の色で塗る。
//! - `backdrop-blur-xl` は無い。
//! - `aria-*` と `role` は無い。
//! - `className`・`tabsContainerClassName` は無い。

use std::rc::Rc;

use gpui::{
    AlignSelf, AnyElement, App, ElementId, FontWeight, IntoElement, KeyDownEvent, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::focus::{self, focus_ring, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{animate_bounds, slot_probe, use_slots};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::nav_layout::{key, key_n, ring};
use crate::pointer::Hover;
use crate::tailwind::BREAKPOINT_SM;
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

/// The look of an [`AnimatedTabs`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnimatedTabsVariant {
    /// A rounded rectangle.
    #[default]
    Default,
    /// A capsule.
    Glass,
    /// A capsule, as [`AnimatedTabsVariant::Glass`].
    Pill,
}

/// A tab of an [`AnimatedTabs`].
pub struct TabItem {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    content: Option<AnyElement>,
    badge: Option<SharedString>,
}

impl TabItem {
    /// A tab named `id` among its tabs, labelled `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            content: None,
            badge: None,
        }
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// What is shown under the tabs while this one is active.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// A small tag after the label, such as a count.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// Tabs with a background that glides to the active one, and its content fading in below.
///
/// ```no_run
/// use egpui::{AnimatedTabs, TabItem};
/// # fn view() -> impl gpui::IntoElement {
/// AnimatedTabs::new("tabs")
///     .tabs([
///         TabItem::new("overview", "Overview").content("Metrics"),
///         TabItem::new("security", "Security").badge("2").content("Keys"),
///     ])
///     .on_change(|id, _, _| println!("{id}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct AnimatedTabs {
    id: ElementId,
    tabs: Vec<TabItem>,
    default_tab: Option<SharedString>,
    active_tab: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    render_content: bool,
    variant: AnimatedTabsVariant,
}

impl AnimatedTabs {
    /// Tabs with none yet. `id` tells them apart from the other elements of their parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            default_tab: None,
            active_tab: None,
            on_change: None,
            render_content: true,
            variant: AnimatedTabsVariant::default(),
        }
    }

    /// The tabs.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = TabItem>) -> Self {
        self.tabs = tabs.into_iter().collect();
        self
    }

    /// The tab active at first (the first one by default), while [`AnimatedTabs::active_tab`] is not given.
    pub fn default_tab(mut self, id: impl Into<SharedString>) -> Self {
        self.default_tab = Some(id.into());
        self
    }

    /// The active tab, kept by the parent: clicking a tab then only calls [`AnimatedTabs::on_change`].
    pub fn active_tab(mut self, id: impl Into<SharedString>) -> Self {
        self.active_tab = Some(id.into());
        self
    }

    /// Runs `handler` with the id of the tab that was picked.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Whether the active tab's content is shown under the tabs (true by default).
    pub fn render_content(mut self, render_content: bool) -> Self {
        self.render_content = render_content;
        self
    }

    /// The look of the tabs.
    pub fn variant(mut self, variant: AnimatedTabsVariant) -> Self {
        self.variant = variant;
        self
    }
}

struct State {
    active: SharedString,
    default_tab: Option<SharedString>,
    /// The tab whose content is drawn: while it differs from the active one, it is leaving.
    shown: Option<SharedString>,
}

// The slot the row of tabs is measured in; the tabs are measured in the slots of their indices.
const ROW: usize = usize::MAX;

impl RenderOnce for AnimatedTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let glass = matches!(self.variant, AnimatedTabsVariant::Glass | AnimatedTabsVariant::Pill);
        let radius = if glass { px(9999.) } else { theme.rounded_md() };
        let sm = window.viewport_size().width >= BREAKPOINT_SM;

        let id = self.id;
        let first = self.tabs.first().map(|tab| tab.id.clone()).unwrap_or_default();
        let default_tab = self.default_tab.clone();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            active: default_tab.clone().unwrap_or(first),
            default_tab: default_tab.clone(),
            shown: None,
        });
        // `useEffect` on `defaultTab`: a new default is picked while the parent does not keep the active tab.
        state.update(cx, |state, _| {
            if state.default_tab != self.default_tab {
                state.default_tab = self.default_tab.clone();
                if let (Some(default_tab), None) = (&self.default_tab, &self.active_tab) {
                    state.active = default_tab.clone();
                }
            }
        });
        let active = self.active_tab.clone().unwrap_or_else(|| state.read(cx).active.clone());
        let controlled = self.active_tab.is_some();
        let measured = use_slots(window, cx, key(&id, "bounds"));
        let ids: Rc<Vec<SharedString>> = Rc::new(self.tabs.iter().map(|tab| tab.id.clone()).collect());
        let focus: Rc<Vec<_>> = Rc::new(
            (0..self.tabs.len())
                .map(|index| keyed_focus(window, cx, key_n(&id, "focus", index), false))
                .collect(),
        );

        let pick = {
            let state = state.clone();
            let on_change = self.on_change.clone();
            move |tab: &SharedString, window: &mut Window, cx: &mut App| {
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.active = tab.clone();
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(tab, window, cx);
                }
            }
        };
        let pick = Rc::new(pick);

        let (row_bg, row_border) = if dark {
            (theme.surface, theme.border)
        } else {
            (theme.surface_raised, theme.border)
        };
        let (indicator_bg, indicator_border) = if dark {
            (theme.surface_raised, theme.border)
        } else {
            (theme.surface, theme.border_hover)
        };
        let (idle, idle_hover) = if dark {
            (theme.text_subtle, theme.text_secondary)
        } else {
            (theme.text_muted, theme.text_secondary)
        };

        // `self-start`: the tabs keep their width, while the panel takes the root's.
        let mut row = div();
        row.style().align_self = Some(AlignSelf::FlexStart);
        let mut row = row
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .p_1()
            .border_1()
            .border_color(row_border)
            .bg(row_bg)
            .rounded(if glass { px(9999.) } else { theme.rounded_lg() })
            .child(slot_probe(&measured, ROW));

        let active_index = self.tabs.iter().position(|tab| tab.id == active);
        if let Some(target) = active_index.and_then(|index| measured.read(cx).relative(index, ROW)) {
            let bounds = animate_bounds(window, cx, &key(&id, "indicator"), target, Spring::MORPH);
            row = row.child(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded(radius)
                    .border_1()
                    .border_color(indicator_border)
                    .bg(indicator_bg)
                    .tw_shadow_xs(),
            );
        }

        let mut contents = Vec::new();
        for (index, tab) in self.tabs.into_iter().enumerate() {
            let is_active = tab.id == active;
            let hover = Hover::colors(window, cx, key_n(&id, "tab", index));
            let activeness = motion::animate(
                window,
                cx,
                key_n(&id, "tab-active", index),
                if is_active { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let color = motion::mix_css(hover.mix(idle, idle_hover), theme.text_primary, activeness);
            // `tabIndex={isActive ? 0 : -1}`: only the active tab is a tab stop; the others take the focus from a
            // click or an arrow key.
            let tab_focus = focus[index].clone().tab_stop(is_active);
            let focus_visible = focus::is_focus_visible(&tab_focus, window, cx);

            let tab_id = tab.id.clone();
            let on_key = {
                let (ids, focus, pick) = (ids.clone(), focus.clone(), pick.clone());
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let count = ids.len();
                    let next = match event.keystroke.key.as_str() {
                        "right" => (index + 1) % count,
                        "left" => (index + count - 1) % count,
                        "home" => 0,
                        "end" => count - 1,
                        _ => return,
                    };
                    cx.stop_propagation();
                    pick(&ids[next], window, cx);
                    focus::focus_from_key(&focus[next], window, cx);
                }
            };
            let on_click = {
                let pick = pick.clone();
                let tab_id = tab_id.clone();
                move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| pick(&tab_id, window, cx)
            };

            row = row.child(
                div()
                    .id(key_n(&id, "tab-button", index))
                    .track_focus(&tab_focus)
                    .relative()
                    .flex()
                    .items_center()
                    .gap_2()
                    .py_1p5()
                    .map(|tab| if glass { tab.px_4() } else { tab.px(px(14.)) })
                    .rounded(radius)
                    .map(|tab| if sm { tab.tw_text_sm() } else { tab.tw_text_xs() })
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color)
                    .cursor_pointer()
                    .child(slot_probe(&measured, index))
                    .on_hover(hover.listener())
                    .on_click(on_click)
                    .on_key_down(on_key)
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .children(tab.icon.map(|icon| Icon::new(icon).color(color)))
                            .child(tab.label)
                            .children(tab.badge.map(|badge| {
                                let (bg, border) = if dark {
                                    (theme.surface_raised, theme.border)
                                } else {
                                    (theme.surface_hover, theme.border)
                                };
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .text_size(px(10.))
                                    .font_family(theme.font_mono.clone())
                                    .rounded(theme.rounded())
                                    .bg(bg)
                                    .border_1()
                                    .border_color(border)
                                    .text_color(theme.text_secondary)
                                    .child(badge)
                            })),
                    )
                    // `.focus-ring:focus-visible`
                    .when(focus_visible, |tab| tab.child(focus_ring(radius, theme.accent_ring))),
            );
            contents.push((tab_id, tab.content));
        }

        // `tabIndex={0}`: the panel is a tab stop, with `focus-visible:outline-none focus-visible:ring-2
        // focus-visible:ring-[var(--indicator-active)]`.
        let panel_focus = keyed_focus(window, cx, key(&id, "panel-focus"), true);
        let panel_visible = focus::is_focus_visible(&panel_focus, window, cx);
        let mut panel = div()
            .id(key(&id, "panel"))
            .track_focus(&panel_focus)
            .relative()
            .min_h(px(60.));
        if self.render_content {
            // `AnimatePresence mode="wait"`: the content leaving goes before the next one comes in.
            let index_of = |tab: &SharedString, contents: &[(SharedString, Option<AnyElement>)]| {
                contents.iter().position(|(id, content)| id == tab && content.is_some())
            };
            let mut drawn = None;
            let shown = state.read(cx).shown.clone();
            if let Some(index) = shown
                .filter(|shown| *shown != active)
                .and_then(|leaving| index_of(&leaving, &contents))
                && let Some(progress) =
                    motion::presence(window, cx, key_n(&id, "content", index), false, Spring::GENTLE)
            {
                drawn = Some((index, progress, -6.));
            }
            if drawn.is_none()
                && let Some(index) = index_of(&active, &contents)
            {
                let progress = motion::presence(window, cx, key_n(&id, "content", index), true, Spring::GENTLE);
                drawn = Some((index, progress.unwrap_or(0.), 6.));
            }
            let shown = drawn.map(|(index, _, _)| contents[index].0.clone());
            state.update(cx, |state, _| state.shown = shown);

            if let Some((index, progress, offset)) = drawn
                && let Some(content) = contents.swap_remove(index).1
            {
                panel = panel.child(
                    div()
                        .relative()
                        .top(px(offset * (1. - progress)))
                        .opacity(progress.clamp(0., 1.))
                        .tw_text_sm()
                        .text_color(theme.text_secondary)
                        .child(content),
                );
            }
        }

        let panel = panel.when(panel_visible, |panel| {
            panel.child(ring(px(0.), 2., theme.indicator_active))
        });
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(row)
            .when(self.render_content, |tabs| tabs.child(panel))
    }
}
