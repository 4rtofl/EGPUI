// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Drag to Confirm (<https://easyui.site/components/drag-to-confirm>).
//!
//! ## Differences from EasyUI
//!
//! - It is an `Entity` ([`Render`]), so that the handle can take the focus and confirm with Enter, Space and →. It is
//!   made with `cx.new(|cx| DragToConfirm::new(cx).label(…))`.
//! - `icon` and `confirmedIcon` (ReactNode in EasyUI) take an [`IconName`].
//! - There is no vibration on confirming (`haptic`, `navigator.vibrate`), since GPUI has none.
//! - The handle's 1.04 scale of `whileDrag` and 0.96 scale of `whileTap`, and the confirmed label's entrance from 0.94,
//!   are shown with the handle's background and border and the label's opacity; the sizes of the icon and the text do
//!   not change (the confirmed icon enters from 0 with `Icon::scale`).
//! - The shadow inside the track (`shadow-[inset_…]`) is not drawn.
//! - The hidden button for screen readers (`sr-only`) is an invisible 1px element that Tab stops at after the handle,
//!   and that confirms with Enter and Space. When the hidden button has the focus and becomes disabled on confirming,
//!   the browser drops the focus. Here it keeps the focus and no longer takes keys, and the next Tab moves on to what
//!   follows it, as in the browser.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, Bounds, Context, ElementId, FocusHandle, Focusable, FontWeight, Hsla, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, Render, SharedString, Styled, Task, Window, div, prelude::*, px, radians, relative, rgb,
};

use crate::focus;
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::Tween;
use crate::motion::{self, Spring, Transition};
use crate::pointer::{self, Pointer};
use crate::pressable::{self, child_id};
use crate::tailwind::*;
use crate::text::TrackedText;
use crate::theme::{ActiveTheme, shadow};

/// Tailwind's `tracking-tight`, in em.
const TRACKING_TIGHT: f32 = -0.025;

/// What a [`DragToConfirm`] confirms: it picks the icon, and the tone when no [`DragConfirmVariant`] is given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DragConfirmActionType {
    /// A trash can, red.
    Delete,
    /// A box, neutral.
    Archive,
    /// A chevron, neutral (green once confirmed).
    #[default]
    Confirm,
    /// An arrow, blue.
    Submit,
    /// A lock that opens when confirmed, amber.
    Unlock,
    /// A chevron, neutral.
    Continue,
}

/// The colors of a [`DragToConfirm`], in place of the one its [`DragConfirmActionType`] picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DragConfirmVariant {
    /// Neutral, green once confirmed.
    Default,
    /// Red.
    Danger,
    /// Amber.
    Warning,
    /// Blue.
    Info,
    /// Neutral, green once confirmed (EasyUI draws it as `Default`).
    Success,
}

/// The size of a [`DragToConfirm`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DragConfirmSize {
    /// A 40px track.
    Sm,
    /// A 48px track.
    #[default]
    Md,
    /// A 56px track.
    Lg,
}

type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A track with a handle that confirms an action when dragged to the end, and springs back otherwise.
///
/// ```no_run
/// use egpui::{DragConfirmActionType, DragToConfirm};
/// # fn view(cx: &mut gpui::App) -> gpui::Entity<DragToConfirm> {
/// use gpui::AppContext as _;
/// cx.new(|cx| {
///     DragToConfirm::new(cx)
///         .action_type(DragConfirmActionType::Delete)
///         .label("Slide to delete database →")
///         .on_confirm(|_, _| println!("deleted"))
/// })
/// # }
/// ```
pub struct DragToConfirm {
    /// The handle's focus (`tabIndex={disabled ? -1 : 0}`), and the hidden button's after it.
    focus_handle: FocusHandle,
    hidden_focus: FocusHandle,
    label: SharedString,
    confirmed_label: SharedString,
    action_type: DragConfirmActionType,
    variant: Option<DragConfirmVariant>,
    size: DragConfirmSize,
    icon: Option<IconName>,
    confirmed_icon: Option<IconName>,
    controlled: Option<bool>,
    on_confirm: Option<Handler>,
    on_reset: Option<Handler>,
    auto_reset_delay: u64,
    disabled: bool,

