//! EasyUI's Peek Card (<https://easyui.site/components/peek-card>): a card of details (a payment, its customer and
//! its figures) that shows above or below its trigger a moment after the pointer comes over it.
//!
//! The card shows [`PeekCard::delay`] after the pointer comes over the trigger or the card, and hides when it leaves
//! them; a click on the trigger shows or hides it, and a click elsewhere hides it. It is drawn over the rest of the
//! window.
//!
//! # EasyUI との違い
//!
//! - The card's `scale` (0.96) is not drawn: GPUI cannot scale a `div` and its text. It still fades and moves 6px in
//!   (4px out).
//! - The card is drawn over the window (`deferred`), which puts its copy button at the end of GPUI's tab order: Tab
//!   on the trigger moves to it, and on from it to what follows the trigger, as in EasyUI's DOM. Shift+Tab from what
//!   follows the trigger moves to the trigger, where a browser moves to the copy button.
//! - `actions` and the customer's `avatar` are taken but not drawn, as in EasyUI.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnimationExt, AnyElement, App, Bounds, BoxShadow, ClipboardItem, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    IntoElement, ParentElement, Pixels, Refineable, RenderOnce, SharedString, StyleRefinement, Styled, Task, Window,
    canvas, deferred, div, point, prelude::*, px, relative, rgb, rgba,
};

use crate::focus::is_focus_visible;
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Transition, Tween};
use crate::overlay::{Ring, child_id, focus_rings, popover_tab, pulse, tab_stop};
use crate::tailwind::TailwindText;
use crate::tailwind::{EMERALD_400, WHITE};
use crate::theme::{ActiveTheme, Theme};

/// The customer of a [`PeekCardData`].
#[derive(Clone, Debug, PartialEq)]
pub struct PeekCustomer {
    /// Their name; its first two letters are their avatar.
    pub name: SharedString,
    /// Their email, which the card's copy button copies.
    pub email: SharedString,
    /// An image of them (not drawn, as in EasyUI).
    pub avatar: Option<SharedString>,
}

/// What a [`PeekAction`] does.
pub type PeekActionHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// An action of a [`PeekCardData`] (not drawn, as in EasyUI).
#[derive(Clone)]
pub struct PeekAction {
    /// Its label.
    pub label: SharedString,
    /// What it does.
    pub on_click: Option<PeekActionHandler>,
}

/// What a [`PeekCard`] shows.
#[derive(Clone)]
pub struct PeekCardData {
    /// The heading.
    pub title: SharedString,
    /// The smaller text under it.
    pub subtitle: Option<SharedString>,
    /// The amount at the heading's right.
    pub amount: Option<SharedString>,
    /// The status at the bottom right ("Active" when none).
    pub status: Option<SharedString>,
    /// Who it is about.
    pub customer: Option<PeekCustomer>,
    /// When it happened, at the bottom; without it there is no bottom row.
    pub timestamp: Option<SharedString>,
    /// Labels and values, one to a row.
    pub metadata: Vec<(SharedString, SharedString)>,
    /// Actions (not drawn, as in EasyUI).
    pub actions: Vec<PeekAction>,
}

impl Default for PeekCardData {
    /// EasyUI's sample payment.
    fn default() -> Self {
        Self {
            title: "Payment #3948".into(),
            subtitle: Some("Stripe Direct Charge".into()),
            amount: Some("$249.00".into()),
            status: Some("Succeeded".into()),
            customer: Some(PeekCustomer {
                name: "Alexander Wright".into(),
                email: "alex.w@acme-corp.com".into(),
                avatar: None,
            }),
            timestamp: Some("Oct 24, 2026 at 2:15 PM".into()),
            metadata: vec![
                ("Method".into(), "Mastercard •••• 4242".into()),
                ("Fee".into(), "$7.52 (3%)".into()),
                ("Risk Score".into(), "Normal (08)".into()),
            ],
            actions: Vec::new(),
        }
    }
}

/// Where a [`PeekCard`] shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeekPlacement {
    /// Above the trigger.
    Top,
    /// Below the trigger.
    Bottom,
    /// Above, unless there is less than 220px above it and more below.
    #[default]
    Auto,
}

type ContentBuilder = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement + 'static>;

