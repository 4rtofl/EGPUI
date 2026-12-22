// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Focus Mode (<https://easyui.site/components/focus-mode>): a grid of cards where focusing one dims the
//! others and shows a banner to leave focus mode.
//!
//! A card's focus button, its Focus View button, the banner's Exit button and Esc change the focused card. The cards
//! keep their own focused card; [`FocusMode::focused_id`] sets it whenever its value changes, as EasyUI's
//! `focusedId` does.
//!
//! # Differences from EasyUI
//!
//! - The focused card's `scale` (1.02) is not drawn: GPUI cannot scale a `div` and its content. Its border, shadow and
//!   the other cards' opacity still change on `springGentle`.
//! - EasyUI's `layout` animation is drawn as two heights that follow `springGentle`: the space the banner takes above
//!   the grid, and the space of a card's Focus View button when it goes or comes back.
//! - Esc is taken from the window's keystrokes before anything else gets them, as EasyUI's listener on `window` does.
//! - The shadow changes at once when the focus does, as framer-motion does with two shadows it cannot mix.
//! - A card's border does not lighten on hover: in EasyUI the animated `borderColor` is an inline style, which wins
//!   over `hover:border-border-hover`.
//! - No `title` tooltips.
//! - The cards are not `overflow-hidden`: taffy sizes a grid row to a clipped item's padding only, so the cards would
//!   lose their content. Nothing in a card reaches past its edge.
//! - A dimmed card (20% opacity) shows its own shadow through it: GPUI draws a `BoxShadow` under the element too, where
//!   CSS draws it only outside.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, Entity, FontWeight, Hsla, IntoElement, Pixels, Refineable,
    RenderOnce, SharedString, StyleRefinement, Styled, Subscription, Window, div, prelude::*, px, relative, rgb, rgba,
};

