// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Morphing Dialog (<https://easyui.site/components/morphing-dialog>): a dialog opened by a trigger of your
//! own, whose title, subtitle and body come in one after another.
//!
//! # Differences from EasyUI
//!
//! - The panel has no shared-layout (`layoutId`) motion. On easyui.site it has none either: no element of the trigger
//!   shares the panel's `layoutId`, so the panel appears where it opens.
//! - The panel disappears at once when closed, as on easyui.site.
//! - The trigger gets no `aria-expanded`, `aria-controls` and `aria-haspopup`: EGPUI fills no accessibility tree.
//! - The backdrop is not blurred, and the rest of [`crate::dialog`]'s differences apply.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, Refineable, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px, rgba,
};

use crate::dialog::Dialog;
use crate::focus::{is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Transition};
use crate::motion::{Spring, Tween};
use crate::overlay::{Ring, child_id, focus_rings};
use crate::tailwind::BREAKPOINT_SM;
use crate::tailwind::TailwindText;
use crate::text::TrackedText;
use crate::theme::{ActiveTheme, shadow};

/// Opens a [`MorphingDialog`]: the trigger calls it from its click.
pub type OpenDialog = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

type TriggerBuilder = Box<dyn FnOnce(OpenDialog) -> AnyElement + 'static>;

/// A dialog that keeps whether it is open, opened by a trigger you draw. See the [module](self).
///
/// ```no_run
/// use egpui::MorphingDialog;
/// use gpui::{div, prelude::*};
/// # fn view() -> impl gpui::IntoElement {
/// MorphingDialog::new("auth", "Authentication Settings")
///     .subtitle("Configure multi-factor tokens and OAuth2 providers.")
///     .trigger(|open| {
///         div()
///             .id("open")
///             .child("Open")
///             .on_click(move |_, window, cx| open(window, cx))
///     })
///     .child("The body")
/// # }
/// ```
#[derive(IntoElement)]
pub struct MorphingDialog {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    trigger: Option<TriggerBuilder>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl MorphingDialog {
    /// A closed dialog headed `title`. `id` tells it apart from the other elements of its parent (EasyUI's `id`,
    /// `"morph-dialog"` by default).
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            trigger: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The smaller text under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// What opens the dialog: `trigger` gets the function that opens it, and returns the element to draw.
    pub fn trigger<E: IntoElement>(mut self, trigger: impl FnOnce(OpenDialog) -> E + 'static) -> Self {
        self.trigger = Some(Box::new(move |open| trigger(open).into_any_element()));
        self
    }
}

impl Styled for MorphingDialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for MorphingDialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MorphingDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let state = window.use_keyed_state(child_id(&id, "open"), cx, |_, _| false);
        let is_open = *state.read(cx);
        let set_open = {
            let state = state.clone();
            move |open: bool, cx: &mut App| {
                state.update(cx, |is_open, cx| {
                    *is_open = open;
                    cx.notify();
                })
            }
        };
        let set_open = Rc::new(set_open);
        let open: OpenDialog = {
            let set_open = set_open.clone();
            Rc::new(move |_, cx| set_open(true, cx))
        };

        let theme = cx.theme().clone();
        let sm = window.viewport_size().width >= BREAKPOINT_SM;
        let dialog = Dialog::new(child_id(&id, "dialog"))
            .open(is_open)
            .on_open_change({
                let set_open = set_open.clone();
                move |open, _, cx| set_open(*open, cx)
            })
            .w_full()
            .max_w(px(512.))
            .overflow_hidden()
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .shadow(vec![shadow(0., 20., 50., 0., rgba(0x00000099).into())])
            .map(|dialog| if sm { dialog.p_8() } else { dialog.p_6() });

        let dialog = if is_open {
            // `initial={{ opacity: 0, y }}` with only a `delay`: framer-motion's own transitions for each value.
            let mut enter = |name: &'static str, y: f32, delay: f32| {
                let opacity = motion::animate_from(
                    window,
                    cx,
                    child_id(&id, name),
                    0.,
                    1.,
                    Transition::from(Tween::FRAMER_DEFAULT).delay(delay),
                );
                let offset = motion::animate_from(
                    window,
                    cx,
                    ElementId::NamedChild(Arc::new(child_id(&id, name)), "y".into()),
                    y,
                    0.,
                    Transition::from(Spring::FRAMER_TRANSFORM).delay(delay),
                );
                (opacity, offset)
            };
            let (title_opacity, title_y) = enter("title", 4., 0.05);
            let subtitle = self.subtitle.map(|subtitle| (subtitle, enter("subtitle", 4., 0.1)));
            let (body_opacity, body_y) = enter("body", 8., 0.15);

            let close_group: SharedString = "morphing-dialog-close".into();
            let close_focus = keyed_focus(window, cx, child_id(&id, "close-focus"), true);
            let close_focus_visible = is_focus_visible(&close_focus, window, cx);
            let header = div()
                .flex()
                .items_start()
                .justify_between()
                .mb_4()
                .child(
                    div()
                        .child(
                            div()
                                .relative()
                                .top(px(title_y))
                                .opacity(title_opacity)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .map(|title| if sm { title.tw_text_xl() } else { title.tw_text_lg() })
                                // `tracking-tight`
                                .child(TrackedText::new(self.title, -0.025).wrap()),
                        )
                        .children(subtitle.map(|(subtitle, (opacity, y))| {
                            div()
                                .relative()
                                .top(px(y))
                                .opacity(opacity)
                                .mt_1()
                                .text_color(theme.text_secondary)
                                .map(|subtitle| {
                                    if sm {
                                        subtitle.tw_text_sm()
                                    } else {
                                        subtitle.tw_text_xs()
                                    }
                                })
                                .child(subtitle)
                        })),
                )
                .child(
                    div()
                        .id(child_id(&id, "close"))
                        .track_focus(&close_focus)
                        .group(close_group.clone())
                        .flex_none()
                        .p(px(6.))
                        .rounded(theme.rounded_lg())
                        .cursor_pointer()
                        .hover(|style| style.bg(theme.surface_raised))
                        .on_click({
                            let set_open = set_open.clone();
                            move |_, _, cx| set_open(false, cx)
                        })
                        .child(
                            Icon::new(IconName::X)
                                .size(px(16.))
                                .color(theme.text_subtle)
                                .group_hover_color(close_group, theme.text_primary),
                        )
                        // `focus-ring`
                        .children(focus_rings(
                            close_focus_visible,
                            theme.rounded_lg(),
                            0.,
                            &[Ring::focus_ring(&theme)],
                        )),
                );

            let mut surface = div().relative().child(header).child(
                div()
                    .relative()
                    .top(px(body_y))
                    .opacity(body_opacity)
                    .mt_4()
                    .children(self.children),
            );
            surface.style().refine(&self.style);
            dialog.child(surface)
        } else {
            dialog
        };

        let trigger = self.trigger.map(|trigger| trigger(open));
        div().flex().children(trigger).child(dialog)
    }
}
