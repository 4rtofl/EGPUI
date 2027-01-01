// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Stack Unfold Panel (<https://easyui.site/components/stack-unfold-panel>): a stack of numbered cards that
//! unfold one at a time (or several), each lifting a little when open.
//!
//! The panel keeps which cards are open (the first one at first) unless [`StackUnfoldPanel::expanded_ids`] says.
//! With [`StackUnfoldPanel::on_expanded_change`], a click only reports the new ids, as in EasyUI: the parent then
//! passes them back with `expanded_ids`.
//!
//! # Differences from EasyUI
//!
//! - The body's height is measured while drawing: the first frame of an open card is drawn closed.
//! - No `aria-expanded`/`aria-controls`.
//! - An open `minimal` card, which has no background, shows its shadow inside too: GPUI draws a `BoxShadow` under the
//!   element as well, where CSS draws it only outside.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, Refineable, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, div, prelude::*, px, relative, rgb, rgba,
};

use crate::focus::{is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::auto_height;
use crate::motion::{self, Spring};
use crate::overlay::{Ring, child_id, focus_rings};
use crate::smooth_accordion::item_key;
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, shadow};

/// A card of a [`StackUnfoldPanel`].
pub struct StackCard {
    id: SharedString,
    title: SharedString,
    subtitle: Option<SharedString>,
    content: AnyElement,
    badge: Option<SharedString>,
    disabled: bool,
}

impl StackCard {
    /// A card titled `title` that unfolds `content`. `id` tells it apart from the other cards.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            content: content.into_any_element(),
            badge: None,
            disabled: false,
        }
    }

    /// The smaller line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// The small label at the right.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Whether a click does nothing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// How a [`StackUnfoldPanel`]'s cards look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum StackUnfoldVariant {
    /// Rounded cards with a border all round.
    #[default]
    Default,
    /// Rows with only a line under them.
    Minimal,
}

type ExpandedHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;

/// A stack of cards that unfold. See the [module](self).
#[derive(IntoElement)]
pub struct StackUnfoldPanel {
    id: ElementId,
    cards: Vec<StackCard>,
    expanded_ids: Option<Vec<SharedString>>,
    on_expanded_change: Option<ExpandedHandler>,
    allow_multiple: bool,
    variant: StackUnfoldVariant,
    style: StyleRefinement,
}

impl StackUnfoldPanel {
    /// A panel with no cards yet, one open at a time. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            cards: Vec::new(),
            expanded_ids: None,
            on_expanded_change: None,
            allow_multiple: false,
            variant: StackUnfoldVariant::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The cards, in order.
    pub fn cards(mut self, cards: impl IntoIterator<Item = StackCard>) -> Self {
        self.cards = cards.into_iter().collect();
        self
    }

    /// The ids of the open cards, in place of the ones the panel keeps.
    pub fn expanded_ids<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.expanded_ids = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Runs on a click with the ids that would then be open; the panel no longer keeps them itself.
    pub fn on_expanded_change(mut self, handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }

    /// Whether several cards can be open at once (`false`: opening one closes the others).
    pub fn allow_multiple(mut self, allow: bool) -> Self {
        self.allow_multiple = allow;
        self
    }