use crate::focus::{is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::{self, Spring};
use crate::overlay::{Ring, child_id, focus_rings, pulse};
use crate::tailwind::TailwindText;
use crate::tailwind::{BREAKPOINT_MD, BREAKPOINT_SM, EMERALD_400, WHITE};
use crate::text::TrackedText;
use crate::theme::{ActiveTheme, Theme, shadow};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

/// A card of a [`FocusMode`].
#[derive(Clone)]
pub struct FocusModeItem {
    /// What tells it apart from the other cards.
    pub id: SharedString,
    /// Its heading.
    pub title: SharedString,
    /// The small line above the heading.
    pub category: Option<SharedString>,
    /// The big figure.
    pub metric: Option<SharedString>,
    /// The change under the figure (only with a figure).
    pub delta: Option<SharedString>,
    content: Content,
}

impl FocusModeItem {
    /// A card whose body `content` draws.
    pub fn new<E: IntoElement>(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: None,
            metric: None,
            delta: None,
            content: Rc::new(move |window, cx| content(window, cx).into_any_element()),
        }
    }

    /// The small line above the heading.
    pub fn category(mut self, category: impl Into<SharedString>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// The big figure.
    pub fn metric(mut self, metric: impl Into<SharedString>) -> Self {
        self.metric = Some(metric.into());
        self
    }

    /// The change under the figure.
    pub fn delta(mut self, delta: impl Into<SharedString>) -> Self {
        self.delta = Some(delta.into());
        self
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn note(text: &'static str, cx: &App) -> impl IntoElement {
    div().tw_text_xs().text_color(cx.theme().text_secondary).child(text)
}

/// EasyUI's three cards: revenue, API throughput and developers.
pub fn default_items() -> Vec<FocusModeItem> {
    vec![
        FocusModeItem::new("revenue", "Monthly Recurring Revenue", |_, cx| {
            let theme = cx.theme();
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(note(
                    "Gross expansion revenue driven by 42 net-new enterprise team conversions this cycle.",
                    cx,
                ))
                .child(
                    div()
                        .h_16()
                        .rounded(theme.rounded_lg())
                        .bg(theme.surface_raised)
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .items_end()
                        .gap_1p5()
                        .p_2()
                        .children([35., 45., 60., 50., 75., 90., 85., 100.].into_iter().enumerate().map(
                            |(i, height): (usize, f32)| {
                                div()
                                    .id(("revenue-bar", i))
                                    .flex_1()
                                    .h(relative(height / 100.))
                                    .bg(hex(WHITE).opacity(0.7))
                                    .hover(|style| style.bg(hex(WHITE)))
                                    .rounded(theme.rounded_sm())
                            },
                        )),
                )
        })
        .category("Financials")
        .metric("$148,290")
        .delta("+18.4% vs last month"),
        FocusModeItem::new("traffic", "Edge API Throughput", |_, cx| {
            let theme = cx.theme();
            let tile = |label: &'static str, value: &'static str, color: Hsla| {
                div()
                    .p_2()
                    .rounded(theme.rounded())
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .child(div().text_color(theme.text_subtle).child(label))
                    .child(div().text_color(color).font_weight(FontWeight::BOLD).child(value))
            };
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(note(
                    "Global Anycast network serving p99 latencies under 14ms across all regions.",
                    cx,
                ))
                .child(
                    div()
                        .grid()
                        .grid_cols(2)
                        .gap_2()
                        .text_size(px(11.))
                        .font_family(theme.font_mono.clone())
                        .child(tile("Cache Hit", "96.4%", hex(EMERALD_400)))
                        .child(tile("P99 TTFB", "12.1ms", theme.text_primary)),
                )
        })
        .category("Infrastructure")
        .metric("42.8M req/s")
        .delta("99.998% uptime"),
        FocusModeItem::new("users", "Active Developers", |_, cx| {
            let theme = cx.theme();
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(note(
                    "Weekly active engineers utilizing CLI component scaffolding across 140+ countries.",
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .pt_2()
                        .child(
                            // `animate-pulse`.
                            div()
                                .flex_none()
                                .size_2()
                                .rounded_full()
                                .bg(hex(EMERALD_400))
                                .with_animation(
                                    "focus-mode-live",
                                    Animation::new(Duration::from_secs(2)).repeat(),
                                    |dot, t| dot.opacity(pulse(t)),
                                ),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .text_size(px(11.))
                                .font_family(theme.font_mono.clone())
                                .text_color(theme.text_primary)
                                .child("892 live deployment pipelines"),
                        ),
                )
        })
        .category("Adoption")
        .metric("18,450")
        .delta("+2,100 this week"),
    ]
}

type FocusHandler = Rc<dyn Fn(&Option<SharedString>, &mut Window, &mut App) + 'static>;

/// A grid of cards to focus one at a time. See the [module](self).
#[derive(IntoElement)]
pub struct FocusMode {
    id: ElementId,
    items: Vec<FocusModeItem>,
    focused_id: Option<Option<SharedString>>,
    on_focus_change: Option<FocusHandler>,
    dim_opacity: f32,
    style: StyleRefinement,
}

impl FocusMode {
    /// EasyUI's three cards, none focused. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: default_items(),
            focused_id: None,
            on_focus_change: None,
            dim_opacity: 0.2,
            style: StyleRefinement::default(),
        }
    }

    /// The cards.
    pub fn items(mut self, items: impl IntoIterator<Item = FocusModeItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Focuses the card of `id` (none: no card) whenever this value changes.
    pub fn focused_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.focused_id = Some(id.map(Into::into));
        self
    }

    /// Runs when the focused card changes, with its id (none: no card).
    pub fn on_focus_change(mut self, handler: impl Fn(&Option<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_focus_change = Some(Rc::new(handler));
        self
    }

    /// The other cards' opacity while one is focused (0.2; EasyUI suggests 0.15 to 0.35).
    pub fn dim_opacity(mut self, opacity: f32) -> Self {
        self.dim_opacity = opacity;
        self
    }
}

impl Styled for FocusMode {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Default)]
struct FocusState {
    active: Option<SharedString>,
    synced: Option<Option<SharedString>>,
    on_focus_change: Option<FocusHandler>,
    escape: Option<Subscription>,
    banner_height: Pixels,
    button_height: Pixels,
}

fn set_focus(state: &Entity<FocusState>, id: Option<SharedString>, window: &mut Window, cx: &mut App) {
    let handler = state.update(cx, |state, cx| {
        state.active = id.clone();
        cx.notify();
        state.on_focus_change.clone()
    });
    if let Some(handler) = handler {
        handler(&id, window, cx);
    }
}

fn card_key(id: &ElementId, name: &'static str, item: &SharedString) -> ElementId {
    ElementId::NamedChild(Arc::new(child_id(id, name)), item.clone())
}

impl RenderOnce for FocusMode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let state = window.use_keyed_state(child_id(&id, "focus"), cx, |_, _| FocusState::default());
        let weak = state.downgrade();
        let window_id = window.window_handle().window_id();
        let active = state.update(cx, |state, cx| {
            state.on_focus_change = self.on_focus_change.clone();
            if let Some(focused) = &self.focused_id
                && state.synced.as_ref() != Some(focused)
            {
                state.active = focused.clone();
                state.synced = Some(focused.clone());
            }
            if state.active.is_none() {
                state.escape = None;
            } else if state.escape.is_none() {
                state.escape = Some(cx.intercept_keystrokes(move |event, window, cx| {
                    if event.keystroke.key == "escape"
                        && window.window_handle().window_id() == window_id
                        && let Some(state) = weak.upgrade()
                        && state.read(cx).active.is_some()
                    {
                        set_focus(&state, None, window, cx);
                    }
                }));
            }
            state.active.clone()
        });
        let (banner_height, button_height) = {
            let state = state.read(cx);
            (state.banner_height, state.button_height)
        };
        let wide = window.viewport_size().width >= BREAKPOINT_SM;
        let columns = if window.viewport_size().width >= BREAKPOINT_MD {
            3
        } else {
            1
        };

        let exit_focus = keyed_focus(window, cx, child_id(&id, "exit-focus"), true);
        let exit_visible = is_focus_visible(&exit_focus, window, cx);
        let banner =
            motion::presence(window, cx, child_id(&id, "banner"), active.is_some(), Spring::SNAPPY).map(|shown| {
                let title = active
                    .as_ref()
                    .and_then(|active| self.items.iter().find(|item| &item.id == active))
                    .map(|item| item.title.clone())
                    .unwrap_or_default();
                let exit = {
                    let state = state.clone();
                    move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| set_focus(&state, None, window, cx)
                };
                div()
                    .absolute()
                    .top(px(-10. * (1. - shown)))
                    .left_0()
                    .right_0()
                    .opacity(shown.clamp(0., 1.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_2()
                    .rounded(theme.rounded_xl())
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .tw_text_xs()
                    .child(layout::write_bounds(&state, |state, bounds| {
                        layout::set(&mut state.banner_height, bounds.size.height)
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_color(theme.text_secondary)
                            .child(Icon::new(IconName::Focus).size(px(14.)).color(hex(WHITE)))
                            .child("Focus Mode Active: ")
                            .child(
                                div()
                                    .text_color(theme.text_primary)
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(wide, |row| {
                                row.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .text_size(px(10.))
                                        .font_family(theme.font_mono.clone())
                                        .text_color(theme.text_subtle)
                                        .child("Press")
                                        .child(
                                            div()
                                                .px_1()
                                                .py_0p5()
                                                .bg(theme.surface)
                                                .border_1()
                                                .border_color(theme.border)
                                                .rounded(theme.rounded())
                                                .text_color(theme.text_primary)
                                                .child("ESC"),
                                        )
                                        .child("to exit"),
                                )
                            })
                            .child(
                                div()
                                    .id(child_id(&id, "exit"))
                                    .track_focus(&exit_focus)
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .px_2p5()
                                    .py_1()
                                    .rounded(theme.rounded_md())
                                    .bg(theme.surface)
                                    .hover(|style| style.bg(hex(0x171717)))
                                    .text_color(theme.text_primary)
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .border_1()
                                    .border_color(theme.border)
                                    .cursor_pointer()
                                    .on_click(exit)
                                    .child(Icon::new(IconName::X).size(px(12.)).color(theme.text_primary))
                                    .child("Exit")
                                    // `focus-ring`
                                    .children(focus_rings(
                                        exit_visible,
                                        theme.rounded_md(),
                                        1.,
                                        &[Ring::focus_ring(&theme)],
                                    )),
                            ),
                    )
            });
        // The banner leaves before the grid moves up, as `AnimatePresence` keeps it in the layout until it has left.
        let space = motion::animate(
            window,
            cx,
            child_id(&id, "banner-space"),
            if banner.is_some() {
                // `banner_height` is inside the banner's 1px border; `mb-4` below it.
                f32::from(banner_height) + 2. + 16.
            } else {
                0.
            },
            Spring::GENTLE,
        );

        let cards: Vec<AnyElement> = self
            .items
            .iter()
            .map(|item| {
                let focused = active.as_ref() == Some(&item.id);
                let dimmed = active.is_some() && !focused;
                let opacity = motion::animate(
                    window,
                    cx,
                    card_key(&id, "opacity", &item.id),
                    if dimmed { self.dim_opacity } else { 1. },
                    Spring::GENTLE,
                );
                let lit = motion::animate(
                    window,
                    cx,
                    card_key(&id, "focus", &item.id),
                    if focused { 1. } else { 0. },
                    Spring::GENTLE,
                );
                let quick = !focused && !dimmed;
                let quick_space = motion::animate(
                    window,
                    cx,
                    card_key(&id, "quick", &item.id),
                    if quick { 1. } else { 0. },
                    Spring::GENTLE,
                );
                card(
                    &id,
                    item,
                    Card {
                        focused,
                        dimmed,
                        opacity,
                        lit,
                        quick,
                        quick_height: button_height * quick_space.max(0.),
                        quick_settled: quick_space >= 1.,
                    },
                    &state,
                    &theme,
                    window,
                    cx,
                )
            })
            .collect();

        let mut root = div()
            .id(id.clone())
            .relative()
            .w_full()
            .font_family(theme.font_sans.clone());
        root.style().refine(&self.style);
        root.children(banner)
            .child(div().h(px(space.max(0.))))
            .child(div().grid().grid_cols(columns).gap_4().children(cards))
    }
}

struct Card {
    focused: bool,
    dimmed: bool,
    opacity: f32,
    lit: f32,
    quick: bool,
    quick_height: Pixels,
    /// Whether the Focus View button's space is all there, not growing or shrinking.
    quick_settled: bool,
}

fn card(
    id: &ElementId,
    item: &FocusModeItem,
    look: Card,
    state: &Entity<FocusState>,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let item_id = item.id.clone();
    let toggle_group = format!("focus-mode-toggle-{}", item.id);
    let quick_group = format!("focus-mode-quick-{}", item.id);

    let toggle = {
        let state = state.clone();
        let item_id = item_id.clone();
        let focused = look.focused;
        let dimmed = look.dimmed;
        let focus = keyed_focus(window, cx, card_key(id, "toggle-focus", &item.id), true);
        let focus_visible = is_focus_visible(&focus, window, cx);
        div()
            .id(card_key(id, "toggle", &item.id))
            .track_focus(&focus)
            .group(toggle_group.clone())
            .flex_none()
            .p_1p5()
            .rounded(theme.rounded_lg())
            .border_1()
            .map(|button| {
                if focused {
                    button.bg(hex(0xfafafa)).border_color(gpui::transparent_black())
                } else {
                    button.bg(theme.surface_raised).border_color(theme.border)
                }
            })
            .when(!look.dimmed && !focused, |button| {
                button.hover(|style| style.bg(hex(0x171717)))
            })
            .when(!look.dimmed, |button| button.cursor_pointer())
            // A dimmed card's `pointer-events-none` stops the mouse, not the keys: its button still takes Tab, Enter
            // and Space.
            .on_click(move |event, window, cx| {
                if dimmed && !event.is_keyboard() {
                    return;
                }
                let next = (!focused).then(|| item_id.clone());
                set_focus(&state, next, window, cx)
            })
            // `focus-ring`
            .children(focus_rings(
                focus_visible,
                theme.rounded_lg(),
                1.,
                &[Ring::focus_ring(theme)],
            ))
            .child(if focused {
                Icon::new(IconName::X).size(px(14.)).color(hex(0x050505))
            } else {
                Icon::new(IconName::Focus)
                    .size(px(14.))
                    .color(theme.text_subtle)
                    .when(!look.dimmed, |icon| {
                        icon.group_hover_color(toggle_group.clone(), hex(WHITE))
                    })
            })
    };

    let header = div()
        .flex()
        .items_start()
        .justify_between()
        .gap_2()
        .mb_3()
        .child(
            // GPUI's text is as wide as its unwrapped line at the smallest, so the title wraps only with `min_w_0`.
            div()
                .min_w_0()
                .children(item.category.clone().map(|category| {
                    div()
                        .text_size(px(10.))
                        .font_family(theme.font_mono.clone())
                        .text_color(theme.text_subtle)
                        // `uppercase tracking-wider`
                        .child(TrackedText::new(category.to_uppercase(), 0.05).wrap())
                }))
                .child(
                    div()
                        .mt_0p5()
                        .tw_text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        // `tracking-tight`
                        .child(TrackedText::new(item.title.clone(), -0.025).wrap()),
                ),
        )
        .child(toggle);

    let metric = item.metric.clone().map(|metric| {
        div()
            .mb_4()
            .child(
                div()
                    .tw_text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .font_family(theme.font_mono.clone())
                    .text_color(theme.text_primary)
                    // `tracking-tight`
                    .child(TrackedText::new(metric, -0.025)),
            )
            .children(item.delta.clone().map(|delta| {
                div()
                    .mt_0p5()
                    .text_size(px(11.))
                    .font_family(theme.font_mono.clone())
                    .text_color(hex(EMERALD_400))
                    .child(delta)
            }))
    });

    // `mt-4` and the Focus View button, whose space follows the card's `layout` animation when it goes or comes.
    let quick = {
        let state = state.clone();
        let item_id = item_id.clone();
        let quick_focus = keyed_focus(window, cx, card_key(id, "quick-focus", &item.id), true);
        let quick_visible = is_focus_visible(&quick_focus, window, cx);
        let button = look.quick.then(|| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .pt_4()
                .child(layout::write_bounds(&state, |state, bounds| {
                    layout::set(&mut state.button_height, bounds.size.height)
                }))
                .child(
                    div()
                        .id(card_key(id, "quick", &item.id))
                        .track_focus(&quick_focus)
                        .group(quick_group.clone())
                        .w_full()
                        .py_1p5()
                        .rounded(theme.rounded_lg())
                        .bg(theme.surface_raised)
                        .hover(|style| style.bg(hex(0x171717)).text_color(theme.text_primary))
                        .border_1()
                        .border_color(theme.border)
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .cursor_pointer()
                        .on_click(move |_, window, cx| set_focus(&state, Some(item_id.clone()), window, cx))
                        .child(
                            Icon::new(IconName::Focus)
                                .size(px(12.))
                                .color(theme.text_secondary)
                                .group_hover_color(quick_group.clone(), theme.text_primary),
                        )
                        .child("Focus View")
                        // `focus-ring`
                        .children(focus_rings(
                            quick_visible,
                            theme.rounded_lg(),
                            1.,
                            &[Ring::focus_ring(theme)],
                        )),
                )
        });
        // Clipped only while the space grows or shrinks, so that the button's ring shows around it.
        div()
            .relative()
            .when(!look.quick_settled, |space| space.overflow_hidden())
            .h(look.quick_height)
            .children(button)
    };

    let border = motion::mix(hex(0x1f1f1f), hex(0x4a4a4a), look.lit);
    let shadows = if look.focused {
        vec![
            shadow(0., 20., 40., 0., rgba(0x00000099).into()),
            shadow(0., 0., 0., 1., hex(WHITE).opacity(0.1)),
        ]
    } else {
        vec![shadow(0., 4., 12., 0., rgba(0x00000066).into())]
    };

    div()
        .relative()
        .rounded(theme.rounded_xl())
        .border_1()
        .border_color(border)
        .bg(theme.surface)
        .p_5()
        // `overflow-hidden` would let taffy size the grid's row to the padding only (its minimum for a clipped item);
        // nothing in a card reaches past it, so it only needs the minimum width of 0 that it gives in a browser.
        .min_w_0()
        .flex()
        .flex_col()
        .justify_between()
        .opacity(look.opacity.clamp(0., 1.))
        .shadow(shadows)
        .child(
            div().child(header).children(metric).child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(theme.border)
                    .child((item.content)(window, cx)),
            ),
        )
        .child(quick)
        .into_any_element()
}
