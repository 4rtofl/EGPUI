// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's OTP Card (<https://easyui.site/components/otp-card>): a card that asks for a one-time code, a box for each
//! digit, under a turning sphere of digits that answers the keys, the pointer and the check of the code.
//!
//! It is a view, as each box is a [`TextInput`]:
//!
//! ```no_run
//! use std::time::Duration;
//!
//! use egpui::OtpCard;
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Verify {
//!     card: Entity<OtpCard>,
//! }
//!
//! impl Verify {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let card = cx.new(|cx| {
//!             OtpCard::new(window, cx)
//!                 .length(5)
//!                 // The card shows that it is checking until the task ends: with `true`, the code was right.
//!                 .on_complete(|code, _, cx| {
//!                     let right = code == "11111";
//!                     let wait = cx.background_executor().timer(Duration::from_millis(900));
//!                     cx.background_spawn(async move {
//!                         wait.await;
//!                         right
//!                     })
//!                 })
//!                 .on_help_click(|_, _| println!("help"))
//!         });
//!         Self { card }
//!     }
//! }
//! # impl Render for Verify {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.card.clone() }
//! # }
//! ```
//!
//! # Differences from EasyUI
//!
//! - `value` is [`OtpCard::set_value`], and `status` can be changed with [`OtpCard::set_status`]. React's controlled
//!   `value` would also stop the boxes from changing until the parent passes a new one.
//! - `onComplete` returns a [`Task`] of whether the code was right, where EasyUI takes a value or a `Promise`; a
//!   rejected `Promise` is `false`.
//! - The boxes are [`TextInput`]s of the card's own and not an [`OTPInput`](crate::OTPInput), whose boxes cannot take
//!   a color each, a border of 1.5px, or the pointer's border.
//! - The digits of the sphere sit at whole device pixels down the screen, as GPUI draws text, where a canvas puts them
//!   between pixels. The sphere's glow is 40 rings of one color each, and the digits at the rim are cut in strips 1px
//!   high.
//! - The pop of a filled box (`scale: [1, 1.07, 1]` with a spring) is left out: framer-motion springs from the first
//!   keyframe to the last, 1 to 1, so easyui.site's boxes do not move either.
//! - The heading takes [`Theme::text_primary`](crate::Theme::text_primary)'s color of the card's own appearance. On
//!   easyui.site a card with `theme="light"` on a dark page has a heading as light as the card, as the page's `h3` rule
//!   colors it.
//! - `prefers-reduced-motion` is not read. `className`, `style` and the other attributes of the `<div>` are left out.

mod orb;

use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, App, Bounds, Context, Div, Entity, FocusHandle, Focusable, Hsla, IntoElement,
    KeyDownEvent, KeyboardButton, MouseButton, MouseMoveEvent, ParentElement, Pixels, Render, SharedString, Styled,
    Subscription, Task, TextAlign, Window, canvas, div, percentage, prelude::*, px,
};

use crate::canvas_2d::hex;
use crate::data::tab_button;
use crate::focus::{self, clicked_by, is_focus_visible, keyed_focus, outline};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Tween};
use crate::pointer::{Hover, Pointer};
use crate::tailwind::{BREAKPOINT_SM, NEUTRAL_400, ROSE_300, ROSE_400, ROSE_500, ROSE_600, ROSE_700, TailwindText};
use crate::text::{TrackedText, baseline};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::{ActiveTheme, Theme, shadow};
use orb::{Look, Orb};

/// Where the check of an [`OtpCard`]'s code stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OtpCardStatus {
    /// Waiting for the code.
    #[default]
    Idle,
    /// Checking the code.
    Verifying,
    /// The code was right.
    Success,
    /// The code was wrong.
    Error,
}

/// Whether an [`OtpCard`] is light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OtpCardTheme {
    /// As the app's [`Theme`].
    #[default]
    Auto,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

type CodeHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
type CompleteHandler = Rc<dyn Fn(&str, &mut Window, &mut App) -> Task<bool> + 'static>;
type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A card that asks for a one-time code. See the [module](self).
pub struct OtpCard {
    length: usize,
    boxes: Vec<Entity<TextInput>>,
    digits: Vec<String>,
    status: Option<OtpCardStatus>,
    /// The status while the parent gives none.
    own_status: OtpCardStatus,
    status_message: Option<SharedString>,
    title: SharedString,
    description: SharedString,
    help_label: SharedString,
    help_link_text: SharedString,
    help_href: Option<SharedString>,
    simulation_speed: f32,
    digit_count: usize,
    orb_size: f32,
    paused: bool,
    auto_focus: bool,
    disabled: bool,
    theme: OtpCardTheme,
    success_color: Hsla,
    on_change: Option<CodeHandler>,
    on_complete: Option<CompleteHandler>,
    on_help_click: Option<Handler>,
    on_reset: Option<Handler>,
    /// The code last given to `on_complete`, which the same code is not given to again.
    submitted: Option<String>,
    checking: Option<Task<()>>,
    /// The status last drawn.
    drawn_status: Option<OtpCardStatus>,
    /// The statuses whose line under the boxes is drawn, in the order they came: the last one's, and the ones leaving.
    lines: Vec<OtpCardStatus>,
    /// When the boxes started to shake.
    shaken: Option<Instant>,
    orb: Orb,
    bounds: Bounds<Pixels>,
    _subscriptions: Vec<Subscription>,
}

