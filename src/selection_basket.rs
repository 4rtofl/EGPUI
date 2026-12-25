// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Selection Basket (<https://easyui.site/components/selection-basket>): a toolbar of bulk actions that
//! rises in while something is selected.
//!
//! ## Differences from EasyUI
//!
//! - `Fixed` lays the toolbar over the window with `anchored`, as GPUI has no `position: fixed`.
//! - The toolbar scales by its rem size, which its spacing and text are set in; the icons are scaled with it.
//! - An action's `icon` is an `IconName`, drawn in the button's text color as `currentColor` would.
//! - The toolbar has no `backdrop-blur`. It scrolls sideways under easyui.site's scrollbar (`scrollbar::Scrollbar`)
//!   while its actions overflow it, but does not scroll to an action that Tab focuses. The link underline has no
//!   `underline-offset`. `className` is not taken.

use std::rc::Rc;

use gpui::{
    AnchoredPositionMode, AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, ScrollHandle, SharedString, Styled, Window, anchored, deferred, div, point, prelude::*, px, rems, rgb,
};

use crate::focus::{focus_visible, is_focus_visible, keyed_focus, outline_with_border};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Transition, Tween};
use crate::pointer::Pointer;
use crate::scrollbar::{self, Scrollbar};
use crate::showcase::{RemScaled, child_id};
use crate::tailwind::TailwindText;
use crate::tailwind::{BREAKPOINT_SM, ROSE_400, ROSE_500, WHITE};
use crate::theme::{ActiveTheme, Theme, shadow};

/// How a [`SelectionAction`] is colored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SelectionActionVariant {
    /// Outlined on the surface.
    #[default]
    Default,
    /// Rose, filling in on hover.
    Danger,
    /// Near-white.
    Primary,
}

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A button of the toolbar.
#[derive(Clone)]
pub struct SelectionAction {
    /// The action's id.
    pub id: SharedString,
    /// The button's text.
    pub label: SharedString,
    /// An icon before the text.
    pub icon: Option<IconName>,
    /// How it is colored.
    pub variant: SelectionActionVariant,
    on_click: Option<OnClick>,
}

impl SelectionAction {
    /// The action `id`, reading `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            variant: SelectionActionVariant::Default,
            on_click: None,
        }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// How it is colored.
    pub fn variant(mut self, variant: SelectionActionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Runs `handler` when clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// EasyUI's actions: Export, Move to Folder, Share and Delete.
pub fn default_selection_actions() -> Vec<SelectionAction> {
    vec![
        SelectionAction::new("export", "Export").icon(IconName::Download),
        SelectionAction::new("move", "Move to Folder").icon(IconName::FolderInput),
        SelectionAction::new("share", "Share").icon(IconName::Share2),
        SelectionAction::new("delete", "Delete")
            .icon(IconName::Trash2)
            .variant(SelectionActionVariant::Danger),
    ]
}

/// Where the toolbar is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SelectionBasketMode {
    /// At the bottom of the window, 24px up.
    #[default]
    Fixed,
    /// At the bottom of its parent, 12px up; the parent must be `relative`.
    Contained,
    /// In the flow, 16px under what is before it.
    Inline,
}

/// A toolbar that rises in while `selected_count` is above 0: the count, a link to select all, the actions, and a
/// button to clear the selection.
///
/// ```no_run
/// use egpui::{SelectionBasket, SelectionBasketMode};
/// # fn view() -> impl gpui::IntoElement {
/// SelectionBasket::new("basket", 2).total_count(4).mode(SelectionBasketMode::Inline)
/// # }
/// ```
#[derive(IntoElement)]
pub struct SelectionBasket {
    id: ElementId,
    selected_count: usize,
    total_count: Option<usize>,
    mode: SelectionBasketMode,
    actions: Vec<SelectionAction>,
    on_clear_selection: Option<OnClick>,
    on_select_all: Option<OnClick>,
}

