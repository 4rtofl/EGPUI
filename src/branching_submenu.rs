// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Branching Submenu (<https://easyui.site/components/branching-submenu>).
//!
//! ## Differences from EasyUI
//!
//! - It is an `Entity` ([`Render`]), for its focus and keys (↓, ↑, →, Enter and Escape). It is made with
//!   `cx.new(BranchingSubmenu::new)`.
//! - When the focused item on the right goes away (on closing with Escape, or when the pointer moves onto an item on
//!   the left), the browser drops the focus. Here the focus moves to an element at the end of the component that Tab
//!   does not stop at, and keys are ignored. The next Tab and Shift+Tab go, as in the browser, to the element after the
//!   component and to the last item on the left.
//! - The background of the selected item (which moves from item to item with framer-motion's `layoutId`) is a single
//!   one placed over the left column: the items' positions and heights are measured, and its `top` and `height` are
//!   moved with springMorph.
//! - The right panel's change of size (`layout`) is done by measuring the height of its contents and moving the panel's
//!   height with springGentle. There is no change of position of the outer frame (`layout="position"`).
//! - As the contents on the right are swapped, the 0.98 scale (`scale`) does not change the font size: only the opacity
//!   and the vertical movement are animated.
//! - There is no `label` (the name for screen readers), since it does not appear on the screen.
//! - `prefers-reduced-motion` is not followed.

use gpui::{
    App, Bounds, ClickEvent, Context, ElementId, FocusHandle, Focusable, FontWeight, Hsla, IntoElement, KeyDownEvent,
    KeyboardButton, KeyboardClickEvent, ParentElement, Pixels, Render, SharedString, Styled, Window, div, prelude::*,
    px, rgb, rgba,
};
use std::sync::Arc;

use crate::focus;
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::{self, Easing, Spring, Transition, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, OutlineTransition, child_id};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, shadow};

/// An entry in a [`BranchingSubmenuItem`]'s submenu.
#[derive(Clone)]
pub struct BranchingSubmenuChild {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
}

impl BranchingSubmenuChild {
    /// An entry named `id`, shown as `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
        }
    }

    /// A smaller line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// An entry in a [`BranchingSubmenu`]'s left column, with the entries it opens on the right.
#[derive(Clone)]
pub struct BranchingSubmenuItem {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    children: Vec<BranchingSubmenuChild>,
}