impl OtpCard {
    /// A card of five empty boxes.
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            length: 5,
            boxes: Vec::new(),
            digits: vec![String::new(); 5],
            status: None,
            own_status: OtpCardStatus::default(),
            status_message: None,
            title: "Enter the code".into(),
            description: "We sent you a code to your email, please enter to verify your address.".into(),
            help_label: "Need Help?".into(),
            help_link_text: "Contact us".into(),
            help_href: None,
            simulation_speed: 1.,
            digit_count: 260,
            orb_size: 204.,
            paused: false,
            auto_focus: false,
            disabled: false,
            theme: OtpCardTheme::default(),
            success_color: hex(0x22c55e),
            on_change: None,
            on_complete: None,
            on_help_click: None,
            on_reset: None,
            submitted: None,
            checking: None,
            drawn_status: None,
            lines: Vec::new(),
            shaken: None,
            orb: Orb::new(cx.background_executor().now()),
            bounds: Bounds::default(),
            _subscriptions: Vec::new(),
        }
    }

    /// How many boxes (3 to 8).
    pub fn length(mut self, length: usize) -> Self {
        self.length = length.clamp(3, 8);
        self.digits.resize(self.length, String::new());
        self
    }

    /// The code it starts with: a digit for each box, from the first.
    pub fn default_value(mut self, value: impl AsRef<str>) -> Self {
        self.digits = split(value.as_ref(), self.length);
        self
    }

    /// The status to show in place of the card's own, which follows [`OtpCard::on_complete`].
    pub fn status(mut self, status: OtpCardStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// The text under the heading, in place of what each status says.
    pub fn status_message(mut self, message: impl Into<SharedString>) -> Self {
        self.status_message = Some(message.into());
        self
    }

    /// The heading ("Enter the code"). It reads "Code verified" once the code was right.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The text under the heading while the card waits for the code.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// The text before the link at the bottom ("Need Help?").
    pub fn help_label(mut self, label: impl Into<SharedString>) -> Self {
        self.help_label = label.into();
        self
    }

    /// The link at the bottom ("Contact us"). With it and [`OtpCard::help_label`] both empty, the line is left out.
    pub fn help_link_text(mut self, text: impl Into<SharedString>) -> Self {
        self.help_link_text = text.into();
        self
    }

    /// The address the link at the bottom opens.
    pub fn help_href(mut self, href: impl Into<SharedString>) -> Self {
        self.help_href = Some(href.into());
        self
    }

    /// Runs `handler` when the link at the bottom is clicked.
    pub fn on_help_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_help_click = Some(Rc::new(handler));
        self
    }

    /// How fast the sphere turns: 1 is normal (0.2 to 3).
    pub fn simulation_speed(mut self, speed: f32) -> Self {
        self.simulation_speed = speed;
        self
    }

    /// How many digits the sphere has: 260 by default (80 to 420).
    pub fn digit_count(mut self, count: usize) -> Self {
        self.digit_count = count;
        self
    }

    /// The diameter of the sphere, in pixels: 204 by default (130 to 260).
    pub fn orb_size(mut self, size: f32) -> Self {
        self.orb_size = size;
        self
    }

    /// Stops the sphere.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Focuses the first empty box, or the last box when all are filled, when the card is first drawn.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    /// Dims the card and disables its boxes.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the card is light or dark: as the app's [`Theme`] by default.
    pub fn theme(mut self, theme: OtpCardTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The color of the sphere, the boxes and the badge once the code was right (`#22C55E`).
    pub fn success_color(mut self, color: impl Into<Hsla>) -> Self {
        self.success_color = color.into();
        self
    }

    /// Runs `handler` with the joined code whenever a digit changes.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the code once every box is filled. The card shows that it is checking until the task it
    /// returns ends, and then whether the code was right: `true`, or `false` for a wrong code or a failed check.
    pub fn on_complete(mut self, handler: impl Fn(&str, &mut Window, &mut App) -> Task<bool> + 'static) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when "Enter another code" or "Clear & retry" empties the boxes.
    pub fn on_reset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }

    /// The code: the digits typed, joined.
    pub fn code(&self) -> String {
        self.digits.concat()
    }

    /// Where the check of the code stands: the status the parent gave, or the card's own.
    pub fn current_status(&self) -> OtpCardStatus {
        self.status.unwrap_or(self.own_status)
    }

    /// Replaces the code, running no handler.
    pub fn set_value(&mut self, value: impl AsRef<str>, cx: &mut Context<Self>) {
        self.digits = split(value.as_ref(), self.length);
        self.sync_boxes(cx);
        cx.notify();
    }

    /// Shows `status` in place of the card's own, or the card's own again (`None`).
    pub fn set_status(&mut self, status: Option<OtpCardStatus>, cx: &mut Context<Self>) {
        self.status = status;
        self.sync_disabled(cx);
        cx.notify();
    }

    /// Changes the text under the heading.
    pub fn set_status_message(&mut self, message: Option<SharedString>, cx: &mut Context<Self>) {
        self.status_message = message;
        cx.notify();
    }

    /// Disables or enables the card.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        self.sync_disabled(cx);
        cx.notify();
    }

    /// Stops the sphere, or lets it turn.
    pub fn set_paused(&mut self, paused: bool, cx: &mut Context<Self>) {
        self.paused = paused;
        cx.notify();
    }

    /// Whether the boxes take no input: disabled, or a code is being checked or was right.
    fn is_locked(&self) -> bool {
        self.disabled || matches!(self.current_status(), OtpCardStatus::Verifying | OtpCardStatus::Success)
    }

    /// Makes the boxes the first time the card is drawn.
    fn ensure_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for index in self.boxes.len()..self.length {
            let (digit, length, locked) = (self.digits[index].clone(), self.length, self.is_locked());
            let input = cx.new(|cx| {
                TextInput::new(window, cx)
                    .max_length(length)
                    .default_value(digit)
                    .text_align(TextAlign::Center)
                    .arrow_keys_to_owner(true)
                    .paste_to_owner(true)
                    // As tall as Geist's own box, 1.3 em, as Chrome draws it.
                    .cursor_size(None, Some(px(26.)))
                    .disabled(locked)
            });
            let subscription = cx.subscribe_in(&input, window, move |this, input, event, window, cx| {
                this.on_box(index, input, event, window, cx)
            });
            self.boxes.push(input);
            self._subscriptions.push(subscription);
        }
    }

    /// Puts each digit in its box.
    fn sync_boxes(&mut self, cx: &mut Context<Self>) {
        for (input, digit) in self.boxes.iter().zip(&self.digits) {
            if input.read(cx).value() != digit {
                input.update(cx, |input, cx| input.set_value(digit, cx));
            }
        }
    }

    /// Disables the boxes while they are locked.
    fn sync_disabled(&mut self, cx: &mut Context<Self>) {
        let locked = self.is_locked();
        for input in &self.boxes {
            if input.read(cx).is_disabled() != locked {
                input.update(cx, |input, cx| input.set_disabled(locked, cx));
            }
        }
    }

    /// Moves the focus to the box, selecting its digit as EasyUI's `onFocus` does.
    fn focus_box(&self, index: usize, window: &mut Window, cx: &mut App) {
        if let Some(input) = self.boxes.get(index) {
            input.update(cx, |input, cx| {
                input.focus(window, cx);
                input.select_all(cx);
            });
        }
    }

    fn set_own_status(&mut self, status: OtpCardStatus, cx: &mut Context<Self>) {
        if self.status.is_none() {
            self.own_status = status;
            self.sync_disabled(cx);
            cx.notify();
        }
    }

    /// EasyUI's `emitCode`: tells the parent the code, and has it checked once it is complete.
    fn emit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let joined = self.code();
        if let Some(on_change) = self.on_change.clone() {
            on_change(&joined, window, cx);
        }
        if self.digits.iter().any(String::is_empty) {
            self.submitted = None;
            if self.own_status == OtpCardStatus::Error {
                self.set_own_status(OtpCardStatus::Idle, cx);
            }
            return;
        }
        if self.submitted.as_ref() == Some(&joined) {
            return;
        }
        self.submitted = Some(joined.clone());
        self.orb.push(1.);
        let Some(on_complete) = self.on_complete.clone() else {
            return;
        };
        self.set_own_status(OtpCardStatus::Verifying, cx);
        let check = on_complete(&joined, window, cx);
        self.checking = Some(cx.spawn(async move |this, cx| {
            let status = if check.await {
                OtpCardStatus::Success
            } else {
                OtpCardStatus::Error
            };
            this.update(cx, |this, cx| this.set_own_status(status, cx)).ok();
        }));
    }

    /// Puts `digit` in the box at `index`, or empties it.
    fn set_digit_at(&mut self, index: usize, digit: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.digits[index] = digit.to_owned();
        self.sync_boxes(cx);
        if !digit.is_empty() {
            self.orb.push(0.55);
            // The focus moves before the handlers run, so that one that moves it elsewhere has the last word.
            if index + 1 < self.length {
                self.focus_box(index + 1, window, cx);
            }
        }
        self.emit(window, cx);
        cx.notify();
    }

    fn on_box(
        &mut self,
        index: usize,
        input: &Entity<TextInput>,
        event: &TextInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_locked() {
            return;
        }
        match event {
            TextInputEvent::Change => {
                let typed: Vec<String> = only_digits(input.read(cx).value()).map(String::from).collect();
                match typed.as_slice() {
                    [] => self.set_digit_at(index, "", window, cx),
                    [digit] => self.set_digit_at(index, digit, window, cx),
                    // Several at once fill the boxes from this one on.
                    several => {
                        let end = (index + several.len()).min(self.length);
                        for (at, digit) in (index..end).zip(several) {
                            self.digits[at] = digit.clone();
                        }
                        self.sync_boxes(cx);
                        self.orb.push(0.75);
                        self.focus_box(end.min(self.length - 1), window, cx);
                        self.emit(window, cx);
                        cx.notify();
                    }
                }
            }
            TextInputEvent::BackspaceAtStart => {
                if !self.digits[index].is_empty() {
                    self.set_digit_at(index, "", window, cx);
                } else if index > 0 {
                    self.focus_box(index - 1, window, cx);
                    self.set_digit_at(index - 1, "", window, cx);
                }
            }
            TextInputEvent::Left if index > 0 => self.focus_box(index - 1, window, cx),
            TextInputEvent::Right if index + 1 < self.length => self.focus_box(index + 1, window, cx),
            TextInputEvent::Focus => input.update(cx, |input, cx| input.select_all(cx)),
            TextInputEvent::Paste => {
                let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
                    return;
                };
                let pasted: String = only_digits(&text).take(self.length).collect();
                if pasted.is_empty() {
                    return;
                }
                self.digits = split(&pasted, self.length);
                self.sync_boxes(cx);
                self.orb.push(1.);
                self.focus_box(pasted.len().min(self.length - 1), window, cx);
                self.emit(window, cx);
                cx.notify();
            }
            TextInputEvent::Blur => cx.notify(),
            _ => {}
        }
    }

    /// Home and End go to the first and the last box.
    fn on_row_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_locked() || event.keystroke.modifiers.modified() {
            return;
        }
        let index = match event.keystroke.key.as_str() {
            "home" => 0,
            "end" => self.length - 1,
            _ => return,
        };
        self.focus_box(index, window, cx);
        cx.stop_propagation();
    }

    /// Empties the boxes for another code.
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.submitted = None;
        self.checking = None;
        self.digits = vec![String::new(); self.length];
        self.sync_boxes(cx);
        self.set_own_status(OtpCardStatus::Idle, cx);
        if let Some(on_change) = self.on_change.clone() {
            on_change("", window, cx);
        }
        if let Some(on_reset) = self.on_reset.clone() {
            on_reset(window, cx);
        }
        cx.defer_in(window, |this, window, cx| this.focus_box(0, window, cx));
        cx.notify();
    }

    fn on_pointer(&mut self, event: &MouseMoveEvent, _: &mut Window, _: &mut Context<Self>) {
        let Bounds { origin, size } = self.bounds;
        if size.width <= px(0.) || size.height <= px(0.) {
            return;
        }
        let at = event.position - origin;
        self.orb.point_at((
            (at.x / size.width * 2. - 1.).clamp(-1., 1.),
            (at.y / size.height * 2. - 1.).clamp(-1., 1.),
        ));
    }

    /// Follows a change of the status since the last frame: the boxes shake when the code turns out wrong, and the
    /// line under them changes.
    fn follow_status(&mut self, status: OtpCardStatus, now: Instant) {
        if self.drawn_status == Some(status) {
            return;
        }
        self.shaken = (status == OtpCardStatus::Error).then_some(now);
        if status != OtpCardStatus::Idle {
            self.lines.retain(|&line| line != status);
            self.lines.push(status);
        }
    }

    /// The box at `index`.
    fn digit_box(
        &self,
        index: usize,
        colors: &Colors,
        wide: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let status = self.current_status();
        let locked = self.is_locked();
        let input = self.boxes[index].clone();
        let focused = !locked && input.read(cx).is_focused(window);
        let pointer = Pointer::new(window, cx, ("otp-card-box-pointer", index));
        let clear = |color: Hsla| color.alpha(0.);
        let look = match status {
            OtpCardStatus::Error => BoxColors {
                bg: clear(colors.field.bg),
                border: hex(ROSE_500).opacity(0.8),
                text: hex(ROSE_500),
            },
            OtpCardStatus::Success => BoxColors {
                bg: clear(colors.field.bg),
                border: self.success_color,
                text: self.success_color,
            },
            _ if focused => colors.active,
            _ => BoxColors {
                border: if pointer.hovered {
                    colors.field_hover_border
                } else {
                    colors.field.border
                },
                text: if self.digits[index].is_empty() {
                    colors.field.text
                } else {
                    colors.filled_text
                },
                ..colors.field
            },
        };
        // `transition-[border-color,background-color,color] duration-150`; the border's width changes at once.
        let mut moving =
            |name: &'static str, color| motion::transition_color(window, cx, (name, index), color, Tween::TAILWIND);
        let (bg, border, text) = (
            moving("otp-card-box-bg", look.bg),
            moving("otp-card-box-border", look.border),
            moving("otp-card-box-text", look.text),
        );
        let (width, height, size) = if wide { (49., 58., 20.) } else { (46., 54., 19.) };
        let width_of_border = if focused && !matches!(status, OtpCardStatus::Error | OtpCardStatus::Success) {
            1.5
        } else {
            1.
        };
        let target = input.clone();
        pointer
            .track(div().id(("otp-card-box", index)))
            .w(px(width))
            .h(px(height))
            .flex_none()
            .flex()
            .items_center()
            .rounded(px(11.))
            .border(px(width_of_border))
            .border_color(border)
            .bg(bg)
            .tw_text(size, size * 1.5)
            .tw_tabular_nums()
            .text_color(text)
            .when(locked, |field| field.cursor_not_allowed())
            .when(!locked, |field| field.cursor_text())
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                target.update(cx, |input, cx| input.focus(window, cx))
            })
            .child(input)
    }

    /// The line under the boxes for `status`, at `shown` (0 to 1) of coming or leaving.
    fn status_line(
        &self,
        status: OtpCardStatus,
        shown: f32,
        colors: &Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let leaving = status != self.current_status();
        let reset = cx.listener(|this, _, window, cx| this.reset(window, cx));
        div()
            .relative()
            .top(px(if leaving { -2. } else { 4. } * (1. - shown)))
            .opacity(shown.clamp(0., 1.))
            .mt_4()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .tw_text_xs()
            .map(|line| match status {
                OtpCardStatus::Success => line
                    .child(
                        div()
                            .size_5()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(self.success_color)
                            .child(
                                Icon::new(IconName::Check)
                                    .size(px(12.))
                                    .stroke_width(2.6)
                                    .color(gpui::white()),
                            ),
                    )
                    .child(
                        link(
                            "otp-card-another",
                            "Enter another code".into(),
                            Link {
                                size: (12., 16.),
                                underline: 4.,
                                colors: colors.link,
                                ring: colors.link_ring,
                            },
                            window,
                            cx,
                        )
                        .on_click(reset),
                    ),
                OtpCardStatus::Error => line.child(
                    link(
                        "otp-card-retry",
                        "Clear & retry".into(),
                        Link {
                            size: (12., 16.),
                            underline: 4.,
                            colors: colors.retry,
                            ring: hex(ROSE_500).opacity(0.6),
                        },
                        window,
                        cx,
                    )
                    .on_click(reset),
                ),
                _ => line
                    .gap_1p5()
                    .text_color(colors.subtitle)
                    .child(
                        Icon::new(IconName::LoaderCircle)
                            .size(px(14.))
                            .color(colors.subtitle)
                            .with_animation(
                                "otp-card-spinner",
                                Animation::new(Duration::from_secs(1)).repeat(),
                                |icon, turn| icon.rotate(percentage(turn)),
                            ),
                    )
                    .child("Verifying…"),
            })
    }

    /// The line at the bottom: the question and its link.
    fn help(&self, colors: &Colors, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (on_click, href) = (self.on_help_click.clone(), self.help_href.clone());
        div()
            .mt_7()
            .flex()
            .flex_wrap()
            .justify_center()
            .tw_text(11.5, 17.25)
            .text_color(colors.help)
            .child(SharedString::from(format!("{} ", self.help_label)))
            .child(
                link(
                    "otp-card-help",
                    self.help_link_text.clone(),
                    Link {
                        size: (11.5, 17.25),
                        underline: 3.,
                        colors: colors.link,
                        ring: colors.link_ring,
                    },
                    window,
                    cx,
                )
                .on_click(move |event, window, cx| {
                    // An `<a href>` is clicked by Enter only, a `<button>` by Space too.
                    if href.is_some() && !clicked_by(event, KeyboardButton::Enter) {
                        return;
                    }
                    if let Some(on_click) = &on_click {
                        on_click(window, cx);
                    }
                    if let Some(href) = &href {
                        cx.open_url(href);
                    }
                }),
            )
    }
}

