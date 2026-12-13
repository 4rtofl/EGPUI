//! EasyUI's Batch Gesture Tray (<https://easyui.site/components/batch-gesture-tray>).
//!
//! ## EasyUI との違い
//!
//! - framer-motion's `whileHover` and `whileTap` scales grow and shrink an item's and a button's box about its
//!   center, and the tray's entering `scale: 0.96` narrows it about its center; the text inside keeps its size, as
//!   GPUI has no `transform`.
//! - Escape clears the selection while the component has the keyboard's focus, which it takes when an item is
//!   clicked, where EasyUI listens to the whole window. Items are not reached with Tab and toggled with Enter or
//!   Space.
//! - The tray is drawn under the list, where EasyUI makes it `sticky` to the bottom of a scrolled page: GPUI has no
//!   sticky positioning. `backdrop-blur-xl` is drawn as the tray's 95% opaque ground.
//! - An action's work is a [`gpui::Task`] that ends with `Ok` or `Err`, where EasyUI awaits a `Promise`.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, Result, SharedString, Styled, Task, Window, div, percentage, prelude::*, px, relative,
    rgb, size,
};

use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring};
use crate::showcase::{child_id, pointer, scale_box, tailwind_transition};
use crate::tailwind::TailwindText;
use crate::tailwind::{ROSE_400, ROSE_500, WHITE};
use crate::theme::{ActiveTheme, Theme, shadow};

/// An item that can be picked.
pub struct BatchItem {
    id: SharedString,
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<Icon>,
}

impl BatchItem {
    /// An item known by `id`, titled `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
        }
    }

    /// A line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// An icon before the title, drawn in the muted text color.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// The color of a [`BatchAction`]'s button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchActionColor {
    /// On the surface, with a border.
    #[default]
    Default,
    /// Rose: removes something.
    Danger,
    /// Like `Default`, as in EasyUI.
    Success,
}

type ActionHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) -> Task<Result<()>> + 'static>;

/// A button of the tray, which acts on the picked items.
pub struct BatchAction {
    id: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    color: BatchActionColor,
    action: ActionHandler,
}

impl BatchAction {
    /// A button labeled `label` that runs `action` with the picked items' ids. While its task runs, the button
    /// spins and the others are disabled; when it ends with `Ok`, the selection is cleared.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        action: impl Fn(&[SharedString], &mut Window, &mut App) -> Task<Result<()>> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            color: BatchActionColor::default(),
            action: Rc::new(action),
        }
    }

    /// An icon before the label, drawn in the label's color.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The button's color.
    pub fn color(mut self, color: BatchActionColor) -> Self {
        self.color = color;
        self
    }
}

type SelectionHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;
type CompleteHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// A list of items to pick, and a tray of actions that rises under it while any are picked.
///
/// ```no_run
/// use egpui::{BatchAction, BatchGestureTray, BatchItem};
/// # fn view() -> impl gpui::IntoElement {
/// BatchGestureTray::new("files")
///     .items([BatchItem::new("1", "cluster-config.prod.yaml")])
///     .actions([BatchAction::new("export", "Export", |_, _, _| gpui::Task::ready(Ok(())))])
/// # }
/// ```
#[derive(IntoElement)]
pub struct BatchGestureTray {
    id: ElementId,
    items: Vec<BatchItem>,
    actions: Vec<BatchAction>,
    selected_ids: Option<Vec<SharedString>>,
    on_selection_change: Option<SelectionHandler>,
    on_action_complete: Option<CompleteHandler>,
}