    /// How the cards look.
    pub fn variant(mut self, variant: StackUnfoldVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Styled for StackUnfoldPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// EasyUI's `toggleCard`: the ids open after a click on `id`.
fn next_ids(active: &[SharedString], id: &SharedString, allow_multiple: bool) -> Vec<SharedString> {
    if active.contains(id) {
        active.iter().filter(|other| *other != id).cloned().collect()
    } else if allow_multiple {
        active.iter().cloned().chain([id.clone()]).collect()
    } else {
        vec![id.clone()]
    }
}

impl RenderOnce for StackUnfoldPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let first = self.cards.first().map(|card| card.id.clone()).unwrap_or_default();
        let state = window.use_keyed_state(child_id(&id, "expanded"), cx, move |_, _| vec![first]);
        let active = self.expanded_ids.clone().unwrap_or_else(|| state.read(cx).clone());
        let minimal = self.variant == StackUnfoldVariant::Minimal;

        let cards: Vec<AnyElement> = self
            .cards
            .into_iter()
            .enumerate()
            .map(|(index, card)| {
                let expanded = active.contains(&card.id);
                let entered =
                    motion::animate_from(window, cx, item_key(&id, "enter", &card.id), 0., 1., Spring::SMOOTH);
                let turn = motion::animate(
                    window,
                    cx,
                    item_key(&id, "chevron", &card.id),
                    if expanded { std::f32::consts::PI } else { 0. },
                    Spring::SNAPPY,
                );
                // `AnimatePresence initial={false}`: a card open at first does not unfold.
                let shown = motion::animate(
                    window,
                    cx,
                    item_key(&id, "body", &card.id),
                    if expanded { 1. } else { 0. },
                    Spring::SMOOTH,
                );
                let body = (expanded || shown > 0.001).then(|| {
                    let content = div()
                        .px_4()
                        .pb_4()
                        .pt_1()
                        .tw_text_xs()
                        .text_color(theme.text_secondary)
                        .line_height(relative(1.625))
                        .border_t_1()
                        .border_color(theme.border)
                        .child(card.content);
                    auto_height(window, cx, item_key(&id, "height", &card.id), shown, content)
                        .opacity(shown.clamp(0., 1.))
                });

                let toggle = {
                    let state = state.clone();
                    let active = active.clone();
                    let card_id = card.id.clone();
                    let on_change = self.on_expanded_change.clone();
                    let allow_multiple = self.allow_multiple;
                    move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                        let next = next_ids(&active, &card_id, allow_multiple);
                        match &on_change {
                            Some(on_change) => on_change(&next, window, cx),
                            None => state.update(cx, |ids, cx| {
                                *ids = next;
                                cx.notify();
                            }),
                        }
                    }
                };
                let chevron_group = format!("stack-unfold-chevron-{}", card.id);
                // A disabled `<button>` takes no focus.
                let focus = keyed_focus(window, cx, item_key(&id, "trigger-focus", &card.id), true);
                let focus_visible = !card.disabled && is_focus_visible(&focus, window, cx);
                let header = div()
                    .id(item_key(&id, "trigger", &card.id))
                    .when(!card.disabled, |header| header.track_focus(&focus))
                    .w_full()
                    .px_4()
                    .py(px(14.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .when(!card.disabled, |header| header.on_click(toggle))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_family(theme.font_mono.clone())
                                    .text_color(theme.text_subtle)
                                    .child(format!("0{}", index + 1)),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .id(item_key(&id, "title", &card.id))
                                            .tw_text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary)
                                            .hover(|style| style.text_color(rgb(WHITE)))
                                            .child(card.title),
                                    )
                                    .children(card.subtitle.map(|subtitle| {
                                        div()
                                            .mt_0p5()
                                            .text_size(px(11.))
                                            .text_color(theme.text_subtle)
                                            .child(subtitle)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .flex_none()
                            .ml_3()
                            .children(card.badge.map(|badge| {
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_full()
                                    .text_size(px(9.))
                                    .font_family(theme.font_mono.clone())
                                    .bg(theme.surface_raised)
                                    .border_1()
                                    .border_color(theme.border)
                                    .text_color(theme.text_secondary)
                                    .child(badge)
                            }))
                            .child(
                                div()
                                    .id(item_key(&id, "chevron-box", &card.id))
                                    .group(chevron_group.clone())
                                    .p_1()
                                    .rounded(theme.rounded_lg())
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(16.))
                                            .color(theme.text_subtle)
                                            .group_hover_color(chevron_group, rgb(WHITE))
                                            .rotate(gpui::radians(turn)),
                                    ),
                            ),
                    )
                    // `focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white`: the card's
                    // `overflow-hidden` clips it but below the header of an open card, as in a browser.
                    .children(focus_rings(
                        focus_visible,
                        px(0.),
                        0.,
                        &[Ring::tailwind(2., rgb(WHITE))],
                    ));

                let mut card_box = div()
                    .id(item_key(&id, "card", &card.id))
                    .relative()
                    .top(px(15. * (1. - entered)))
                    .opacity(entered.clamp(0., 1.))
                    .overflow_hidden();
                card_box = if minimal {
                    card_box.border_b_1()
                } else {
                    card_box.rounded(theme.rounded_2xl()).border_1()
                };
                card_box = if expanded {
                    card_box
                        .when(!minimal, |card| card.bg(theme.surface_raised))
                        .border_color(theme.border_hover)
                        .shadow(vec![shadow(0., 8., 30., 0., rgba(0x00000066).into())])
                } else {
                    card_box
                        .when(!minimal, |card| card.bg(theme.surface))
                        .border_color(theme.border)
                        .hover(|style| style.border_color(theme.border_hover).bg(theme.surface_raised))
                };
                card_box.child(header).children(body).into_any_element()
            })
            .collect();

        let mut root = div().id(id).w_full().flex().flex_col().gap_2p5();
        root.style().refine(&self.style);
        root.children(cards)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_opens_or_closes_as_easyui_toggles() {
        let ids = |list: &[&'static str]| list.iter().map(|id| SharedString::from(*id)).collect::<Vec<_>>();
        assert_eq!(next_ids(&ids(&["1"]), &"2".into(), false), ids(&["2"]));
        assert_eq!(next_ids(&ids(&["1"]), &"2".into(), true), ids(&["1", "2"]));
        assert_eq!(next_ids(&ids(&["1", "2"]), &"1".into(), false), ids(&["2"]));
    }
}