/// A card of details over its trigger. See the [module](self).
///
/// ```no_run
/// use egpui::PeekCard;
/// use gpui::{div, prelude::*};
/// # fn view() -> impl gpui::IntoElement {
/// PeekCard::new("payment").child(div().child("Payment #3948"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct PeekCard {
    id: ElementId,
    children: Vec<AnyElement>,
    data: PeekCardData,
    render_content: Option<ContentBuilder>,
    delay: Duration,
    placement: PeekPlacement,
    is_loading: bool,
    style: StyleRefinement,
}

impl PeekCard {
    /// A peek card of EasyUI's sample payment. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            data: PeekCardData::default(),
            render_content: None,
            delay: Duration::from_millis(200),
            placement: PeekPlacement::default(),
            is_loading: false,
            style: StyleRefinement::default(),
        }
    }

    /// What the card shows.
    pub fn data(mut self, data: PeekCardData) -> Self {
        self.data = data;
        self
    }

    /// Draws the card's content with `render`, in place of the data.
    pub fn render_content<E: IntoElement>(mut self, render: impl FnOnce(&mut Window, &mut App) -> E + 'static) -> Self {
        self.render_content = Some(Box::new(move |window, cx| render(window, cx).into_any_element()));
        self
    }

    /// How long the pointer is over the trigger before the card shows (200ms).
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Where the card shows.
    pub fn placement(mut self, placement: PeekPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Shows pulsing gray bars in place of the content.
    pub fn is_loading(mut self, loading: bool) -> Self {
        self.is_loading = loading;
        self
    }
}

/// The trigger's styles (`className`).
impl Styled for PeekCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for PeekCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

#[derive(Default)]
struct PeekState {
    open: bool,
    below: bool,
    pending: Option<Task<()>>,
    copied: Option<Task<()>>,
    bounds: Bounds<Pixels>,
    /// Whether the focus was on the trigger or inside it (the card is inside it in EasyUI's DOM) when last drawn.
    focus_within: bool,
}

impl PeekState {
    fn place(&mut self, placement: PeekPlacement, window_height: Pixels) {
        let above = self.bounds.top();
        let below = window_height - self.bounds.bottom();
        self.below = match placement {
            PeekPlacement::Top => false,
            PeekPlacement::Bottom => true,
            PeekPlacement::Auto => above < px(220.) && below > above,
        };
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// Shows the card after `delay`, placed by where the trigger is then.
fn open_after(state: &Entity<PeekState>, delay: Duration, placement: PeekPlacement, window: &mut Window, cx: &mut App) {
    let target = state.clone();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        cx.update(|window, cx| {
            let height = window.viewport_size().height;
            target.update(cx, |state, cx| {
                state.place(placement, height);
                state.open = true;
                cx.notify();
            })
        })
        .ok();
    });
    state.update(cx, |state, _| state.pending = Some(task));
}

fn hover_handler(
    state: &Entity<PeekState>,
    delay: Duration,
    placement: PeekPlacement,
) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |hovered, window, cx| {
        if *hovered {
            open_after(&state, delay, placement, window, cx);
        } else {
            state.update(cx, |state, cx| {
                state.pending = None;
                state.open = false;
                cx.notify();
            });
        }
    }
}