impl BranchingSubmenuItem {
    /// An entry named `id`, shown as `label`, with an empty submenu.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            children: Vec::new(),
        }
    }

    /// A smaller line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The entries of its submenu.
    pub fn children(mut self, children: impl IntoIterator<Item = BranchingSubmenuChild>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

/// EasyUI's `defaultItems`.
fn default_items() -> Vec<BranchingSubmenuItem> {
    vec![
        BranchingSubmenuItem::new("build", "Build")
            .description("Component pipeline")
            .children([
                BranchingSubmenuChild::new("registry", "Registry sync").description("Generate shadcn entries"),
                BranchingSubmenuChild::new("types", "Type check").description("Validate exports"),
                BranchingSubmenuChild::new("audit", "SEO audit").description("Review metadata"),
            ]),
        BranchingSubmenuItem::new("review", "Review")
            .description("Quality gates")
            .children([
                BranchingSubmenuChild::new("motion", "Motion pass").description("Reduce noise"),
                BranchingSubmenuChild::new("a11y", "Accessibility").description("Keyboard and focus"),
            ]),
    ]
}

/// A two-column menu: the entry hovered or chosen on the left opens its submenu on the right.
///
/// ```no_run
/// use egpui::BranchingSubmenu;
/// # fn view(cx: &mut gpui::App) -> gpui::Entity<BranchingSubmenu> {
/// use gpui::AppContext as _;
/// cx.new(BranchingSubmenu::new)
/// # }
/// ```
pub struct BranchingSubmenu {
    /// Where the focus goes when the submenu's `<button>` that had it leaves: not a tab stop, after the submenu.
    lost_focus: FocusHandle,
    /// The `<button>`s of the left column, and of each entry's submenu.
    entry_focus: Vec<FocusHandle>,
    child_focus: Vec<Vec<FocusHandle>>,
    /// The left entry that had the focus last frame, to tell its `onFocus`.
    focused_entry: Option<usize>,
    items: Vec<BranchingSubmenuItem>,
    active: usize,
    focus_index: usize,
    open: bool,
    /// EasyUI's `isKeyboardInteracting`: once a key moved the menu, a change of `focus_index` or `open` focuses the
    /// entry at `focus_index` (EasyUI's `useEffect`).
    keyboard: bool,
    /// The submenu on screen (it leaves before the next one enters), and how many submenus have entered.
    shown: Option<usize>,
    entered: usize,
    /// Where the left column and its entries, and the submenu's content, were last drawn.
    column: Bounds<Pixels>,
    entries: Vec<Option<Bounds<Pixels>>>,
    content: Option<Bounds<Pixels>>,
}

impl BranchingSubmenu {
    /// A menu of EasyUI's default entries (Build and Review), with the first one open.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let items = default_items();
        Self {
            lost_focus: cx.focus_handle().tab_stop(false),
            entry_focus: Vec::new(),
            child_focus: Vec::new(),
            focused_entry: None,
            entries: vec![None; items.len()],
            items,
            active: 0,
            focus_index: 0,
            open: true,
            keyboard: false,
            shown: Some(0),
            entered: 0,
            column: Bounds::default(),
            content: None,
        }
    }

    /// The entries of the left column.
    pub fn items(mut self, items: impl IntoIterator<Item = BranchingSubmenuItem>) -> Self {
        self.items = items.into_iter().collect();
        self.entries = vec![None; self.items.len()];
        self.active = 0;
        self.focus_index = 0;
        self.shown = (!self.items.is_empty()).then_some(0);
        self
    }

    /// A focus handle for each `<button>` of the items, kept across frames.
    fn sync_focus_handles(&mut self, cx: &mut Context<Self>) {
        self.entry_focus
            .resize_with(self.items.len(), || cx.focus_handle().tab_stop(true));
        self.child_focus.resize_with(self.items.len(), Vec::new);
        for (handles, item) in self.child_focus.iter_mut().zip(&self.items) {
            handles.resize_with(item.children.len(), || cx.focus_handle().tab_stop(true));
        }
    }

    /// An entry's `onMouseEnter` and `onClick`.
    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.active != index || !self.open {
            let before = self.focus_state();
            self.active = index;
            self.open = true;
            self.follow_focus(before, window, cx);
            cx.notify();
        }
    }

    fn focus_state(&self) -> (usize, bool, bool) {
        (self.focus_index, self.keyboard, self.open)
    }

    /// EasyUI's `useEffect` on `[focusIndex, isKeyboardInteracting, open]`.
    fn follow_focus(&self, before: (usize, bool, bool), window: &mut Window, cx: &mut App) {
        if self.focus_state() == before || !self.keyboard || !self.open {
            return;
        }
        if let Some(entry) = self.entry_focus.get(self.focus_index) {
            // A script's focus after a key shows the `:focus-visible` outline.
            focus::focus_from_key(entry, window, cx);
        }
    }

    /// The `onKeyDown` of the `<nav>`, for keys on any `<button>` in it.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.items.len();
        if count == 0 || self.lost_focus.is_focused(window) {
            return;
        }
        if focus::modified_move(&event.keystroke) {
            return;
        }
        let before = self.focus_state();
        match event.keystroke.key.as_str() {
            "escape" => self.open = false,
            "down" => {
                self.keyboard = true;
                self.focus_index = (self.focus_index + 1) % count;
                self.active = self.focus_index;
            }
            "up" => {
                self.keyboard = true;
                self.focus_index = (self.focus_index + count - 1) % count;
                self.active = self.focus_index;
            }
            "right" | "enter" => {
                self.keyboard = true;
                self.active = self.focus_index;
                self.open = true;
            }
            _ => return,
        }
        cx.stop_propagation();
        self.follow_focus(before, window, cx);
        cx.notify();
    }

    /// An entry's `onClick`. Enter's click is `preventDefault`ed by the `<nav>`'s `onKeyDown`.
    fn entry_click(&mut self, index: usize, event: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let ClickEvent::Keyboard(KeyboardClickEvent { button, .. }) = event
            && *button != KeyboardButton::Space
        {
            return;
        }
        self.choose(index, window, cx);
    }
}

impl Focusable for BranchingSubmenu {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.entry_focus.first().unwrap_or(&self.lost_focus).clone()
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for BranchingSubmenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id: ElementId = ("branching-submenu", cx.entity_id()).into();
        let theme = cx.theme().clone();
        let active = self.active.min(self.items.len().saturating_sub(1));
        self.sync_focus_handles(cx);
        // An entry's `onFocus`, from Tab or a click.
        let focused_entry = self.entry_focus.iter().position(|handle| handle.is_focused(window));
        if focused_entry != self.focused_entry {
            self.focused_entry = focused_entry;
            if let Some(index) = focused_entry {
                let before = self.focus_state();
                self.focus_index = index;
                self.follow_focus(before, window, cx);
            }
        }