    confirmed: bool,
    /// The controlled value the handle last moved for.
    seen_controlled: Option<bool>,
    track: Bounds<Pixels>,
    drag: Option<Drag>,
    /// Where the handle heads when not dragged, and the motion that takes it there: a new `motion` for each, so it
    /// starts from where the handle is.
    rest: Rest,
    /// Where the handle was drawn last, to start the next motion from.
    shown_x: f32,
    /// Counts the confirmations, so each one's label and icon enter afresh.
    confirmations: usize,
    reset_timer: Option<Task<()>>,
}

#[derive(Clone, Copy)]
struct Drag {
    /// The pointer's x and the handle's x when the drag started.
    from_pointer: f32,
    from_x: f32,
    x: f32,
    /// Whether the pointer has moved since it went down (framer-motion's `whileDrag` replaces `whileTap`).
    moved: bool,
}

#[derive(Clone, Copy)]
struct Rest {
    motion: usize,
    from: f32,
    to_end: bool,
    transition: Transition,
}

impl DragToConfirm {
    /// A medium "Slide to confirm" track that resets 2.5 seconds after confirming.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            hidden_focus: cx.focus_handle(),
            label: "Slide to confirm".into(),
            confirmed_label: "Confirmed ✓".into(),
            action_type: DragConfirmActionType::default(),
            variant: None,
            size: DragConfirmSize::default(),
            icon: None,
            confirmed_icon: None,
            controlled: None,
            on_confirm: None,
            on_reset: None,
            auto_reset_delay: 2500,
            disabled: false,
            confirmed: false,
            seen_controlled: None,
            track: Bounds::default(),
            drag: None,
            rest: Rest {
                motion: 0,
                from: 0.,
                to_end: false,
                transition: Spring::RESPONSIVE.into(),
            },
            shown_x: 0.,
            confirmations: 0,
            reset_timer: None,
        }
    }

    /// The text along the track.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The text once confirmed.
    pub fn confirmed_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirmed_label = label.into();
        self
    }

    /// What the track confirms.
    pub fn action_type(mut self, action_type: DragConfirmActionType) -> Self {
        self.action_type = action_type;
        self
    }

    /// The colors, in place of the action's.
    pub fn variant(mut self, variant: DragConfirmVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// The size of the track.
    pub fn size(mut self, size: DragConfirmSize) -> Self {
        self.size = size;
        self
    }

    /// The handle's icon before confirming, in place of the action's.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The handle's icon once confirmed, in place of a check.
    pub fn confirmed_icon(mut self, icon: IconName) -> Self {
        self.confirmed_icon = Some(icon);
        self
    }

    /// Makes the parent hold whether it is confirmed (EasyUI's `isConfirmed`); see
    /// [`DragToConfirm::set_confirmed`].
    pub fn is_confirmed(mut self, confirmed: bool) -> Self {
        self.controlled = Some(confirmed);
        self
    }

    /// Changes the confirmed state the parent holds; the handle moves to match it.
    pub fn set_confirmed(&mut self, confirmed: bool, cx: &mut Context<Self>) {
        self.controlled = Some(confirmed);
        cx.notify();
    }

    /// Runs `handler` when the handle reaches the end.
    pub fn on_confirm(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when the track resets after confirming.
    pub fn on_reset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }

    /// Milliseconds after confirming until the track resets; 0 keeps it confirmed.
    pub fn auto_reset_delay(mut self, milliseconds: u64) -> Self {
        self.auto_reset_delay = milliseconds;
        self
    }

    /// Dims the track and stops the handle from moving.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the action is confirmed.
    pub fn confirmed(&self) -> bool {
        self.controlled.unwrap_or(self.confirmed)
    }

    fn sizes(&self) -> Sizes {
        match self.size {
            DragConfirmSize::Sm => Sizes {
                track: 40.,
                padding: 4.,
                thumb: 32.,
                offset: 40.,
                icon: 14.,
            },
            DragConfirmSize::Md => Sizes {
                track: 48.,
                padding: 4.,
                thumb: 40.,
                offset: 48.,
                icon: 16.,
            },
            DragConfirmSize::Lg => Sizes {
                track: 56.,
                padding: 6.,
                thumb: 44.,
                offset: 56.,
                icon: 18.,
            },
        }
    }

    fn drag_max(&self) -> f32 {
        (f32::from(self.track.size.width) - self.sizes().offset).max(40.)
    }

    /// Sends the handle to the end (`to_end`) or the start with `transition`, from where it is.
    fn move_handle(&mut self, to_end: bool, transition: impl Into<Transition>) {
        self.rest = Rest {
            motion: self.rest.motion + 1,
            from: self.shown_x,
            to_end,
            transition: transition.into(),
        };
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.move_handle(true, Spring::SNAPPY);
        if self.controlled.is_none() {
            self.confirmed = true;
        }
        self.confirmations += 1;
        if let Some(on_confirm) = self.on_confirm.clone() {
            on_confirm(window, cx);
        }
        if self.auto_reset_delay > 0 {
            let delay = Duration::from_millis(self.auto_reset_delay);
            self.reset_timer = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(delay).await;
                this.update_in(cx, |this, window, cx| {
                    if this.controlled.is_none() {
                        this.confirmed = false;
                    }
                    this.move_handle(false, Spring::RESPONSIVE);
                    if let Some(on_reset) = this.on_reset.clone() {
                        on_reset(window, cx);
                    }
                    cx.notify();
                })
                .ok();
            }));
        }
        cx.notify();
    }

    fn drag_to(&mut self, pointer_x: f32, cx: &mut Context<Self>) {
        let max = self.drag_max();
        if let Some(drag) = &mut self.drag {
            drag.x = elastic(drag.from_x + (pointer_x - drag.from_pointer), max);
            drag.moved |= (pointer_x - drag.from_pointer).abs() > 0.;
            cx.notify();
        }
    }

    fn end_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        self.shown_x = drag.x;
        if drag.x >= self.drag_max() * 0.85 && !self.confirmed() {
            self.confirm(window, cx);
        } else {
            self.move_handle(false, Spring::RESPONSIVE);
        }
        cx.notify();
    }

    /// The handle's `onKeyDown`, which calls `handleKeyboardConfirm` (it does nothing once confirmed).
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if focus::modified_move(&event.keystroke) {
            return;
        }
        if matches!(event.keystroke.key.as_str(), "enter" | "space" | "right") {
            cx.stop_propagation();
            if !self.disabled && !self.confirmed() {
                self.confirm(window, cx);
            }
        }
    }
}