impl SelectionBasket {
    /// The toolbar for `selected_count` selected items, with EasyUI's actions.
    pub fn new(id: impl Into<ElementId>, selected_count: usize) -> Self {
        Self {
            id: id.into(),
            selected_count,
            total_count: None,
            mode: SelectionBasketMode::Fixed,
            actions: default_selection_actions(),
            on_clear_selection: None,
            on_select_all: None,
        }
    }

    /// How many items there are, for the link to select all.
    pub fn total_count(mut self, total_count: usize) -> Self {
        self.total_count = Some(total_count);
        self
    }

    /// Where the toolbar is.
    pub fn mode(mut self, mode: SelectionBasketMode) -> Self {
        self.mode = mode;
        self
    }

    /// The toolbar's buttons.
    pub fn actions(mut self, actions: impl IntoIterator<Item = SelectionAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// Runs `handler` when the X is clicked; without it, there is no X.
    pub fn on_clear_selection(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_clear_selection = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when the link to select all (or none) is clicked; without it, or without a total, there is no
    /// link.
    pub fn on_select_all(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_select_all = Some(Rc::new(handler));
        self
    }
}

#[derive(Default)]
struct BasketState {
    /// The count last shown, kept while the toolbar leaves.
    shown_count: usize,
    present: bool,
}

/// The toolbar's hover colors: background, border, text.
fn colors(variant: SelectionActionVariant, theme: &Theme) -> [(Hsla, Hsla); 3] {
    let hex = |value: u32| Hsla::from(rgb(value));
    match variant {
        SelectionActionVariant::Danger => [
            (hex(ROSE_500).opacity(0.1), hex(ROSE_500)),
            (hex(ROSE_500).opacity(0.3), hex(ROSE_500).opacity(0.3)),
            (hex(ROSE_400), hex(WHITE)),
        ],
        SelectionActionVariant::Primary => [
            (hex(0xfafafa), hex(WHITE)),
            (gpui::transparent_black(), gpui::transparent_black()),
            (hex(0x050505), hex(0x050505)),
        ],
        _ => [
            (theme.surface_raised, theme.surface),
            (theme.border, theme.border_hover),
            (theme.text_secondary, theme.text_primary),
        ],
    }
}

impl RenderOnce for SelectionBasket {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let visible = self.selected_count > 0;
        let state = window.use_keyed_state(id.clone(), cx, |_, _| BasketState::default());
        let (count, present) = state.update(cx, |state, _| {
            if visible {
                state.shown_count = self.selected_count;
                state.present = true;
            }
            (state.shown_count, state.present)
        });
        if !present {
            return div().into_any_element();
        }

        // Entering springs in; leaving takes 0.15s, eased in and out, to 16px down.
        let leave = Transition::from(Tween::ease_in_out(0.15));
        let (enter_or_leave, y_target, scale_target) = if visible {
            (Transition::from(Spring::RESPONSIVE), 0., 1.)
        } else {
            (leave, 16., 0.95)
        };
        let opacity = motion::animate_from(
            window,
            cx,
            child_id(&id, "opacity"),
            0.,
            if visible { 1. } else { 0. },
            enter_or_leave,
        );
        let y = motion::animate_from(window, cx, child_id(&id, "y"), 24., y_target, enter_or_leave);
        let scale = motion::animate_from(window, cx, child_id(&id, "scale"), 0.95, scale_target, enter_or_leave);
        if !visible && opacity <= 0. {
            state.update(cx, |state, _| state.present = false);
            window.refresh();
        }

        let sm = window.viewport_size().width >= BREAKPOINT_SM;
        let hex = |value: u32| Hsla::from(rgb(value));
        let all_selected = self.total_count.is_some_and(|total| total > 0 && count == total);

        let select_all = self
            .on_select_all
            .clone()
            .zip(self.total_count.filter(|total| *total > 0))
            .map(|(on_select_all, total)| {
                let link = Pointer::new(window, cx, child_id(&id, "all"));
                let focus = keyed_focus(window, cx, child_id(&id, "all-focus"), true);
                let focus_shown = is_focus_visible(&focus, window, cx);
                let hover = motion::animate(
                    window,
                    cx,
                    child_id(&id, "all-hover"),
                    if link.hovered { 1. } else { 0. },
                    Tween::TAILWIND,
                );
                let element = div()
                    .id(child_id(&id, "all-link"))
                    .relative()
                    .ml_1()
                    .text_size(rems(11. / 16.))
                    .font_family(theme.font_mono.clone())
                    .text_color(motion::mix_css(theme.text_subtle, hex(WHITE), hover))
                    .underline()
                    .cursor_pointer()
                    .whitespace_nowrap()
                    .track_focus(&focus)
                    .on_click(move |event, window, cx| on_select_all(event, window, cx))
                    .child(if all_selected {
                        "Select none".to_string()
                    } else {
                        format!("All ({total})")
                    })
                    // The page's `:focus-visible` outline.
                    .when(focus_shown, |link| {
                        link.child(focus_visible(px(0.), theme.indicator_active))
                    });
                link.track(element)
            });

        let counter = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .pl_3()
            .pr_2()
            .py_1()
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .size_5()
                    .rounded_full()
                    .bg(hex(0xfafafa))
                    .text_color(hex(0x050505))
                    .text_size(rems(11. / 16.))
                    .font_weight(FontWeight::BOLD)
                    .font_family(theme.font_mono.clone())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(count.to_string()),
            )
            .child(
                div()
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .whitespace_nowrap()
                    .child(if count == 1 { "item selected" } else { "items selected" }),
            )
            .children(select_all);

        let actions: Vec<AnyElement> = self
            .actions
            .iter()
            .map(|action| {
                let key = child_id(&id, action.id.clone());
                let button = Pointer::new(window, cx, child_id(&key, "pointer"));
                let focus = keyed_focus(window, cx, child_id(&key, "focus"), true);
                let focus_shown = is_focus_visible(&focus, window, cx);
                let hover = motion::animate(
                    window,
                    cx,
                    child_id(&key, "hover"),
                    if button.hovered { 1. } else { 0. },
                    Tween::TAILWIND,
                );
                let [(bg, bg_hover), (border, border_hover), (text, text_hover)] = colors(action.variant, &theme);
                let text = motion::mix_css(text, text_hover, hover);
                let on_click = action.on_click.clone();
                let border_width = if action.variant != SelectionActionVariant::Primary {
                    1.
                } else {
                    0.
                };
                let element = div()
                    .id(key)
                    .relative()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .px_3()
                    .py_1p5()
                    .rounded(theme.rounded_lg())
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .bg(motion::mix_css(bg, bg_hover, hover))
                    .text_color(text)
                    .when(action.variant != SelectionActionVariant::Primary, |button| {
                        button
                            .border_1()
                            .border_color(motion::mix_css(border, border_hover, hover))
                    })
                    .cursor_pointer()
                    .track_focus(&focus)
                    .on_click(move |event, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(event, window, cx);
                        }
                    })
                    .children(
                        action
                            .icon
                            .map(|icon| Icon::new(icon).size(px(14. * scale)).color(text)),
                    )
                    .child(action.label.clone())
                    // `focus-ring`
                    .when(focus_shown, |button| {
                        button.child(outline_with_border(
                            theme.rounded_lg(),
                            border_width,
                            1.,
                            1.,
                            theme.accent_ring,
                        ))
                    });
                button.track(element).into_any_element()
            })
            .collect();

        let clear = self.on_clear_selection.clone().map(|on_clear| {
            let button = Pointer::new(window, cx, child_id(&id, "clear"));
            let focus = keyed_focus(window, cx, child_id(&id, "clear-focus"), true);
            let focus_shown = is_focus_visible(&focus, window, cx);
            let hover = motion::animate(
                window,
                cx,
                child_id(&id, "clear-hover"),
                if button.hovered { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let element = div()
                .id(child_id(&id, "clear-button"))
                .relative()
                .flex_none()
                .size_7()
                .ml_1()
                .rounded(theme.rounded_lg())
                .bg(motion::mix_css(theme.surface_raised, theme.surface, hover))
                .border_1()
                .border_color(motion::mix_css(theme.border, theme.border_hover, hover))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .track_focus(&focus)
                .on_click(move |event, window, cx| on_clear(event, window, cx))
                .child(Icon::new(IconName::X).size(px(14. * scale)).color(motion::mix_css(
                    theme.text_subtle,
                    theme.text_primary,
                    hover,
                )))
                // `focus-ring`
                .when(focus_shown, |button| {
                    button.child(outline_with_border(theme.rounded_lg(), 1., 1., 1., theme.accent_ring))
                });
            button.track(element)
        });

        // `overflow-x-auto`: Chrome gives the toolbar easyui.site's scrollbar along its bottom while its actions
        // overflow it, the toolbar growing by the bar's height.
        let scroll = window
            .use_keyed_state(child_id(&id, "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let bar_shown = Scrollbar::shown(&scroll, false);
        let bar_id = child_id(&id, "scrollbar");
        let toolbar = div()
            .id(child_id(&id, "toolbar"))
            .occlude()
            .relative()
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface.opacity(0.95))
            .shadow(vec![shadow(
                0.,
                20. * scale,
                50. * scale,
                0.,
                Hsla::from(rgb(0x000000)).opacity(0.6),
            )])
            .max_w_full()
            .font_family(theme.font_sans.clone())
            .when(bar_shown, |bar| bar.pb(px(scrollbar::WIDTH)))
            .child(
                div()
                    .id(child_id(&id, "toolbar-row"))
                    .flex()
                    .items_center()
                    .map(|row| if sm { row.gap_3().p_2() } else { row.gap_2().p_1p5() })
                    .overflow_x_scroll()
                    .track_scroll(&scroll)
                    .child(counter)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_1p5()
                            .py_0p5()
                            // `overflow-x-auto`: what the row cannot show, the focus rings of its ends included, is
                            // cut off.
                            .overflow_hidden()
                            .children(actions),
                    )
                    .children(clear),
            )
            // On easyui.site the toolbar's rounded corners do not cut its scrollbar.
            .when(bar_shown, |bar| {
                bar.child(Scrollbar::new(bar_id.clone(), &scroll, false))
            })
            .child(scrollbar::watch_overflow(bar_id, &scroll, false, bar_shown, window, cx));
        let toolbar = div()
            .relative()
            .top(px(y))
            .opacity(opacity.clamp(0., 1.))
            .child(RemScaled {
                rem: window.rem_size() * scale,
                child: toolbar.into_any_element(),
            });

        match self.mode {
            SelectionBasketMode::Fixed => {
                let viewport = window.viewport_size();
                deferred(
                    anchored()
                        .position_mode(AnchoredPositionMode::Window)
                        .position(point(px(0.), px(0.)))
                        .child(
                            div()
                                .w(viewport.width)
                                .h(viewport.height)
                                .flex()
                                .items_end()
                                .justify_center()
                                .pb_6()
                                .child(div().max_w(viewport.width * 0.95).child(toolbar)),
                        ),
                )
                .with_priority(1)
                .into_any_element()
            }
            SelectionBasketMode::Contained => div()
                .absolute()
                .bottom_3()
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(div().max_w(gpui::relative(0.95)).child(toolbar))
                .into_any_element(),
            _ => div()
                .relative()
                .mt_4()
                .mx_auto()
                .flex()
                .justify_center()
                .child(toolbar)
                .into_any_element(),
        }
    }
}