impl BatchGestureTray {
    /// An empty list. `id` keeps the selection and the hovers between frames.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            actions: Vec::new(),
            selected_ids: None,
            on_selection_change: None,
            on_action_complete: None,
        }
    }

    /// The items to pick from.
    pub fn items(mut self, items: impl IntoIterator<Item = BatchItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The tray's buttons.
    pub fn actions(mut self, actions: impl IntoIterator<Item = BatchAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// The picked items' ids, when the parent keeps them; otherwise the tray keeps its own.
    pub fn selected_ids(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected_ids = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Runs `handler` with the new selection, instead of the tray keeping it.
    pub fn on_selection_change(mut self, handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with an action's id when its task ends with `Ok`.
    pub fn on_action_complete(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_action_complete = Some(Rc::new(handler));
        self
    }
}

struct TrayState {
    selected: Vec<SharedString>,
    loading: Option<SharedString>,
    /// The last selection the tray was shown for, which it keeps showing while it leaves.
    shown: Vec<SharedString>,
    focus: FocusHandle,
    _running: Option<Task<()>>,
}

type SetSelection = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

impl RenderOnce for BatchGestureTray {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| TrayState {
            selected: Vec::new(),
            loading: None,
            shown: Vec::new(),
            focus: cx.focus_handle(),
            _running: None,
        });
        let (internal, loading, focus) = {
            let state = state.read(cx);
            (state.selected.clone(), state.loading.clone(), state.focus.clone())
        };
        let selected = self.selected_ids.clone().unwrap_or(internal);
        let shown = state.update(cx, |state, _| {
            if !selected.is_empty() {
                state.shown = selected.clone();
            }
            state.shown.clone()
        });

        let set_selection: SetSelection = {
            let state = state.clone();
            let on_change = self.on_selection_change.clone();
            Rc::new(move |ids, window, cx| {
                if let Some(on_change) = &on_change {
                    on_change(&ids, window, cx);
                } else {
                    state.update(cx, |state, cx| {
                        state.selected = ids;
                        cx.notify();
                    });
                }
            })
        };

        let all_selected = !self.items.is_empty() && shown.len() == self.items.len();
        let item_ids: Vec<SharedString> = self.items.iter().map(|item| item.id.clone()).collect();

        let rows: Vec<AnyElement> = self
            .items
            .into_iter()
            .map(|item| {
                let is_selected = selected.contains(&item.id);
                let toggle = {
                    let set_selection = set_selection.clone();
                    let selected = selected.clone();
                    let id = item.id.clone();
                    let focus = focus.clone();
                    move |window: &mut Window, cx: &mut App| {
                        window.focus(&focus);
                        let next = if selected.contains(&id) {
                            selected.iter().filter(|other| **other != id).cloned().collect()
                        } else {
                            let mut next = selected.clone();
                            next.push(id.clone());
                            next
                        };
                        set_selection(next, window, cx);
                    }
                };
                item_row(window, cx, &self.id, item, is_selected, &theme, toggle).into_any_element()
            })
            .collect();

        let clear = {
            let set_selection = set_selection.clone();
            move |window: &mut Window, cx: &mut App| set_selection(Vec::new(), window, cx)
        };
        let has_selection = !selected.is_empty();
        let tray =
            motion::presence(window, cx, child_id(&self.id, "tray"), has_selection, Spring::SNAPPY).map(|progress| {
                tray(
                    window,
                    cx,
                    &self.id,
                    &state,
                    &shown,
                    &item_ids,
                    all_selected,
                    loading.clone(),
                    self.actions,
                    set_selection.clone(),
                    self.on_action_complete.clone(),
                    &theme,
                    progress,
                )
            });

        div()
            .id(self.id.clone())
            .track_focus(&focus)
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && has_selection {
                    clear(window, cx);
                }
            })
            .child(div().flex().flex_col().gap_1p5().children(rows))
            .children(tray)
    }
}