impl Focusable for DragToConfirm {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// framer-motion's `dragElastic: 0.06`: past either end of `0..=max`, the handle follows 6% of the way.
fn elastic(wanted: f32, max: f32) -> f32 {
    if wanted < 0. {
        wanted * 0.06
    } else if wanted > max {
        max + (wanted - max) * 0.06
    } else {
        wanted
    }
}

struct Sizes {
    track: f32,
    padding: f32,
    thumb: f32,
    offset: f32,
    icon: f32,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors of a tone, in the dark or the light theme.
struct Tone {
    fill: Hsla,
    fill_edge: Hsla,
    confirmed_track: Hsla,
    confirmed_border: Hsla,
    confirmed_handle: Hsla,
    confirmed_handle_text: Hsla,
    confirmed_text: Hsla,
    icon: Hsla,
}

impl Tone {
    fn of(variant: DragConfirmVariant, dark: bool) -> Self {
        // (color, the confirmed handle's color in the dark and the light theme, its text, the confirmed text's and
        // the icon's in each theme)
        let tinted = |color: u32, handle: (u32, u32), handle_text: Hsla, text: (u32, u32), icon: (u32, u32)| Tone {
            fill: hsla(color).opacity(if dark { 0.15 } else { 0.1 }),
            fill_edge: hsla(color).opacity(0.25),
            confirmed_track: hsla(color).opacity(if dark { 0.15 } else { 0.08 }),
            confirmed_border: hsla(color).opacity(if dark { 0.3 } else { 0.35 }),
            confirmed_handle: hsla(if dark { handle.0 } else { handle.1 }),
            confirmed_handle_text: handle_text,
            confirmed_text: hsla(if dark { text.0 } else { text.1 }),
            icon: hsla(if dark { icon.0 } else { icon.1 }),
        };
        match variant {
            DragConfirmVariant::Danger => tinted(
                ROSE_500,
                (ROSE_500, ROSE_600),
                hsla(WHITE),
                (ROSE_400, ROSE_600),
                (ROSE_400, ROSE_500),
            ),
            DragConfirmVariant::Warning => tinted(
                AMBER_500,
                (AMBER_400, AMBER_500),
                hsla(NEUTRAL_950),
                (AMBER_400, AMBER_600),
                (AMBER_400, AMBER_500),
            ),
            DragConfirmVariant::Info => tinted(
                BLUE_500,
                (BLUE_500, BLUE_600),
                hsla(WHITE),
                (BLUE_400, BLUE_600),
                (BLUE_400, BLUE_500),
            ),
            DragConfirmVariant::Default | DragConfirmVariant::Success => Tone {
                fill: if dark {
                    hsla(WHITE).opacity(0.07)
                } else {
                    hsla(NEUTRAL_200).opacity(0.7)
                },
                fill_edge: if dark {
                    hsla(WHITE).opacity(0.1)
                } else {
                    hsla(NEUTRAL_300).opacity(0.5)
                },
                confirmed_track: hsla(EMERALD_500).opacity(if dark { 0.15 } else { 0.08 }),
                confirmed_border: hsla(EMERALD_500).opacity(if dark { 0.3 } else { 0.35 }),
                confirmed_handle: hsla(if dark { EMERALD_500 } else { EMERALD_600 }),
                confirmed_handle_text: hsla(if dark { NEUTRAL_950 } else { WHITE }),
                confirmed_text: hsla(if dark { EMERALD_400 } else { EMERALD_600 }),
                icon: hsla(if dark { NEUTRAL_200 } else { NEUTRAL_700 }),
            },
        }
    }
}

impl Render for DragToConfirm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id: ElementId = ("drag-to-confirm", cx.entity_id()).into();
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let sizes = self.sizes();
        let max = self.drag_max();