impl RenderOnce for PeekCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let state = window.use_keyed_state(child_id(&id, "state"), cx, |_, _| PeekState::default());
        // `tabIndex={0}`, and `onFocus` and `onBlur`, which bubble: the card opens when the focus comes to the trigger
        // or into the card, and closes when it leaves them.
        let focus = tab_stop(window, cx, child_id(&id, "focus"));
        let focus_within = focus.contains_focused(window, cx);
        if focus_within != state.read(cx).focus_within {
            let height = window.viewport_size().height;
            state.update(cx, |state, _| {
                state.focus_within = focus_within;
                state.pending = None;
                if focus_within {
                    state.place(self.placement, height);
                }
                state.open = focus_within;
            });
        }
        let custom_content = self.render_content.is_some();
        let copy_focus = tab_stop(window, cx, child_id(&id, "copy-focus"));
        let copy_visible = is_focus_visible(&copy_focus, window, cx);
        let (open, below, copied) = {
            let state = state.read(cx);
            (state.open, state.below, state.copied.is_some())
        };
        let theme = cx.theme().clone();
        let delay = self.delay;
        let placement = self.placement;

        // In with `springSnappy`, out with a 0.12s tween.
        let transition: Transition = if open {
            Spring::SNAPPY.into()
        } else {
            Tween::ease_in_out(0.12).into()
        };
        let card = motion::presence(window, cx, child_id(&id, "presence"), open, transition).map(|shown| {
            let travel = (1. - shown) * if open { 6. } else { 4. };
            let y = if below { -travel } else { travel };
            let width = if window.viewport_size().width >= px(640.) {
                px(320.)
            } else {
                px(288.)
            };
            let content = match self.render_content {
                Some(render) => render(window, cx),
                None if self.is_loading => skeleton(&id, &theme).into_any_element(),
                None => {
                    details(&id, &self.data, &state, copied, (&copy_focus, copy_visible), &theme).into_any_element()
                }
            };
            let outside = {
                let state = state.clone();
                move |event: &gpui::MouseDownEvent, _: &mut Window, cx: &mut App| {
                    if !state.read(cx).bounds.contains(&event.position) {
                        state.update(cx, |state, cx| {
                            state.pending = None;
                            state.open = false;
                            cx.notify();
                        });
                    }
                }
            };
            let card = div()
                .id(child_id(&id, "card"))
                .occlude()
                .relative()
                .top(px(y))
                .opacity(shown.clamp(0., 1.))
                .flex_none()
                .w(width)
                .rounded(theme.rounded_xl())
                .border_1()
                .border_color(theme.border)
                .bg(theme.surface)
                .p_4()
                .text_color(theme.text_primary)
                .font_family(theme.font_sans.clone())
                .shadow(vec![BoxShadow {
                    color: rgba(0x00000099).into(),
                    offset: point(px(0.), px(16.)),
                    blur_radius: px(40.),
                    spread_radius: px(0.),
                }])
                .cursor_default()
                .on_hover(hover_handler(&state, delay, placement))
                .when(open, |card| card.on_mouse_down_out(outside))
                .child(content);
            // `left-1/2 -translate-x-1/2`, and `bottom-full mb-2` or `top-full mt-2`.
            let edge = div().absolute().left_0().right_0().flex().justify_center();
            let edge = if below {
                edge.top_full().items_start().child(card.mt_2())
            } else {
                edge.bottom_full().items_end().child(card.mb_2())
            };
            deferred(edge).with_priority(1)
        });

        let measure = {
            let state = state.clone();
            canvas(
                move |bounds, _, cx| state.update(cx, |state, _| state.bounds = bounds),
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        };

        let toggle = {
            let state = state.clone();
            move |event: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                // A `div` with `tabIndex` is not clicked by Enter or Space, as a button is.
                if event.is_keyboard() {
                    return;
                }
                let height = window.viewport_size().height;
                state.update(cx, |state, cx| {
                    state.place(placement, height);
                    state.pending = None;
                    state.open = !state.open;
                    cx.notify();
                });
            }
        };

        // The copy button follows the trigger in EasyUI's DOM.
        let shows_copy = card.is_some() && !custom_content && !self.is_loading && self.data.customer.is_some();
        let stops = if shows_copy { vec![copy_focus] } else { Vec::new() };
        let focus_visible = is_focus_visible(&focus, window, cx);
        let mut trigger = div()
            .id(id)
            .track_focus(&focus)
            .on_key_down({
                let focus = focus.clone();
                move |event, window, cx| {
                    popover_tab(event, &focus, &stops, window, cx);
                }
            })
            .relative()
            .flex()
            .items_center()
            .cursor_pointer()
            .rounded(theme.rounded())
            .font_family(theme.font_sans.clone())
            .on_hover(hover_handler(&state, delay, placement))
            .on_click(toggle);
        trigger.style().refine(&self.style);
        trigger
            .child(measure)
            .children(self.children)
            // `focus-ring rounded`
            .children(focus_rings(
                focus_visible,
                theme.rounded(),
                0.,
                &[Ring::focus_ring(&theme)],
            ))
            .children(card)
    }
}

/// `animate-pulse` gray bars.
fn skeleton(id: &ElementId, theme: &Theme) -> impl IntoElement {
    let bar = |height: f32| div().h(px(height)).rounded(theme.rounded()).bg(theme.surface_raised);
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(bar(16.).w(relative(2. / 3.)))
        .child(bar(40.))
        .child(bar(16.).w(relative(0.5)))
        .with_animation(
            child_id(id, "pulse"),
            gpui::Animation::new(Duration::from_secs(2)).repeat(),
            |bars, t| bars.opacity(pulse(t)),
        )
}