impl Focusable for OtpCard {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match self.boxes.first() {
            Some(input) => input.focus_handle(cx),
            None => cx.focus_handle(),
        }
    }
}

/// `value?.[i] ?? ''` for each box.
fn split(value: &str, length: usize) -> Vec<String> {
    let mut chars = value.chars();
    (0..length)
        .map(|_| chars.next().map(String::from).unwrap_or_default())
        .collect()
}

/// `text.replace(/\D/g, '')`.
fn only_digits(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars().filter(char::is_ascii_digit)
}

#[derive(Clone, Copy)]
struct BoxColors {
    bg: Hsla,
    border: Hsla,
    text: Hsla,
}

/// The colors of the card, light or dark.
struct Colors {
    bg: Hsla,
    border: Hsla,
    text: Hsla,
    heading: Hsla,
    subtitle: Hsla,
    field: BoxColors,
    field_hover_border: Hsla,
    /// The digit of a box that does not have the focus.
    filled_text: Hsla,
    active: BoxColors,
    help: Hsla,
    /// A link at rest and under the pointer.
    link: (Hsla, Hsla),
    link_ring: Hsla,
    retry: (Hsla, Hsla),
}

impl Colors {
    /// `forced`: the card has a theme of its own. Its filled boxes are then a little lighter: with `theme="auto"`,
    /// EasyUI's `dark:text-[#9A9AA3]` wins over the `text-[#C4C4CC]` of a filled box.
    fn of(dark: bool, forced: bool) -> Self {
        let (black, white) = (gpui::black(), gpui::white());
        if dark {
            Self {
                bg: hex(0x050506),
                border: white.opacity(0.09),
                text: hex(0xf4f4f5),
                heading: Theme::dark().text_primary,
                subtitle: hex(0x7a7a82),
                field: BoxColors {
                    bg: hex(0x070709).opacity(0.8),
                    border: white.opacity(0.16),
                    text: hex(0x9a9aa3),
                },
                field_hover_border: white.opacity(0.32),
                filled_text: hex(if forced { 0xc4c4cc } else { 0x9a9aa3 }),
                active: BoxColors {
                    bg: hex(0x0a0a0d),
                    border: white,
                    text: white,
                },
                help: hex(0x6a6a72),
                link: (hex(0xb4b4bc), white),
                link_ring: white.opacity(0.4),
                retry: (hex(ROSE_400), hex(ROSE_300)),
            }
        } else {
            Self {
                bg: white,
                border: black.opacity(0.08),
                text: hex(0x111113),
                heading: Theme::light().text_primary,
                subtitle: hex(0x71717a),
                field: BoxColors {
                    bg: hex(0xfafafb),
                    border: black.opacity(0.15),
                    text: hex(0x111113),
                },
                field_hover_border: black.opacity(0.3),
                filled_text: hex(0x111113),
                active: BoxColors {
                    bg: white,
                    border: hex(0x111113),
                    text: hex(0x111113),
                },
                help: hex(0x71717a),
                link: (hex(0x3f3f46), hex(0x111113)),
                link_ring: hex(NEUTRAL_400).opacity(0.7),
                retry: (hex(ROSE_600), hex(ROSE_700)),
            }
        }
    }
}