        // The parent changed whether it is confirmed: move the handle to match.
        if self.controlled != self.seen_controlled {
            if let Some(confirmed) = self.controlled
                && self.seen_controlled.is_some()
            {
                if confirmed {
                    self.move_handle(true, Spring::SNAPPY);
                    self.confirmations += 1;
                } else {
                    self.move_handle(false, Spring::RESPONSIVE);
                }
            }
            self.seen_controlled = self.controlled;
        }
        let confirmed = self.confirmed();

        let x = match self.drag {
            Some(drag) => drag.x,
            None => {
                let rest = self.rest;
                let progress = motion::animate_from(
                    window,
                    cx,
                    ElementId::NamedChild(Arc::new(child_id(&id, "handle")), rest.motion.to_string().into()),
                    0.,
                    1.,
                    rest.transition,
                );
                motion::lerp(rest.from, if rest.to_end { max } else { 0. }, progress)
            }
        };
        self.shown_x = x;

        let tone = Tone::of(
            self.variant.unwrap_or(match self.action_type {
                DragConfirmActionType::Delete => DragConfirmVariant::Danger,
                DragConfirmActionType::Unlock => DragConfirmVariant::Warning,
                DragConfirmActionType::Submit => DragConfirmVariant::Info,
                _ => DragConfirmVariant::Default,
            }),
            dark,
        );

