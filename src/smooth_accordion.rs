//! EasyUI's Smooth Accordion (<https://easyui.site/components/smooth-accordion>): sections that open and close with
//! their content's height following `springGentle`, and a chevron that turns over.
//!
//! The accordion keeps which sections are open; [`SmoothAccordion::default_open`] says which are open at first.
//!
//! # EasyUI との違い
//!
//! - The content's height is measured while drawing: the first frame of a section open at first is drawn closed.
//! - No `aria-expanded`.

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, Refineable, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, div, prelude::*, px, relative, rgb,
};
use std::sync::Arc;

use crate::focus::{is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::auto_height;
use crate::motion::{self, Spring};
use crate::overlay::{Ring, child_id, focus_rings};
use crate::tailwind::BREAKPOINT_SM;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

/// A section of a [`SmoothAccordion`].
pub struct AccordionItem {
    id: SharedString,
    title: SharedString,
    subtitle: Option<SharedString>,
    content: AnyElement,
}

impl AccordionItem {
    /// A section titled `title`, showing `content` when open. `id` tells it apart from the other sections.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            content: content.into_any_element(),
        }
    }

    /// The smaller line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

/// Sections that open and close. See the [module](self).
#[derive(IntoElement)]
pub struct SmoothAccordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    allow_multiple: bool,
    default_open: Vec<SharedString>,
    style: StyleRefinement,
}

impl SmoothAccordion {
    /// An accordion with no sections yet, one open at a time, none open at first. `id` tells it apart from the other
    /// elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            allow_multiple: false,
            default_open: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The sections.
    pub fn items(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Whether several sections can be open at once (`false`: opening one closes the others).
    pub fn allow_multiple(mut self, allow: bool) -> Self {
        self.allow_multiple = allow;
        self
    }

    /// The ids of the sections open at first.
    pub fn default_open<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.default_open = ids.into_iter().map(Into::into).collect();
        self
    }
}

impl Styled for SmoothAccordion {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Opens or closes `id` among `open`, as EasyUI's `toggle` does.
pub(crate) fn toggle(open: &mut Vec<SharedString>, id: &SharedString, allow_multiple: bool) {
    let was_open = open.contains(id);
    if allow_multiple {
        if was_open {
            open.retain(|other| other != id);
        } else {
            open.push(id.clone());
        }
    } else {
        open.clear();
        if !was_open {
            open.push(id.clone());
        }
    }
}

pub(crate) fn item_key(id: &ElementId, name: &'static str, item: &SharedString) -> ElementId {
    ElementId::NamedChild(Arc::new(child_id(id, name)), item.clone())
}

impl RenderOnce for SmoothAccordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let default_open = self.default_open.clone();
        let state = window.use_keyed_state(child_id(&id, "open"), cx, move |_, _| default_open);
        let open_ids = state.read(cx).clone();
        let wide = window.viewport_size().width >= BREAKPOINT_SM;
        let allow_multiple = self.allow_multiple;

        let sections: Vec<AnyElement> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let open = open_ids.contains(&item.id);
                let turn = motion::animate(
                    window,
                    cx,
                    item_key(&id, "chevron", &item.id),
                    if open { std::f32::consts::PI } else { 0. },
                    Spring::SNAPPY,
                );
                // `AnimatePresence initial={false}`: a section open at first does not unfold.
                let shown = motion::animate(
                    window,
                    cx,
                    item_key(&id, "content", &item.id),
                    if open { 1. } else { 0. },
                    Spring::GENTLE,
                );
                let content = (open || shown > 0.001).then(|| {
                    let body = div()
                        .px_4()
                        .pb_4()
                        .pt_1()
                        .map(|body| if wide { body.tw_text_sm() } else { body.tw_text_xs() })
                        .text_color(theme.text_secondary)
                        .line_height(relative(1.625))
                        .child(item.content);
                    auto_height(window, cx, item_key(&id, "height", &item.id), shown, body).opacity(shown.clamp(0., 1.))
                });
                let toggle_open = {
                    let state = state.clone();
                    let item_id = item.id.clone();
                    move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                        state.update(cx, |open, cx| {
                            toggle(open, &item_id, allow_multiple);
                            cx.notify();
                        });
                    }
                };
                let focus = keyed_focus(window, cx, item_key(&id, "trigger-focus", &item.id), true);
                let focus_visible = is_focus_visible(&focus, window, cx);
                div()
                    .when(index > 0, |section| section.border_t_1().border_color(rgb(0x1f1f1f)))
                    .child(
                        div()
                            .id(item_key(&id, "trigger", &item.id))
                            .track_focus(&focus)
                            .flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .p_4()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_primary)
                            .hover(|style| style.bg(theme.surface_raised))
                            .cursor_pointer()
                            .on_click(toggle_open)
                            .child(
                                div()
                                    .child(div().tw_text_sm().child(item.title))
                                    .children(item.subtitle.map(|subtitle| {
                                        div()
                                            .mt_0p5()
                                            .tw_text_xs()
                                            .text_color(theme.text_subtle)
                                            .child(subtitle)
                                    })),
                            )
                            .child(
                                div().ml_2().flex_none().child(
                                    Icon::new(IconName::ChevronDown)
                                        .size(px(16.))
                                        .color(theme.text_subtle)
                                        .rotate(gpui::radians(turn)),
                                ),
                            )
                            // `focus-ring`
                            .children(focus_rings(focus_visible, px(0.), 0., &[Ring::focus_ring(&theme)])),
                    )
                    .children(content)
                    .into_any_element()
            })
            .collect();

        let mut root = div()
            .id(id)
            .flex()
            .flex_col()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .overflow_hidden();
        root.style().refine(&self.style);
        root.children(sections)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_one_closes_the_others_unless_several_may_be_open() {
        let (a, b): (SharedString, SharedString) = ("a".into(), "b".into());
        let mut open = vec![a.clone()];
        toggle(&mut open, &b, false);
        assert_eq!(open, std::slice::from_ref(&b));
        toggle(&mut open, &b, false);
        assert!(open.is_empty());
        toggle(&mut open, &a, true);
        toggle(&mut open, &b, true);
        assert_eq!(open, [a.clone(), b.clone()]);
        toggle(&mut open, &a, true);
        assert_eq!(open, [b]);
    }
}