/// An item of the list: a check box, the icon, the title and the subtitle.
fn item_row(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    item: BatchItem,
    is_selected: bool,
    theme: &Theme,
    toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let key = child_id(id, item.id.clone());
    let pointer = pointer(window, cx, child_id(&key, "pointer"));
    let scale = pointer.scale(window, cx, child_id(&key, "scale"), 1.005, 0.995, Spring::SNAPPY);
    // `transition-all duration-200`: the grounds and borders fade between their states.
    let selected = motion::animate(
        window,
        cx,
        child_id(&key, "selected"),
        if is_selected { 1. } else { 0. },
        tailwind_transition(0.2),
    );
    let hovered = motion::animate(
        window,
        cx,
        child_id(&key, "hovered"),
        if pointer.hovered { 1. } else { 0. },
        tailwind_transition(0.2),
    );
    let check = motion::animate(
        window,
        cx,
        child_id(&key, "check"),
        if is_selected { 1. } else { 0. },
        Spring::new(500., 30., 1.),
    );

    let bg = motion::mix(
        motion::mix(theme.surface, theme.surface_hover, hovered),
        theme.surface_raised,
        selected,
    );
    let border = motion::mix(
        motion::mix(theme.border, theme.border_hover, hovered),
        theme.text_muted.opacity(0.6),
        selected,
    );
    let mut shadows = vec![shadow(0., 0., 0., 1., theme.text_primary.opacity(0.1 * selected))];
    shadows.push(shadow(0., 1., 2., 0., gpui::black().opacity(0.05 * selected)));

    let box_bg = motion::mix(theme.surface_raised, theme.text_primary, selected);
    let box_border = motion::mix(
        motion::mix(theme.border, theme.text_muted, hovered),
        theme.text_primary,
        selected,
    );

    let check_box = div()
        .flex_none()
        .size(px(18.))
        .rounded(theme.rounded_md().min(px(9.)))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(box_border)
        .bg(box_bg)
        .when(check > 0., |check_box| {
            check_box.child(
                Icon::new(IconName::Check)
                    .size(px(12.))
                    .stroke_width(3.)
                    .color(theme.bg.opacity(check.clamp(0., 1.)))
                    .scale(motion::lerp(0.4, 1., check)),
            )
        });

    let content = div()
        .min_w_0()
        .flex()
        .items_center()
        .gap_2p5()
        .children(
            item.icon
                .map(|icon| div().flex_none().child(icon.color(theme.text_muted))),
        )
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_primary)
                        .truncate()
                        .child(item.title),
                )
                .children(item.subtitle.map(|subtitle| {
                    div()
                        .mt_0p5()
                        .text_size(px(11.))
                        .font_family(theme.font_mono.clone())
                        .text_color(theme.text_muted)
                        .truncate()
                        .child(subtitle)
                })),
        );

    let row = div()
        .id(key)
        .relative()
        .rounded(theme.rounded_xl())
        .border_1()
        .border_color(border)
        .bg(bg)
        .shadow(shadows)
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .on_click(move |_, window, cx| toggle(window, cx))
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .min_w_0()
                .child(check_box)
                .child(content),
        );
    scale_box(pointer.track(row), scale, pointer.size, size(px(12.), px(12.)))
}