        // `AnimatePresence mode="wait"`: the submenu on screen leaves before the next one enters.
        let wanted = (self.open && !self.items.is_empty()).then_some(active);
        let presence_key =
            |entered: usize| ElementId::NamedChild(Arc::new(child_id(&id, "submenu")), entered.to_string().into());
        let mut progress = match self.shown {
            Some(_) if self.shown == wanted => {
                if self.entered == 0 {
                    motion::animate(window, cx, presence_key(0), 1., Spring::GENTLE)
                } else {
                    motion::animate_from(window, cx, presence_key(self.entered), 0., 1., Spring::GENTLE)
                }
            }
            Some(_) => motion::animate(window, cx, presence_key(self.entered), 0., Spring::GENTLE),
            None => 0.,
        };
        if self.shown != wanted && (self.shown.is_none() || progress == 0.) {
            self.shown = wanted;
            if wanted.is_some() {
                self.entered += 1;
                progress = motion::animate_from(window, cx, presence_key(self.entered), 0., 1., Spring::GENTLE);
            }
        }
        let leaving = self.shown != wanted;
        // A submenu `<button>` that had the focus has left.
        let child_lost = self
            .child_focus
            .iter()
            .enumerate()
            .filter(|(index, _)| Some(*index) != self.shown)
            .flat_map(|(_, handles)| handles)
            .any(|handle| handle.is_focused(window));
        if child_lost {
            window.focus(&self.lost_focus, cx);
        }

