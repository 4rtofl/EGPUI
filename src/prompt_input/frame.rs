// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The composer's card: the ground, rounded corners and shadow round the chips, the text field and the toolbar, with
//! the overlay that shows where dragged files can be dropped on it.
//!
//! [`PromptFrame`] holds what the caller puts in it. It can have a ring round it (a thin outline) that lights as the
//! box has the focus ([`PromptFrame::focused`]); EasyUI has none, as its `boxShadow` replaces `ring-1` and the
//! `focus-within` ring.

use std::rc::Rc;

use gpui::{
    AnyElement, App, DragMoveEvent, ElementId, ExternalPaths, FontWeight, Hsla, InteractiveElement, IntoElement,
    MouseDownEvent, ParentElement, RenderOnce, SharedString, Stateful, Styled, Window, div, prelude::*, px,
};

use crate::focus::outline;
use crate::motion::{self, Easing, Tween};
use crate::path_icon::PathIcon;
use crate::pressable::child_id;
use crate::tailwind::{NEUTRAL_200, NEUTRAL_400, NEUTRAL_700};
use crate::theme::{ActiveTheme, shadow};

use super::{CLIP, hex, tone};

/// The colors of a [`PromptFrame`].
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct PromptFrameColors {
    /// The ground of the card.
    pub background: Hsla,
    /// The ring round the card at rest; none draws no ring.
    pub ring: Option<Hsla>,
    /// The ring while the box has the focus; none leaves it as at rest.
    pub ring_focused: Option<Hsla>,
    /// The ground of the overlay that shows where files can be dropped.
    pub drop_background: Hsla,
    /// The text and the icon of the overlay.
    pub drop_text: Hsla,
    /// The outline of the overlay.
    pub drop_outline: Hsla,
}

/// The sizes and motions of a [`PromptFrame`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct PromptFrameMetrics {
    /// The card's corners.
    pub radius: f32,
    /// The room round what it holds.
    pub padding: f32,
    /// The opacity of a card that is disabled.
    pub disabled_opacity: f32,
    /// The room between what is put at the top ([`PromptFrame::top`]) and what follows.
    pub top_gap: f32,
    /// How the ring moves to its color while the box has the focus.
    pub ring_transition: Tween,
    /// How the drop overlay comes and goes.
    pub drop_transition: Tween,
    /// Whether the overlay's outline is dashed (it is solid in EasyUI: `ring-dashed` is no Tailwind class).
    pub drop_dashed: bool,
}

/// The names a window test finds the parts of a [`PromptFrame`] by (GPUI's `debug_selector`). None has a name by
/// default.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PromptFrameSelectors {
    /// The card.
    pub frame: Option<SharedString>,
}

type Edit<T> = Box<dyn Fn(&mut T)>;
type DropHandler = Rc<dyn Fn(&ExternalPaths, &mut Window, &mut App) + 'static>;
type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;
type IconBuilder = Box<dyn FnOnce(Hsla) -> AnyElement>;

/// The composer's card. See the [module](self).
#[derive(IntoElement)]
pub struct PromptFrame {
    id: ElementId,
    children: Vec<AnyElement>,
    top: Option<AnyElement>,
    disabled: bool,
    focused: bool,
    on_drop: Option<DropHandler>,
    on_mouse_down_capture: Option<MouseDownHandler>,
    drop_label: SharedString,
    drop_icon: Option<IconBuilder>,
    colors: Option<Edit<PromptFrameColors>>,
    metrics: Option<Edit<PromptFrameMetrics>>,
    selectors: Option<Edit<PromptFrameSelectors>>,
}