fn details(
    id: &ElementId,
    data: &PeekCardData,
    state: &Entity<PeekState>,
    copied: bool,
    (copy_focus, copy_visible): (&FocusHandle, bool),
    theme: &Theme,
) -> impl IntoElement {
    let header = div()
        .flex()
        .items_start()
        .justify_between()
        .gap_2()
        .border_b_1()
        .border_color(theme.border)
        .pb_2p5()
        .child(
            div()
                .child(
                    div()
                        .tw_text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(data.title.clone()),
                )
                .children(
                    data.subtitle
                        .clone()
                        .map(|subtitle| div().text_size(px(11.)).text_color(theme.text_subtle).child(subtitle)),
                ),
        )
        .children(data.amount.clone().map(|amount| {
            div()
                .font_family(theme.font_mono.clone())
                .tw_text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .bg(theme.surface_raised)
                .px_2()
                .py_0p5()
                .rounded(theme.rounded())
                .border_1()
                .border_color(theme.border)
                .child(amount)
        }));

    let customer = data.customer.clone().map(|customer| {
        let initials: String = customer.name.chars().take(2).collect::<String>().to_uppercase();
        let group = "peek-card-copy";
        let email = customer.email.clone();
        let state = state.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .p_2()
            .rounded(theme.rounded_lg())
            .bg(theme.surface_raised)
            .border_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(
                        div()
                            .size_6()
                            .flex_none()
                            .rounded_full()
                            .bg(theme.surface)
                            .border_1()
                            .border_color(theme.border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(10.))
                            .text_color(theme.text_primary)
                            .child(initials),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_primary)
                                    .truncate()
                                    .child(customer.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme.text_subtle)
                                    .truncate()
                                    .child(customer.email.clone()),
                            ),
                    ),
            )
            .child(
                div()
                    .id(child_id(id, "copy"))
                    .track_focus(copy_focus)
                    .group(group)
                    .flex_none()
                    .p_1()
                    .rounded(theme.rounded())
                    .cursor_pointer()
                    .hover(|style| style.bg(theme.surface))
                    .on_click(move |_, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(email.to_string()));
                        // "Copied" for 2 seconds.
                        let target = state.clone();
                        let task = window.spawn(cx, async move |cx| {
                            cx.background_executor().timer(Duration::from_secs(2)).await;
                            target
                                .update(cx, |state, cx| {
                                    state.copied = None;
                                    cx.notify();
                                })
                                .ok();
                        });
                        state.update(cx, |state, cx| {
                            state.copied = Some(task);
                            cx.notify();
                        });
                    })
                    .child(if copied {
                        Icon::new(IconName::Check)
                            .size(px(12.))
                            .color(hex(EMERALD_400))
                            .into_any_element()
                    } else {
                        Icon::new(IconName::Copy)
                            .size(px(12.))
                            .color(theme.text_subtle)
                            .group_hover_color(group, hex(WHITE))
                            .into_any_element()
                    })
                    .children(focus_rings(copy_visible, theme.rounded(), 0., &[Ring::page(theme)])),
            )
    });

    let metadata = (!data.metadata.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .text_size(px(11.))
            .children(data.metadata.iter().map(|(label, value)| {
                div()
                    .flex()
                    .justify_between()
                    .text_color(theme.text_secondary)
                    .child(label.clone())
                    .child(
                        div()
                            .font_family(theme.font_mono.clone())
                            .text_color(theme.text_primary)
                            .child(value.clone()),
                    )
            }))
    });

    let footer = data.timestamp.clone().map(|timestamp| {
        div()
            .pt_2()
            .border_t_1()
            .border_color(theme.border)
            .flex()
            .justify_between()
            .items_center()
            .text_size(px(10.))
            .text_color(theme.text_subtle)
            .font_family(theme.font_mono.clone())
            .child(timestamp)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_color(hex(EMERALD_400))
                    .child(div().size_1p5().rounded_full().bg(hex(EMERALD_400)))
                    .child(data.status.clone().unwrap_or_else(|| "Active".into())),
            )
    });

    div()
        .flex()
        .flex_col()
        .gap_3()
        .tw_text_xs()
        .child(header)
        .children(customer)
        .children(metadata)
        .children(footer)
}