        // The pill under the chosen entry follows it from entry to entry.
        let pill = self.entries.get(active).copied().flatten().map(|entry| {
            let top = motion::animate(
                window,
                cx,
                child_id(&id, "pill-top"),
                f32::from(entry.top() - self.column.top()),
                Spring::MORPH,
            );
            let height = motion::animate(
                window,
                cx,
                child_id(&id, "pill-height"),
                f32::from(entry.size.height),
                Spring::MORPH,
            );
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(top))
                .h(px(height))
                .rounded(theme.rounded_xl())
                .bg(theme.bg)
                .border_1()
                .border_color(theme.border)
                .tw_shadow_sm()
        });
        if pill.is_none() {
            window.request_animation_frame();
        }

        let entries = self.items.iter().enumerate().map(|(index, item)| {
            let selected = index == active;
            let key = ElementId::NamedChild(Arc::new(child_id(&id, "entry")), item.id.clone());
            let shade = motion::animate(
                window,
                cx,
                child_id(&key, "selected"),
                if selected { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let text = motion::mix_css(theme.text_secondary, theme.text_primary, shade);
            let handle = self.entry_focus[index].clone();
            // `.focus-ring`, its color moved by `transition-colors` from the text color.
            let focus_visible = focus::is_focus_visible(&handle, window, cx);
            let outline = pressable::css_outline(
                window,
                cx,
                child_id(&key, "outline"),
                focus_visible,
                theme.rounded_xl(),
                1.,
                1.,
                theme.accent_ring,
                OutlineTransition::Colors(Tween::TAILWIND, text),
            );
            let nudge = motion::animate(
                window,
                cx,
                child_id(&key, "nudge"),
                if selected { 2. } else { 0. },
                Tween::tailwind(0.2),
            );
            let this = cx.entity().downgrade();
            div()
                .id(key)
                .relative()
                .flex()
                .w_full()
                .items_center()
                .justify_between()
                .rounded(theme.rounded_xl())
                .px_3p5()
                .py_2p5()
                .cursor_pointer()
                .text_color(text)
                .when(selected, |entry| entry.font_weight(FontWeight::MEDIUM))
                .track_focus(&handle)
                .on_hover(cx.listener(move |this, over: &bool, window, cx| {
                    if *over {
                        this.choose(index, window, cx);
                    }
                }))
                .on_click(
                    cx.listener(move |this, event: &ClickEvent, window, cx| this.entry_click(index, event, window, cx)),
                )
                .child(layout::on_bounds(move |bounds, _, cx| {
                    this.update(cx, |this, _| {
                        if let Some(entry) = this.entries.get_mut(index) {
                            *entry = Some(bounds);
                        }
                    })
                    .ok();
                }))
                .child(
                    div()
                        .relative()
                        .child(
                            div()
                                .tw_text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .child(item.label.clone()),
                        )
                        .children(item.description.clone().map(|description| {
                            div()
                                .mt_0p5()
                                .text_size(px(10.))
                                .text_color(theme.text_subtle)
                                .child(description)
                        })),
                )
                .child(div().relative().left(px(nudge)).child(
                    Icon::new(IconName::ChevronRight).size(px(14.)).color(if selected {
                        hsla(WHITE)
                    } else {
                        theme.text_subtle
                    }),
                ))
                .children(outline)
        });
        let entries: Vec<_> = entries.collect();

        let this = cx.entity().downgrade();
        let column = div()
            .relative()
            .w(px(180.))
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .child(layout::on_bounds(move |bounds, _, cx| {
                this.update(cx, |this, _| this.column = bounds).ok();
            }))
            .children(pill)
            .children(entries);

        let shown_focus = self
            .shown
            .and_then(|index| self.child_focus.get(index))
            .cloned()
            .unwrap_or_default();
        let submenu = self.shown.and_then(|index| self.items.get(index)).map(|item| {
            let y = motion::lerp(if leaving { -6. } else { 6. }, 0., progress);
            let staggered = self.entered > 0;
            let children = item.children.iter().enumerate().map(|(index, child)| {
                let key = ElementId::NamedChild(
                    Arc::new(ElementId::NamedChild(
                        Arc::new(child_id(&id, "child")),
                        self.entered.to_string().into(),
                    )),
                    child.id.clone(),
                );
                let ease = Tween::new(0.22, Easing::CubicBezier(0.16, 1., 0.3, 1.));
                let enter = if staggered {
                    motion::animate_from(
                        window,
                        cx,
                        child_id(&key, "enter"),
                        0.,
                        1.,
                        Transition::from(ease).delay(index as f32 * 0.035),
                    )
                } else {
                    1.
                };
                let pointer = Pointer::of(window, cx, &key);
                let hovered = pointer.hovered;
                let hover = motion::animate(
                    window,
                    cx,
                    child_id(&key, "hover"),
                    if hovered { 1. } else { 0. },
                    Tween::TAILWIND,
                );
                let handle = shown_focus[index].clone();
                // `.focus-ring`, its color moved by `transition-colors` from the inherited text color.
                let focus_visible = focus::is_focus_visible(&handle, window, cx);
                let outline = pressable::css_outline(
                    window,
                    cx,
                    child_id(&key, "outline"),
                    focus_visible,
                    theme.rounded_lg(),
                    1.,
                    1.,
                    theme.accent_ring,
                    OutlineTransition::Colors(Tween::TAILWIND, theme.text_primary),
                );
                let row = div()
                    .id(key)
                    .track_focus(&handle)
                    .relative()
                    .left(px(motion::lerp(-6., 0., enter)))
                    .opacity(enter.clamp(0., 1.))
                    .flex()
                    .w_full()
                    .items_center()
                    .gap_3()
                    .rounded(theme.rounded_lg())
                    .border_1()
                    .border_color(motion::mix_css(gpui::transparent_black(), theme.border, hover))
                    .bg(motion::mix_css(gpui::transparent_black(), theme.surface, hover))
                    .px_3()
                    .py_2()
                    .cursor_pointer()
                    .child(div().h(px(1.)).w_3().flex_none().bg(motion::mix_css(
                        theme.surface_hover,
                        hsla(0x52525b),
                        hover,
                    )))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(motion::mix_css(theme.text_primary, hsla(WHITE), hover))
                                    .child(child.label.clone()),
                            )
                            .children(child.description.clone().map(|description| {
                                div()
                                    .text_size(px(10.))
                                    .text_color(motion::mix_css(theme.text_subtle, theme.text_secondary, hover))
                                    .child(description)
                            })),
                    )
                    .children(outline.map(|outline| pressable::border_box(1.).child(outline)));
                pointer.track(row)
            });
            let children: Vec<_> = children.collect();
            let this = cx.entity().downgrade();
            div()
                .relative()
                .flex_none()
                .top(px(y))
                .opacity(progress.clamp(0., 1.))
                .flex()
                .flex_col()
                .child(layout::on_bounds(move |bounds, _, cx| {
                    this.update(cx, |this, _| this.content = Some(bounds)).ok();
                }))
                .child(
                    div()
                        .mb_2p5()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .tw_text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(Icon::new(IconName::Layers).size(px(14.)).color(theme.text_subtle))
                        .child(item.label.clone()),
                )
                .child(div().flex().flex_col().gap_1().children(children))
        });
        if submenu.is_none() {
            self.content = None;
        }

        // The panel's height follows its content (`layout`), from what the content measured last frame.
        let content_height = self.content.map(|content| f32::from(content.size.height)).unwrap_or(0.);
        // Before the content is measured, the panel takes its own height, so the first measure does not animate.
        let height = (self.content.is_some() || self.shown.is_none()).then(|| {
            motion::animate(
                window,
                cx,
                child_id(&id, "panel-height"),
                content_height + 14. * 2. + 2.,
                Spring::GENTLE,
            )
        });
        let panel = div()
            .relative()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(hsla(0x171717))
            .bg(theme.bg)
            .p(px(14.))
            .flex()
            .flex_col()
            .when_some(height, |panel, height| panel.h(px(height)))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_8()
                    .h(px(1.))
                    .w_6()
                    .bg(theme.surface_hover),
            )
            .children(submenu);

        div()
            .id(id)
            .w_full()
            .max_w(px(576.))
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .p_3()
            .shadow(vec![shadow(0., 12., 32., 0., rgba(0x00000059).into())])
            .on_key_down(cx.listener(Self::key_down))
            .child(div().flex().items_start().gap_3().child(column).child(panel))
            .child(div().track_focus(&self.lost_focus))
    }
}
