// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's SpringSelect (<https://easyui.site/components/spring-select>).
//!
//! ## Differences from EasyUI
//!
//! - It is an `Entity` ([`Render`]), for the focus and the keys (↓, ↑, Enter, Space and Escape). It is made with
//!   `cx.new(|cx| SpringSelect::new(cx).options(…))`.
//! - The list's `scale` (from 0.98) is applied to the list's ground, border and shadow, and the items keep their size.
//!   The vertical motion (`y`) moves the margin above the list.
//! - A parent that keeps the selected value passes it with [`SpringSelect::value`] and changes it with
//!   [`SpringSelect::set_value`].

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, Bounds, ClickEvent, Context, ElementId, FocusHandle, Focusable, FontWeight, Hsla, IntoElement, KeyDownEvent,
    KeyboardButton, KeyboardClickEvent, MouseDownEvent, ParentElement, Pixels, Render, SharedString, Styled,
    Subscription, Window, deferred, div, prelude::*, px, radians, relative, rgb,
};

use crate::focus;
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::pressable::{self, OutlineTransition, child_id};
use crate::tailwind::TailwindText;
use crate::tailwind::{ROSE_400, ROSE_500};
use crate::text::TrackedText;
use crate::theme::ActiveTheme;

/// Tailwind's `tracking-tight`, in em.
const TRACKING_TIGHT: f32 = -0.025;

/// A choice in a [`SpringSelect`].
#[derive(Clone)]
pub struct SpringSelectOption {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    description: Option<SharedString>,
}

impl SpringSelectOption {
    /// A choice named `value`, shown as `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            description: None,
        }
    }

    /// Dims the choice and stops it from being chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A smaller line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// A select whose list slides in on a snappy spring and whose chevron turns a little past 180°.
///
/// ```no_run
/// use egpui::{SpringSelect, SpringSelectOption};
/// # fn view(cx: &mut gpui::App) -> gpui::Entity<SpringSelect> {
/// use gpui::AppContext as _;
/// cx.new(|cx| {
///     SpringSelect::new(cx)
///         .label("Workspace")
///         .options([
///             SpringSelectOption::new("design", "Design Team"),
///             SpringSelectOption::new("engineering", "Engineering"),
///         ])
///         .default_value("design")
/// })
/// # }
/// ```
pub struct SpringSelect {
    /// The trigger's `<button>`, a tab stop unless disabled, and the list (`tabIndex={-1}`), which a click on it
    /// focuses.
    trigger_focus: FocusHandle,
    list_focus: FocusHandle,
    /// Space went down on the open trigger, which leaves it to the browser: the button clicks when it goes up.
    space_armed: bool,
    /// EasyUI's `keydown` listener on the `document` while open: Escape closes the list wherever the focus is.
    escape: Option<Subscription>,
    options: Vec<SpringSelectOption>,
    controlled: Option<SharedString>,
    internal: Option<SharedString>,
    placeholder: SharedString,
    on_change: Option<ChangeHandler>,
    label: Option<SharedString>,
    disabled: bool,
    error: Option<SharedString>,
    open: bool,
    active_index: Option<usize>,
    /// Where the list was last drawn, to tell a click outside it.
    list: Bounds<Pixels>,
}