        let handle_key = child_id(&id, "thumb");
        let pointer = Pointer::of(window, cx, &handle_key);
        let now = pointer.clone();
        let enabled = !self.disabled && !confirmed;
        // `focus-visible:ring-2 focus-visible:ring-neutral-400 dark:focus-visible:ring-neutral-500` (its
        // `focus-visible:outline-none` takes the page's outline away), moved by `transition-[…,box-shadow]`.
        let focus_visible = !self.disabled && focus::is_focus_visible(&self.focus_handle, window, cx);
        let ring = pressable::css_ring(
            window,
            cx,
            child_id(&handle_key, "ring"),
            focus_visible,
            px(sizes.thumb / 2.),
            2.,
            hsla(if dark { NEUTRAL_500 } else { NEUTRAL_400 }),
            Some(Tween::TAILWIND),
        );
        let thumb_scale = motion::animate(
            window,
            cx,
            child_id(&handle_key, "scale"),
            match self.drag {
                Some(drag) if drag.moved => 1.04,
                Some(_) => 0.96,
                None if now.pressed && enabled => 0.96,
                None => 1.,
            },
            Spring::SNAPPY,
        );
        let colors = Tween::tailwind(0.2);
        let confirmed_progress = motion::animate(
            window,
            cx,
            child_id(&id, "confirmed"),
            if confirmed { 1. } else { 0. },
            colors,
        );
        let hover = motion::animate(
            window,
            cx,
            child_id(&handle_key, "hover"),
            if now.hovered && !confirmed { 1. } else { 0. },
            colors,
        );
        // The confirmed label and icon enter each time it is confirmed.
        let enter = motion::animate_from(
            window,
            cx,
            ElementId::NamedChild(Arc::new(child_id(&id, "enter")), self.confirmations.to_string().into()),
            0.,
            1.,
            Spring::SNAPPY,
        );

        let mix = |a: Hsla, b: Hsla| motion::mix_css(a, b, confirmed_progress);
        let (rest_track, rest_border) = if dark {
            (hsla(0x121214), hsla(0x232327))
        } else {
            (hsla(NEUTRAL_100).opacity(0.9), hsla(NEUTRAL_200).opacity(0.9))
        };
        let (rest_handle, rest_handle_border, rest_handle_hover, rest_handle_text) = if dark {
            (hsla(0x1c1c20), hsla(0x2c2c32), hsla(0x3a3a42), hsla(NEUTRAL_200))
        } else {
            (
                hsla(WHITE),
                hsla(NEUTRAL_200).opacity(0.9),
                hsla(NEUTRAL_300),
                hsla(NEUTRAL_800),
            )
        };
        let handle_bg = mix(rest_handle, tone.confirmed_handle);
        let handle_border = mix(
            motion::mix_css(rest_handle_border, rest_handle_hover, hover),
            tone.confirmed_handle,
        );
        let handle_text = if confirmed {
            tone.confirmed_handle_text
        } else {
            rest_handle_text
        };

        let fill_width = if confirmed {
            relative(1.)
        } else {
            gpui::DefiniteLength::from(px((x + sizes.thumb + 4.).min(max + sizes.thumb + 4.)))
        };
        let label_fade = (x / (max * 0.55)).clamp(0., 1.);
        let text_size = match self.size {
            DragConfirmSize::Sm => px(11.),
            DragConfirmSize::Md => px(12.),
            DragConfirmSize::Lg => px(14.),
        };

        let icon_size = px(sizes.icon);
        let icon = if confirmed {
            Icon::new(self.confirmed_icon.unwrap_or(IconName::Check))
                .size(icon_size)
                .color(handle_text)
                .stroke_width(2.5)
                .scale(enter)
                .rotate(radians(motion::lerp(-20., 0., enter).to_radians()))
        } else {
            let (name, color) = match (self.icon, self.action_type) {
                (Some(icon), _) => (icon, handle_text),
                (None, DragConfirmActionType::Delete) => (IconName::Trash2, tone.icon),
                (None, DragConfirmActionType::Unlock) => (IconName::Lock, tone.icon),
                (None, DragConfirmActionType::Archive) => (IconName::Archive, tone.icon),
                (None, DragConfirmActionType::Submit) => (IconName::ArrowRight, tone.icon),
                (None, _) => (IconName::ChevronRight, tone.icon),
            };
            Icon::new(name).size(icon_size).color(color)
        };

        let this = cx.entity().downgrade();
        let measure_track = layout::on_bounds(move |bounds, _, cx| {
            this.update(cx, |this, _| this.track = bounds).ok();
        });

