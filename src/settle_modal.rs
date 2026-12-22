// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's SettleModal (<https://easyui.site/components/settle-modal>): a modal whose panel settles in, a little
//! below where it ends and see-through, and whose content follows a moment later.
//!
//! # Differences from EasyUI
//!
//! - The panel's `scale` (0.94 → 1.02 → 1) and the content's (0.98 → 1) are not drawn: GPUI cannot scale a `div` and
//!   its text. The panel and the content still fade in and rise (8px and 4px) on EasyUI's tween.
//! - The panel disappears at once when closed, as on easyui.site: the `exit` of EasyUI's code never runs, because
//!   `AccessibleDialog` unmounts it without `AnimatePresence`.
//! - The backdrop is not blurred, and the rest of [`crate::dialog`]'s differences apply.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, Pixels, Refineable, RenderOnce,
    StyleRefinement, Styled, Window, div, prelude::*, px, relative,
};

use crate::dialog::Dialog;
use crate::focus::{is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Tween};
use crate::overlay::{Ring, child_id, focus_rings};
use crate::tailwind::BREAKPOINT_SM;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

/// The widest a [`SettleModal`] grows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SettleModalSize {
    /// 384px (`max-w-sm`).
    Sm,
    /// 448px (`max-w-md`).
    #[default]
    Md,
    /// 512px (`max-w-lg`).
    Lg,
}

impl SettleModalSize {
    fn max_width(self) -> Pixels {
        match self {
            SettleModalSize::Sm => px(384.),
            SettleModalSize::Md => px(448.),
            SettleModalSize::Lg => px(512.),
        }
    }
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

// `ease: [0.16, 1, 0.3, 1]`
const SETTLE: Easing = Easing::CubicBezier(0.16, 1., 0.3, 1.);

/// A modal with a title, a description, content and a footer of actions. See the [module](self).
///
/// ```no_run
/// use egpui::SettleModal;
/// # fn view(open: bool) -> impl gpui::IntoElement {
/// SettleModal::new("archive")
///     .open(open)
///     .on_close(|_, _| { /* set open to false */ })
///     .title("Confirm archive")
///     .description("This will archive the project and notify collaborators.")
/// # }
/// ```
#[derive(IntoElement)]
pub struct SettleModal {
    id: ElementId,
    open: bool,
    on_close: Option<CloseHandler>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    children: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    hide_close_button: bool,
    close_on_backdrop: bool,
    size: SettleModalSize,
    style: StyleRefinement,
}

impl SettleModal {
    /// A closed, medium modal. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_close: None,
            title: None,
            description: None,
            children: Vec::new(),
            footer: Vec::new(),
            hide_close_button: false,
            close_on_backdrop: true,
            size: SettleModalSize::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether the modal is shown.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs `handler` when the modal asks to close: the close button, Escape, or a press on the backdrop.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The heading. EasyUI's is `tracking-tight`, which GPUI cannot pass down to the children: give the text as
    /// [`TrackedText::new(title, -0.025).wrap()`](crate::text::TrackedText).
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// The text under the heading.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Adds an element to the footer, after those added before: typically the action buttons, at its right, 8px
    /// apart.
    pub fn footer(mut self, element: impl IntoElement) -> Self {
        self.footer.push(element.into_any_element());
        self
    }

    /// Hides the close (X) button at the top right.
    pub fn hide_close_button(mut self, hide: bool) -> Self {
        self.hide_close_button = hide;
        self
    }

    /// Whether a press on the backdrop closes the modal (`true` by default).
    pub fn close_on_backdrop(mut self, close: bool) -> Self {
        self.close_on_backdrop = close;
        self
    }

    /// The widest the modal grows.
    pub fn size(mut self, size: SettleModalSize) -> Self {
        self.size = size;
        self
    }
}

impl Styled for SettleModal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for SettleModal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettleModal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_close = self.on_close.clone();
        let close = move |window: &mut Window, cx: &mut App| {
            if let Some(on_close) = &on_close {
                on_close(window, cx);
            }
        };
        let close = Rc::new(close);
        let dialog = Dialog::new(self.id.clone())
            .open(self.open)
            .on_open_change({
                let close = close.clone();
                move |open, window, cx| {
                    if !open {
                        close(window, cx);
                    }
                }
            })
            .close_on_outside_press(self.close_on_backdrop)
            .w_full()
            .max_w(self.size.max_width());
        if !self.open {
            return dialog;
        }

        let theme = cx.theme().clone();
        let sm = window.viewport_size().width >= BREAKPOINT_SM;
        let panel_tween = Tween::new(0.42, SETTLE);
        let content_tween = motion::Transition::from(Tween::new(0.4, SETTLE)).delay(0.05);
        let id = &self.id;
        let panel_opacity = motion::animate_from(window, cx, child_id(id, "panel-opacity"), 0., 1., panel_tween);
        let panel_y = motion::animate_from(window, cx, child_id(id, "panel-y"), 8., 0., panel_tween);
        let content_opacity = motion::animate_from(window, cx, child_id(id, "content-opacity"), 0., 1., content_tween);
        let content_y = motion::animate_from(window, cx, child_id(id, "content-y"), 4., 0., content_tween);

        let close_group = "settle-modal-close";
        let close_button = (!self.hide_close_button).then(|| {
            let close = close.clone();
            let focus = keyed_focus(window, cx, child_id(id, "close-focus"), true);
            let focus_visible = is_focus_visible(&focus, window, cx);
            div()
                .id(child_id(id, "close"))
                .track_focus(&focus)
                .group(close_group)
                .absolute()
                .top(px(14.))
                .right(px(14.))
                .p(px(6.))
                .rounded(theme.rounded_md())
                .cursor_pointer()
                .hover(|style| style.bg(theme.surface_raised))
                .on_click(move |_, window, cx| close(window, cx))
                .child(
                    Icon::new(IconName::X)
                        .size(px(14.))
                        .color(theme.text_subtle)
                        .group_hover_color(close_group, theme.text_primary),
                )
                // `focus-ring`
                .children(focus_rings(
                    focus_visible,
                    theme.rounded_md(),
                    0.,
                    &[Ring::focus_ring(&theme)],
                ))
        });

        let content = div()
            .relative()
            .top(px(content_y))
            .opacity(content_opacity)
            .children(self.title.map(|title| {
                div()
                    .pr_8()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .map(|title| if sm { title.tw_text_xl() } else { title.tw_text_lg() })
                    .child(title)
            }))
            .children(self.description.map(|description| {
                div()
                    .mt_1p5()
                    .tw_text_sm()
                    .line_height(relative(1.625))
                    .text_color(theme.text_secondary)
                    .child(description)
            }))
            .when(!self.children.is_empty(), |content| {
                content.child(div().mt_5().children(self.children))
            })
            .when(!self.footer.is_empty(), |content| {
                content.child(div().mt_6().flex().justify_end().gap_2().children(self.footer))
            });

        let mut panel = div()
            .relative()
            .top(px(panel_y))
            .opacity(panel_opacity)
            .w_full()
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .text_color(theme.text_primary)
            .shadow(theme.shadow_elevated.clone())
            .map(|panel| if sm { panel.p_8() } else { panel.p_6() })
            .children(close_button)
            .child(content);
        panel.style().refine(&self.style);

        dialog.child(panel)
    }
}