/// The tray of the selection's count and the actions, entering with `progress` from 0 to 1.
#[allow(clippy::too_many_arguments)]
fn tray(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    state: &gpui::Entity<TrayState>,
    selected: &[SharedString],
    item_ids: &[SharedString],
    all_selected: bool,
    loading: Option<SharedString>,
    actions: Vec<BatchAction>,
    set_selection: SetSelection,
    on_action_complete: Option<CompleteHandler>,
    theme: &Theme,
    progress: f32,
) -> impl IntoElement {
    let busy = loading.is_some();
    let select_all = {
        let set_selection = set_selection.clone();
        let item_ids = item_ids.to_vec();
        move |window: &mut Window, cx: &mut App| {
            set_selection(if all_selected { Vec::new() } else { item_ids.clone() }, window, cx)
        }
    };

    let buttons: Vec<AnyElement> = actions
        .into_iter()
        .map(|action| {
            let key = child_id(id, format!("action-{}", action.id));
            let pointer = pointer(window, cx, child_id(&key, "pointer"));
            let scale = if busy {
                1.
            } else {
                pointer.scale(
                    window,
                    cx,
                    child_id(&key, "scale"),
                    1.02,
                    0.97,
                    Spring::new(400., 25., 1.),
                )
            };
            let danger = action.color == BatchActionColor::Danger;
            let is_loading = loading.as_ref() == Some(&action.id);
            let rose: Hsla = rgb(ROSE_500).into();
            let (bg, text, border, hover_bg, hover_text) = if danger {
                (
                    rose.opacity(0.1),
                    rgb(ROSE_400).into(),
                    rose.opacity(0.2),
                    rose,
                    rgb(WHITE).into(),
                )
            } else {
                (
                    theme.surface,
                    theme.text_primary,
                    theme.border,
                    theme.surface_hover,
                    theme.text_primary,
                )
            };
            let hovered = pointer.hovered && !busy;
            let text: Hsla = if hovered { hover_text } else { text };
            let icon = if is_loading {
                // Tailwind's `animate-spin`: a turn a second.
                Some(
                    Icon::new(IconName::LoaderCircle)
                        .size(px(14.))
                        .color(text)
                        .with_animation(
                            "spin",
                            Animation::new(Duration::from_secs(1)).repeat(),
                            |icon, delta| icon.rotate(percentage(delta)),
                        )
                        .into_any_element(),
                )
            } else {
                action.icon.map(|icon| icon.color(text).into_any_element())
            };
            let icon = icon.map(|icon| div().flex_none().child(icon));
            let run = {
                let state = state.clone();
                let selected = selected.to_vec();
                let set_selection = set_selection.clone();
                let on_action_complete = on_action_complete.clone();
                let handler = action.action.clone();
                let action_id = action.id.clone();
                move |window: &mut Window, cx: &mut App| {
                    if selected.is_empty() || state.read(cx).loading.is_some() {
                        return;
                    }
                    let task = handler(&selected, window, cx);
                    let window_handle = window.window_handle();
                    let state_for_task = state.clone();
                    let set_selection = set_selection.clone();
                    let on_action_complete = on_action_complete.clone();
                    let action_id = action_id.clone();
                    let running = cx.spawn(async move |cx| {
                        let result = task.await;
                        cx.update_window(window_handle, |_, window, cx| {
                            if result.is_ok() {
                                if let Some(on_action_complete) = &on_action_complete {
                                    on_action_complete(&action_id, window, cx);
                                }
                                set_selection(Vec::new(), window, cx);
                            }
                            state_for_task.update(cx, |state, cx| {
                                state.loading = None;
                                state._running = None;
                                cx.notify();
                            });
                        })
                        .ok();
                    });
                    state.update(cx, |state, cx| {
                        state.loading = Some(action.id.clone());
                        state._running = Some(running);
                        cx.notify();
                    });
                }
            };
            let button = div()
                .id(key)
                .relative()
                .flex_none()
                .rounded(theme.rounded_xl())
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .flex()
                .items_center()
                .gap_1p5()
                .whitespace_nowrap()
                .shadow_xs()
                .border_1()
                .border_color(border)
                .bg(if hovered { hover_bg } else { bg })
                .text_color(text)
                .map(|button| {
                    if busy {
                        button.opacity(0.4)
                    } else {
                        button.cursor_pointer().on_click(move |_, window, cx| run(window, cx))
                    }
                })
                .children(icon)
                .child(action.label);
            scale_box(pointer.track(button), scale, pointer.size, size(px(12.), px(6.))).into_any_element()
        })
        .collect();

    let divider = || div().flex_none().w(px(1.)).h(px(14.)).mx_0p5().bg(theme.border);
    let clear = {
        let set_selection = set_selection.clone();
        move |window: &mut Window, cx: &mut App| set_selection(Vec::new(), window, cx)
    };
    let (muted, primary) = (theme.text_muted, theme.text_primary);

    let scale = motion::lerp(0.96, 1., progress);
    div().w_full().max_w(px(512.)).mx_auto().child(
        div()
            .relative()
            .w(relative(scale))
            .left(relative((1. - scale) / 2.))
            .top(px(24. * (1. - progress)))
            .opacity(progress.clamp(0., 1.))
            .p_2()
            .rounded(theme.rounded_2xl())
            .bg(theme.surface_raised.opacity(0.95))
            .border_1()
            .border_color(theme.border)
            .shadow(vec![shadow(0., 20., 50., 0., gpui::black().opacity(0.4))])
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pl_1p5()
                    .flex_none()
                    .child(
                        div()
                            .flex_none()
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .bg(theme.surface)
                            .text_color(theme.text_primary)
                            .font_family(theme.font_mono.clone())
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .border_1()
                            .border_color(theme.border)
                            .shadow_xs()
                            .child(selected.len().to_string()),
                    )
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(theme.text_secondary)
                            .whitespace_nowrap()
                            .child("selected"),
                    )
                    .child(divider())
                    .child(
                        div()
                            .id(child_id(id, "select-all"))
                            .flex_none()
                            .text_size(px(11.))
                            .font_family(theme.font_mono.clone())
                            .text_color(muted)
                            .whitespace_nowrap()
                            .cursor_pointer()
                            .hover(move |style| style.text_color(primary))
                            .on_click(move |_, window, cx| select_all(window, cx))
                            .child(if all_selected { "Deselect all" } else { "Select all" }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .flex_none()
                    .children(buttons)
                    .child(divider())
                    .child(dismiss(window, cx, child_id(id, "dismiss"), theme, clear)),
            ),
    )
}

/// The button that clears the selection.
fn dismiss(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    theme: &Theme,
    clear: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let pointer = pointer(window, cx, child_id(&id, "pointer"));
    let button = div()
        .id(id)
        .relative()
        .flex_none()
        .p_1p5()
        .rounded(theme.rounded_xl())
        .cursor_pointer()
        .when(pointer.hovered, |button| button.bg(theme.surface))
        .on_click(move |_, window, cx| clear(window, cx))
        .child(Icon::new(IconName::X).size(px(14.)).color(if pointer.hovered {
            theme.text_primary
        } else {
            theme.text_muted
        }));
    pointer.track(button)
}