impl SpringSelect {
    /// An empty select showing "Select…".
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            trigger_focus: cx.focus_handle(),
            list_focus: cx.focus_handle(),
            space_armed: false,
            escape: None,
            options: Vec::new(),
            controlled: None,
            internal: None,
            placeholder: "Select…".into(),
            on_change: None,
            label: None,
            disabled: false,
            error: None,
            open: false,
            active_index: None,
            list: Bounds::default(),
        }
    }

    /// The choices.
    pub fn options(mut self, options: impl IntoIterator<Item = SpringSelectOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// Makes the parent hold the chosen value; see [`SpringSelect::set_value`].
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.controlled = Some(value.into());
        self
    }

    /// Changes the chosen value the parent holds.
    pub fn set_value(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.controlled = Some(value.into());
        cx.notify();
    }

    /// The value chosen at first, while the select holds it itself.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.internal = Some(value.into());
        self
    }

    /// The text shown while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Runs `handler` with the chosen value.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The text above the select.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Dims the select and stops it from opening.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A red message under the select, which also reddens its border.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// The chosen value.
    pub fn current(&self) -> Option<&SharedString> {
        self.controlled.as_ref().or(self.internal.as_ref())
    }

    fn current_index(&self) -> Option<usize> {
        let current = self.current()?;
        self.options.iter().position(|option| &option.value == current)
    }

    /// EasyUI's `handleSelect`, which focuses the trigger: from a key, it shows its `:focus-visible` outline.
    fn select(&mut self, index: usize, from_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(option) = self.options.get(index) else {
            return;
        };
        if option.disabled {
            return;
        }
        let value = option.value.clone();
        if self.controlled.is_none() {
            self.internal = Some(value.clone());
        }
        if let Some(on_change) = self.on_change.clone() {
            on_change(&value, window, cx);
        }
        self.open = false;
        self.active_index = Some(index);
        if from_key {
            focus::focus_from_key(&self.trigger_focus, window, cx);
        } else {
            window.focus(&self.trigger_focus, cx);
        }
        cx.notify();
    }

    /// The trigger's `onKeyDown` (`handleTriggerKey` while closed). The keys it leaves alone click the button as
    /// in a browser: Enter on its key down, Space on its key up.
    fn trigger_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let key = event.keystroke.key.as_str();
        self.space_armed = false;
        if focus::modified_move(&event.keystroke) {
            return;
        }
        if !self.open {
            if matches!(key, "down" | "enter" | "space") {
                self.open = true;
                if self.active_index.is_none() {
                    self.active_index = self.current_index();
                }
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }
        match key {
            // The `document`'s listener also focuses the trigger (see `watch_escape`).
            "escape" => self.open = false,
            "down" | "up" => {
                let count = self.options.len();
                if count > 0 {
                    let forward = key == "down";
                    // EasyUI starts from the chosen option, or from before the first one when there is none.
                    let mut next = self.active_index.or_else(|| self.current_index());
                    for _ in 0..count {
                        let at = match next {
                            Some(at) => at,
                            None if forward => count - 1,
                            None => 0,
                        };
                        let stepped = if forward {
                            (at + 1) % count
                        } else {
                            (at + count - 1) % count
                        };
                        next = Some(stepped);
                        if !self.options[stepped].disabled {
                            self.active_index = Some(stepped);
                            break;
                        }
                    }
                }
            }
            "enter" => {
                match self.active_index {
                    Some(index) => self.select(index, true, window, cx),
                    None => self.toggle(cx),
                }
                cx.stop_propagation();
                return;
            }
            "space" => {
                self.space_armed = !event.is_held;
                return;
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// The trigger's `onClick`: from a key, only the release of a Space the trigger left alone.
    fn trigger_click(&mut self, event: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let ClickEvent::Keyboard(KeyboardClickEvent { button, .. }) = event {
            let armed = *button == KeyboardButton::Space && self.space_armed;
            self.space_armed = false;
            if !armed {
                return;
            }
        }
        self.toggle(cx);
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        cx.notify();
    }

    /// The list's `handleListKey`.
    fn list_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if focus::modified_move(&event.keystroke) {
            return;
        }
        let last = self.options.len().saturating_sub(1);
        match event.keystroke.key.as_str() {
            "down" => self.active_index = Some(self.active_index.map_or(0, |index| (index + 1).min(last))),
            "up" => self.active_index = Some(self.active_index.map_or(0, |index| index.saturating_sub(1))),
            "enter" => {
                let Some(index) = self.active_index else {
                    return;
                };
                self.select(index, true, window, cx);
                cx.stop_propagation();
                return;
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// Listens to the window's keys while the list is open, as EasyUI's `document` listener does: Escape closes the
    /// list and focuses the trigger.
    fn watch_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            self.escape = None;
            return;
        }
        if self.escape.is_some() {
            return;
        }
        let ours = window.window_handle();
        self.escape = Some(cx.observe_keystrokes(move |this, event, window, cx| {
            if event.keystroke.key != "escape" || window.window_handle() != ours || !this.open {
                return;
            }
            this.open = false;
            focus::focus_from_key(&this.trigger_focus, window, cx);
            cx.notify();
        }));
    }
}

impl Focusable for SpringSelect {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.trigger_focus.clone()
    }
}

impl Render for SpringSelect {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id: ElementId = ("spring-select", cx.entity_id()).into();
        let theme = cx.theme().clone();
        let current_index = self.current_index();
        let enabled = !self.disabled;
        self.watch_escape(window, cx);

        let rotation = motion::animate(
            window,
            cx,
            child_id(&id, "chevron"),
            if self.open { 192. } else { 0. },
            Spring::SNAPPY,
        );
        let presence = motion::presence(window, cx, child_id(&id, "list"), self.open, Spring::SNAPPY);

        let trigger_id = child_id(&id, "trigger");
        let hovered = window.use_keyed_state(child_id(&id, "hovered"), cx, |_, _| false);
        let over = *hovered.read(cx) && enabled;
        let hover = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if over { 1. } else { 0. },
            Tween::TAILWIND,
        );
        let rose: Hsla = rgb(ROSE_500).into();
        let border = if self.open {
            theme.border_hover
        } else if self.error.is_some() {
            motion::mix_css(rose.opacity(0.5), rose.opacity(0.7), hover)
        } else {
            motion::mix_css(theme.border, theme.border_hover, hover)
        };
        let shown = current_index.map(|index| self.options[index].label.clone());
        let text = if shown.is_some() {
            theme.text_primary
        } else {
            theme.text_muted
        };
        // `.focus-ring` (which wins over the trigger's `outline-none`), its color moved by `transition-colors`.
        let trigger_visible = enabled && focus::is_focus_visible(&self.trigger_focus, window, cx);
        let trigger_outline = pressable::css_outline(
            window,
            cx,
            child_id(&id, "outline"),
            trigger_visible,
            theme.rounded_lg(),
            1.,
            1.,
            theme.accent_ring,
            OutlineTransition::Colors(Tween::TAILWIND, text),
        );
        // The list's `focus-visible:ring-2 focus-visible:ring-[var(--indicator-active)]`.
        let list_ring = focus::is_focus_visible(&self.list_focus, window, cx)
            .then(|| focus::outline(theme.rounded_lg(), 2., 0., theme.indicator_active));

        let trigger = div()
            .id(trigger_id)
            .relative()
            .w_full()
            .h_10()
            .pl_3p5()
            .pr_9()
            .flex()
            .items_center()
            .justify_between()
            .tw_text_xs()
            .rounded(theme.rounded_lg())
            .border_1()
            .border_color(border)
            .bg(theme.surface_raised)
            .text_color(text)
            .track_focus(&self.trigger_focus.clone().tab_stop(enabled))
            .on_key_down(cx.listener(Self::trigger_key_down))
            .on_hover({
                let hovered = hovered.clone();
                move |over: &bool, _, cx| {
                    hovered.update(cx, |hovered, cx| {
                        *hovered = *over;
                        cx.notify();
                    })
                }
            })
            .map(|trigger| {
                if enabled {
                    trigger.cursor_pointer().on_click(cx.listener(Self::trigger_click))
                } else {
                    // A disabled `<button>` takes no focus from a click.
                    trigger
                        .opacity(0.3)
                        .on_mouse_down(gpui::MouseButton::Left, |_, window, _| window.prevent_default())
                }
            })
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(shown.unwrap_or_else(|| self.placeholder.clone())),
            )
            .child(
                div()
                    .absolute()
                    .right_3()
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(14.))
                            .color(theme.text_secondary)
                            .rotate(radians(rotation.to_radians())),
                    ),
            )
            .children(trigger_outline.map(|outline| pressable::border_box(1.).child(outline)));

        let list = presence.map(|progress| {
            let scale = motion::lerp(0.98, 1., progress);
            let shift = motion::lerp(if self.open { -6. } else { -4. }, 0., progress);
            let items = self.options.iter().enumerate().map(|(index, option)| {
                let selected = Some(index) == current_index;
                let active = self.active_index == Some(index) && !option.disabled;
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(child_id(&id, "option")),
                        index.to_string().into(),
                    ))
                    .relative()
                    .mx_1()
                    .px_3()
                    .py_2()
                    .rounded(theme.rounded_md())
                    .tw_text_xs()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .text_color(if selected {
                        theme.text_primary
                    } else {
                        theme.text_secondary
                    })
                    .when(option.disabled, |item| item.opacity(0.3))
                    .when(!option.disabled, |item| item.cursor_pointer())
                    .when(active, |item| item.bg(theme.surface_raised))
                    .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                        if *over && this.active_index != Some(index) {
                            this.active_index = Some(index);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| this.select(index, false, window, cx)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().line_height(relative(1.25)).child(option.label.clone()))
                            .children(option.description.clone().map(|description| {
                                div()
                                    .text_size(px(10.))
                                    .mt_0p5()
                                    .text_color(theme.text_muted)
                                    .child(description)
                            })),
                    )
                    .children(selected.then(|| {
                        div()
                            .flex_none()
                            .child(Icon::new(IconName::Check).size(px(14.)).color(theme.text_primary))
                    }))
            });
            let this = cx.entity().downgrade();
            deferred(
                div()
                    .id(child_id(&id, "list-box"))
                    .track_focus(&self.list_focus)
                    .on_key_down(cx.listener(Self::list_key_down))
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(relative(1.))
                    .mt(px(6. + shift))
                    .opacity(progress.clamp(0., 1.))
                    .child(
                        crate::pressable::scaled(scale)
                            .rounded(theme.rounded_lg())
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.surface)
                            .shadow(theme.shadow_elevated.clone())
                            .children(list_ring.map(|ring| pressable::border_box(1.).child(ring))),
                    )
                    .child(
                        div()
                            .id(child_id(&id, "options"))
                            .relative()
                            .max_h(px(240.))
                            .overflow_y_scroll()
                            .p(px(1.))
                            .py(px(5.))
                            .children(items),
                    )
                    .child(layout::on_bounds(move |bounds, _, cx| {
                        this.update(cx, |this, _| this.list = bounds).ok();
                    })),
            )
            .with_priority(1)
        });

        let error = self.error.clone().map(|error| {
            let enter = motion::animate_from(window, cx, child_id(&id, "error"), 0., 1., Spring::SNAPPY);
            div()
                .relative()
                .top(px(motion::lerp(-2., 0., enter)))
                .mt_1p5()
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(ROSE_400))
                .opacity(enter.clamp(0., 1.))
                .child(error)
        });

        div()
            .id(id.clone())
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if this.open && !this.list.contains(&event.position) {
                    this.open = false;
                    cx.notify();
                }
            }))
            // A `<label for>`: clicking it clicks the trigger.
            .children(self.label.clone().map(|label| {
                div()
                    .id(child_id(&id, "label"))
                    .when(enabled, |text| {
                        text.on_click(cx.listener(|this, _, window, cx| {
                            window.focus(&this.trigger_focus, cx);
                            this.toggle(cx);
                        }))
                    })
                    .mb_1p5()
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(TrackedText::new(label, TRACKING_TIGHT))
            }))
            .child(div().relative().w_full().child(trigger).children(list))
            .children(error)
    }
}