/// How a [`link`] looks.
struct Link {
    /// The font size and the line height, in px.
    size: (f32, f32),
    /// How far under the baseline its underline is, in px (`underline-offset-*`).
    underline: f32,
    /// At rest and under the pointer.
    colors: (Hsla, Hsla),
    /// The `focus-visible:ring-1`.
    ring: Hsla,
}

/// An underlined `<button>` or `<a>`, ringed while a key gave it the focus.
fn link(id: &'static str, text: SharedString, look: Link, window: &mut Window, cx: &mut App) -> gpui::Stateful<Div> {
    let focus = keyed_focus(window, cx, (id, 0usize), true);
    let ringed = is_focus_visible(&focus, window, cx);
    let hover = Hover::colors(window, cx, id.into());
    let color = hover.mix(look.colors.0, look.colors.1);
    let (size, line) = look.size;
    tab_button(div().id(id), &focus)
        .on_hover(hover.listener())
        .relative()
        .flex_none()
        .cursor_pointer()
        .tw_text(size, line)
        .text_color(color)
        .child(text)
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(baseline(size, line) + look.underline))
                .h(px(1.))
                .bg(color),
        )
        .when(ringed, |link| link.child(outline(px(0.), 1., 0., look.ring)))
}

impl Render for OtpCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let status = self.current_status();
        let dark = match self.theme {
            OtpCardTheme::Auto => cx.theme().is_dark(),
            OtpCardTheme::Light => false,
            OtpCardTheme::Dark => true,
        };
        let colors = Colors::of(dark, self.theme != OtpCardTheme::Auto);
        let wide = window.viewport_size().width >= BREAKPOINT_SM;

        self.ensure_boxes(window, cx);
        self.follow_status(status, now);
        // `AnimatePresence initial={false}`: what the first frame shows does not come in.
        let first = self.drawn_status.replace(status).is_none();
        if self.is_locked() && self.boxes.iter().any(|input| input.read(cx).is_focused(window)) {
            focus::leave(window, cx);
        }
        if std::mem::take(&mut self.auto_focus) && !self.is_locked() {
            let empty = self.digits.iter().position(String::is_empty);
            let index = empty.unwrap_or(self.length - 1);
            cx.defer_in(window, move |this, window, cx| this.focus_box(index, window, cx));
        }

        // `x: [0, -7, 7, -5, 5, -2, 0]` over 0.36s.
        let shake = self.shaken.map_or(0., |since| {
            let t = now.saturating_duration_since(since).as_secs_f32() / 0.36;
            if t >= 1. {
                return 0.;
            }
            window.request_animation_frame();
            motion::keyframes(&[0., -7., 7., -5., 5., -2., 0.], t, Easing::EASE_OUT)
        });

        // `transition={{ duration: 0.16 }}` runs along framer-motion's `easeOut` (measured on easyui.site).
        let fade = Tween::new(0.16, Easing::EASE_OUT);
        let mut lines = Vec::new();
        for line in self.lines.clone() {
            let key = ("otp-card-line", line as usize);
            match motion::presence_with_initial(window, cx, key, line == status, !first, fade) {
                Some(shown) => lines.push(self.status_line(line, shown, &colors, window, cx).into_any_element()),
                None => self.lines.retain(|&drawn| drawn != line),
            }
        }

        let look = Look {
            status,
            dark,
            success: self.success_color,
            speed: self.simulation_speed.clamp(0.2, 3.),
            size: self.orb_size.clamp(130., 260.),
            count: self.digit_count.clamp(80, 420),
            paused: self.paused,
        };
        let frame = self.orb.step(look, now);
        let family = cx.theme().font_sans.clone();
        let (card, moving) = (cx.weak_entity(), !self.paused);
        let sphere = canvas(
            move |bounds, _, cx| {
                card.update(cx, |card, _| card.bounds = bounds).ok();
            },
            move |bounds, _, window, _| {
                frame.paint(bounds, &family, window);
                // EasyUI stops the sphere 80px out of the page's sight; scrolling back draws it again.
                let seen = window.content_mask().bounds.dilate(px(80.));
                if moving && seen.intersects(&bounds) {
                    window.request_animation_frame();
                }
            },
        )
        .absolute()
        .inset_0();

        let message = self.status_message.clone().unwrap_or_else(|| match status {
            OtpCardStatus::Success => "Your email address has been confirmed.".into(),
            OtpCardStatus::Error => "That code did not match. Please try again.".into(),
            OtpCardStatus::Verifying => "Checking your verification code...".into(),
            OtpCardStatus::Idle => self.description.clone(),
        });
        let title = if status == OtpCardStatus::Success {
            "Code verified".into()
        } else {
            self.title.clone()
        };
        let boxes: Vec<_> = (0..self.length)
            .map(|index| self.digit_box(index, &colors, wide, window, cx).into_any_element())
            .collect();
        let help = (!self.help_label.is_empty() || !self.help_link_text.is_empty())
            .then(|| self.help(&colors, window, cx).into_any_element());

        // `transition-colors duration-200`, when the theme changes.
        let recolor = Tween::tailwind(0.2);
        let bg = motion::transition_color(window, cx, "otp-card-bg", colors.bg, recolor);
        let border = motion::transition_color(window, cx, "otp-card-border", colors.border, recolor);
        let text = motion::transition_color(window, cx, "otp-card-text", colors.text, recolor);
        let shadows = if dark {
            vec![shadow(0., 28., 70., -24., gpui::black().opacity(0.92))]
        } else {
            vec![
                shadow(0., 2., 10., 0., hex(0x0f0f14).opacity(0.05)),
                shadow(0., 26., 60., -28., hex(0x0f0f14).opacity(0.18)),
            ]
        };
        let (title_size, message_size) = if wide { (31., 13.) } else { (28., 12.5) };

        div()
            .id("otp-card")
            .relative()
            .w_full()
            .max_w(px(356.))
            .mx_auto()
            .flex()
            .flex_col()
            .items_center()
            .overflow_hidden()
            .rounded(px(28.))
            .border_1()
            .border_color(border)
            .bg(bg)
            .shadow(shadows)
            .text_color(text)
            .map(|card| {
                if wide {
                    card.px_7().pb_7().pt_6()
                } else {
                    card.px_6().pb_6().pt_5()
                }
            })
            .when(self.disabled, |card| card.opacity(0.65))
            .on_mouse_move(cx.listener(Self::on_pointer))
            .on_hover(cx.listener(|this, over: &bool, _, _| {
                if !over {
                    this.orb.point_at((0., 0.));
                }
            }))
            .child(sphere)
            // The room of the sphere.
            .child(div().w_full().flex_none().h(px((look.size + 34.).round())))
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .text_center()
                    .child(
                        div()
                            .w_full()
                            .tw_text(title_size, title_size * 1.25)
                            .text_color(colors.heading)
                            .child(TrackedText::new(title, -0.03).wrap()),
                    )
                    .child(
                        div()
                            .mt_2()
                            .w_full()
                            .max_w(px(260.))
                            .tw_text(message_size, message_size * 1.45)
                            .text_color(colors.subtitle)
                            .child(message),
                    )
                    .child(
                        div()
                            .relative()
                            .left(px(shake))
                            .mt_6()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(if wide { 10. } else { 8. }))
                            .capture_key_down(cx.listener(Self::on_row_key))
                            .children(boxes),
                    )
                    .children(lines)
                    .children(help),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ClipboardItem, TestAppContext, VisualTestContext};
    use std::cell::RefCell;

    type Codes = Rc<RefCell<Vec<String>>>;

    /// A window of a card that takes only "11111", the codes it was asked to check, and those it told of.
    fn card(cx: &mut TestAppContext) -> (Entity<OtpCard>, Codes, Codes, &mut VisualTestContext) {
        let (checked, told) = (Codes::default(), Codes::default());
        let (asks, tells) = (checked.clone(), told.clone());
        let (card, cx) = cx.add_window_view(move |window, cx| {
            OtpCard::new(window, cx)
                .paused(true)
                .auto_focus(true)
                .on_change(move |code, _, _| tells.borrow_mut().push(code.into()))
                .on_complete(move |code, _, _| {
                    asks.borrow_mut().push(code.into());
                    Task::ready(code == "11111")
                })
        });
        cx.run_until_parked();
        (card, checked, told, cx)
    }

    fn focused(card: &Entity<OtpCard>, cx: &mut VisualTestContext) -> Option<usize> {
        cx.update(|window, cx| {
            let boxes = &card.read(cx).boxes;
            boxes.iter().position(|input| input.read(cx).is_focused(window))
        })
    }

    #[gpui::test]
    fn typing_moves_on_and_a_right_code_locks_the_boxes(cx: &mut TestAppContext) {
        let (card, checked, told, cx) = card(cx);
        assert_eq!(focused(&card, cx), Some(0));
        cx.simulate_keystrokes("1 1 a 1");
        assert_eq!(focused(&card, cx), Some(3));
        assert!(checked.borrow().is_empty());
        cx.simulate_keystrokes("1 1");
        cx.run_until_parked();
        assert_eq!(*checked.borrow(), ["11111"]);
        assert_eq!(told.borrow().last().unwrap(), "11111");
        assert_eq!(
            card.read_with(cx, |card, _| card.current_status()),
            OtpCardStatus::Success
        );
        assert_eq!(focused(&card, cx), None);
    }

    #[gpui::test]
    fn a_wrong_code_is_checked_again_only_after_a_change(cx: &mut TestAppContext) {
        let (card, checked, _, cx) = card(cx);
        cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("12-34 56".into())));
        cx.simulate_keystrokes("secondary-v");
        cx.run_until_parked();
        assert_eq!(*checked.borrow(), ["12345"]);
        let status = |cx: &mut VisualTestContext| card.read_with(cx, |card, _| card.current_status());
        assert_eq!(status(cx), OtpCardStatus::Error);
        // Backspace empties the box it is in, and then the one before.
        // The check took the focus from the boxes, as disabling an input does in a browser.
        assert_eq!(focused(&card, cx), None);
        cx.update(|window, cx| card.update(cx, |card, cx| card.focus_box(4, window, cx)));
        cx.simulate_keystrokes("backspace backspace");
        assert_eq!(card.read_with(cx, |card, _| card.code()), "123");
        assert_eq!(status(cx), OtpCardStatus::Idle);
        assert_eq!(focused(&card, cx), Some(3));
        cx.simulate_keystrokes("4 5");
        cx.run_until_parked();
        assert_eq!(*checked.borrow(), ["12345", "12345"]);
    }

    #[gpui::test]
    fn home_and_end_go_to_the_first_and_the_last_box(cx: &mut TestAppContext) {
        let (card, _, _, cx) = card(cx);
        cx.simulate_keystrokes("end");
        assert_eq!(focused(&card, cx), Some(4));
        cx.simulate_keystrokes("left");
        assert_eq!(focused(&card, cx), Some(3));
        cx.simulate_keystrokes("home");
        assert_eq!(focused(&card, cx), Some(0));
    }
}