impl PromptFrame {
    /// A card `id` tells apart from the others.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            top: None,
            disabled: false,
            focused: false,
            on_drop: None,
            on_mouse_down_capture: None,
            drop_label: "Drop files to attach".into(),
            drop_icon: None,
            colors: None,
            metrics: None,
            selectors: None,
        }
    }

    /// What is across the top of the card, over its padding and to its sides: another surface that joins it.
    pub fn top(mut self, top: impl IntoElement) -> Self {
        self.top = Some(top.into_any_element());
        self
    }

    /// Whether the card is disabled: faint.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the box has the focus: the ring is in [`PromptFrameColors::ring_focused`].
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Takes files dragged from outside the window and dropped on the card: shows where they can be dropped while one is
    /// over it, and runs `handler` with them. Without it the card takes no files.
    pub fn on_drop(mut self, handler: impl Fn(&ExternalPaths, &mut Window, &mut App) + 'static) -> Self {
        self.on_drop = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` for a press of the left or another button anywhere in the card, before what is under it, such
    /// as the text field, takes it: the field keeps its own presses to itself otherwise.
    pub fn on_mouse_down_capture(mut self, handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_mouse_down_capture = Some(Rc::new(handler));
        self
    }

    /// What the drop overlay says ("Drop files to attach").
    pub fn drop_label(mut self, label: impl Into<SharedString>) -> Self {
        self.drop_label = label.into();
        self
    }

    /// The icon of the drop overlay, built from its color (the paperclip by default).
    pub fn drop_icon(mut self, build: impl FnOnce(Hsla) -> AnyElement + 'static) -> Self {
        self.drop_icon = Some(Box::new(build));
        self
    }

    /// Changes the theme's colors of the card.
    pub fn colors(mut self, edit: impl Fn(&mut PromptFrameColors) + 'static) -> Self {
        self.colors = Some(Box::new(edit));
        self
    }

    /// Changes the sizes and motions of the card.
    pub fn metrics(mut self, edit: impl Fn(&mut PromptFrameMetrics) + 'static) -> Self {
        self.metrics = Some(Box::new(edit));
        self
    }

    /// Names the parts of the card for a window test.
    pub fn selectors(mut self, edit: impl Fn(&mut PromptFrameSelectors) + 'static) -> Self {
        self.selectors = Some(Box::new(edit));
        self
    }
}

impl ParentElement for PromptFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PromptFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let mut colors = PromptFrameColors {
            background: tone(dark, gpui::white(), hex(0x0f0f10)),
            ring: None,
            ring_focused: None,
            drop_background: tone(dark, gpui::white().opacity(0.85), gpui::black().opacity(0.75)),
            drop_text: tone(dark, hex(NEUTRAL_700), hex(NEUTRAL_200)),
            drop_outline: tone(dark, hex(NEUTRAL_400), gpui::white().opacity(0.4)),
        };
        if let Some(edit) = &self.colors {
            edit(&mut colors);
        }
        let mut metrics = PromptFrameMetrics {
            radius: 24.,
            padding: 8.,
            disabled_opacity: 0.6,
            top_gap: 4.,
            ring_transition: Tween::tailwind(0.2),
            drop_transition: Tween::new(0.12, Easing::EASE_IN_OUT),
            drop_dashed: false,
        };
        if let Some(edit) = &self.metrics {
            edit(&mut metrics);
        }
        let mut selectors = PromptFrameSelectors::default();
        if let Some(edit) = &self.selectors {
            edit(&mut selectors);
        }
        let radius = px(metrics.radius);

        let dragging = window.use_keyed_state(child_id(&self.id, "dragging"), cx, |_, _| false);
        let over = *dragging.read(cx) && cx.has_active_drag();
        let drop = (self.on_drop.is_some())
            .then(|| motion::presence(window, cx, child_id(&self.id, "drop"), over, metrics.drop_transition))
            .flatten()
            .map(|shown| {
                let label_color = colors.drop_text;
                let icon = match self.drop_icon {
                    Some(build) => build(label_color),
                    None => PathIcon::stroked(CLIP, 1.8, px(18.), label_color).into_any_element(),
                };
                let overlay = div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(radius)
                    .bg(colors.drop_background)
                    .opacity(shown.clamp(0., 1.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(label_color)
                            .child(icon)
                            .child(self.drop_label.clone()),
                    );
                if metrics.drop_dashed {
                    overlay.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(radius)
                            .border_2()
                            .border_dashed()
                            .border_color(colors.drop_outline),
                    )
                } else {
                    overlay.child(outline(radius, 2., 0., colors.drop_outline))
                }
            });

        let ring = match (colors.ring, colors.ring_focused) {
            (None, None) => None,
            (rest, focused) => {
                let rest = rest.unwrap_or(gpui::transparent_black());
                let target = if self.focused { focused.unwrap_or(rest) } else { rest };
                Some(motion::transition_color(
                    window,
                    cx,
                    child_id(&self.id, "ring"),
                    target,
                    metrics.ring_transition,
                ))
            }
        };

        let mut card: Stateful<gpui::Div> = div()
            .id(self.id.clone())
            .relative()
            .rounded(radius)
            .bg(colors.background)
            .p(px(metrics.padding))
            // The inline `boxShadow` takes the place of the `ring-1` and of the `focus-within` ring.
            .shadow(vec![
                shadow(0., 1., 2., 0., gpui::black().opacity(0.04)),
                shadow(0., 18., 40., -24., gpui::black().opacity(0.25)),
            ])
            .when(self.disabled, |card| card.opacity(metrics.disabled_opacity));
        if let Some(selector) = selectors.frame.clone() {
            let selector = selector.to_string();
            card = card.debug_selector(move || selector.clone());
        }
        if let Some(handler) = self.on_mouse_down_capture {
            card = card.capture_any_mouse_down(move |event, window, cx| handler(event, window, cx));
        }
        if let Some(handler) = self.on_drop {
            let moving = dragging.clone();
            let dropped = dragging.clone();
            card = card
                .on_drag_move::<ExternalPaths>(move |event: &DragMoveEvent<ExternalPaths>, _, cx| {
                    let inside = event.bounds.contains(&event.event.position);
                    moving.update(cx, |dragging, cx| {
                        if *dragging != inside {
                            *dragging = inside;
                            cx.notify();
                        }
                    });
                })
                .on_drop(move |paths: &ExternalPaths, window, cx| {
                    dropped.update(cx, |dragging, cx| {
                        *dragging = false;
                        cx.notify();
                    });
                    handler(paths, window, cx);
                });
        }
        card.when_some(self.top, |card, top| {
            card.child(
                div()
                    .mx(px(-metrics.padding))
                    .mt(px(-metrics.padding))
                    .mb(px(metrics.top_gap))
                    .flex()
                    .flex_col()
                    .child(top),
            )
        })
        .children(self.children)
        .children(drop)
        .children(ring.map(|ring| outline(radius, 1., 0., ring)))
    }
}