        let thumb = div()
            .id(handle_key)
            .relative()
            .left(px(x))
            .flex_none()
            .size(px(sizes.thumb))
            .flex()
            .items_center()
            .justify_center()
            .when(self.disabled, |thumb| thumb.opacity(0.5))
            .child(
                pressable::scaled(thumb_scale)
                    .rounded_full()
                    .bg(handle_bg)
                    .border_1()
                    .border_color(handle_border)
                    .shadow(if confirmed {
                        ShadowSize::Xs.shadows()
                    } else if dark {
                        vec![shadow(0., 2., 8., 0., hsla(0x000000).opacity(0.4))]
                    } else {
                        vec![
                            shadow(0., 1., 3., 0., hsla(0x000000).opacity(0.06)),
                            shadow(0., 1., 2., 0., hsla(0x000000).opacity(0.04)),
                        ]
                    })
                    .children(ring.map(|ring| pressable::border_box(1.).child(ring))),
            )
            .child(div().relative().child(icon));
        let thumb = thumb
            .track_focus(&self.focus_handle.clone().tab_stop(!self.disabled))
            .on_key_down(cx.listener(Self::key_down));
        let thumb = pointer.track(thumb).when(enabled, |thumb| {
            thumb.cursor_grab().on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.reset_timer = None;
                    let x = this.shown_x;
                    this.drag = Some(Drag {
                        from_pointer: event.position.x.into(),
                        from_x: x,
                        x,
                        moved: false,
                    });
                    cx.notify();
                }),
            )
        });

        let dragging = self.drag.is_some().then(|| {
            let (on_move, on_up) = (cx.entity().downgrade(), cx.entity().downgrade());
            pointer::follow(
                move |event, _, cx| {
                    on_move
                        .update(cx, |this, cx| this.drag_to(event.position.x.into(), cx))
                        .ok();
                },
                move |_, window, cx| {
                    on_up.update(cx, |this, cx| this.end_drag(window, cx)).ok();
                },
            )
        });

        // The `sr-only` `<button>`, disabled once confirmed. A browser takes the focus away from it then; here it
        // keeps the focus (so that Tab goes on from it) and takes no keys.
        let hidden = div()
            .id(child_id(&id, "hidden"))
            .absolute()
            .size(px(1.))
            .overflow_hidden()
            .track_focus(&self.hidden_focus.clone().tab_stop(enabled))
            .on_click(cx.listener(|this, _, window, cx| {
                if !this.disabled && !this.confirmed() {
                    this.confirm(window, cx);
                }
            }));

        let confirmed_label = confirmed.then(|| {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .text_size(text_size)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tone.confirmed_text)
                .opacity(enter.clamp(0., 1.))
                .child(TrackedText::new(self.confirmed_label.clone(), TRACKING_TIGHT))
        });

        div()
            .id(id)
            .w_full()
            .max_w(px(384.))
            .font_family(theme.font_sans.clone())
            .relative()
            .child(
                div()
                    .relative()
                    .h(px(sizes.track))
                    .p(px(sizes.padding))
                    .rounded_full()
                    .border_1()
                    .border_color(mix(rest_border, tone.confirmed_border))
                    .bg(mix(rest_track, tone.confirmed_track))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .when(self.disabled, |track| track.opacity(0.4))
                    .child(measure_track)
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(fill_width)
                            .rounded_full()
                            .bg(tone.fill)
                            .border_r_1()
                            .border_color(tone.fill_edge),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(px(8. * label_fade))
                            .right(px(-8. * label_fade))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(text_size)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(hsla(if dark { NEUTRAL_400 } else { NEUTRAL_500 }))
                            .opacity(if confirmed { 0. } else { 1. - label_fade })
                            .child(TrackedText::new(self.label.clone(), TRACKING_TIGHT)),
                    )
                    .children(confirmed_label)
                    .child(thumb)
                    .children(dragging),
            )
            .child(hidden)
    }
}

#[cfg(test)]
mod tests {
    use super::elastic;

    #[test]
    fn the_handle_follows_six_percent_past_the_ends() {
        assert_eq!(elastic(120., 200.), 120.);
        assert!((elastic(-50., 200.) - -3.).abs() < 1e-4);
        assert!((elastic(300., 200.) - 206.).abs() < 1e-4);
    }
}
