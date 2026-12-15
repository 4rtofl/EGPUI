//! EasyUI's OTP Input (<https://easyui.site/components/otp-input>): a row of one-digit boxes for a one-time passcode,
//! the focus moving on as each digit is typed and back with Backspace, and a pasted code filling every box.
//!
//! It is a view, as each box is a [`TextInput`]:
//!
//! ```no_run
//! use egpui::OTPInput;
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Verify {
//!     code: Entity<OTPInput>,
//! }
//!
//! impl Verify {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let code = cx.new(|cx| {
//!             OTPInput::new(window, cx)
//!                 .length(6)
//!                 .auto_focus(true)
//!                 .on_complete(|code, _, _| println!("{code}"))
//!         });
//!         Self { code }
//!     }
//! }
//! # impl Render for Verify {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.code.clone() }
//! # }
//! ```
//!
//! # EasyUI との違い
//!
//! - `value` is the code it starts with, and [`OTPInput::set_value`] changes it from outside; React's controlled
//!   `value` would also stop the boxes from changing until the parent passes a new one.
//! - The pop (`scale: [1, 1.25, 1]` with a spring) is left out: framer-motion springs from the first keyframe to the
//!   last, 1 to 1, so easyui.site's boxes do not move either.
//! - `className` and `boxClassName` are left out (GPUI has no class names).

use std::rc::Rc;

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, FontWeight, Hsla, IntoElement, MouseButton, ParentElement, Render,
    SharedString, Styled, Subscription, TextAlign, Window, div, prelude::*, px, rgb,
};

use crate::focus::focus_visible;
use crate::tailwind::{GRAY_200, WHITE};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::ActiveTheme;

type CodeHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

/// A row of one-digit boxes for a one-time passcode.
pub struct OTPInput {
    length: usize,
    boxes: Vec<Entity<TextInput>>,
    digits: Vec<String>,
    disabled: bool,
    auto_focus: bool,
    aria_label: SharedString,
    on_change: Option<CodeHandler>,
    on_complete: Option<CodeHandler>,
    _subscriptions: Vec<Subscription>,
}

impl OTPInput {
    /// Six empty boxes.
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            length: 6,
            boxes: Vec::new(),
            digits: vec![String::new(); 6],
            disabled: false,
            auto_focus: false,
            aria_label: "One-time passcode".into(),
            on_change: None,
            on_complete: None,
            _subscriptions: Vec::new(),
        }
    }

    /// How many boxes.
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self.digits.resize(length, String::new());
        self
    }

    /// The code it starts with: a digit for each box, from the first.
    pub fn value(mut self, value: impl AsRef<str>) -> Self {
        self.digits = Self::split(value.as_ref(), self.length);
        self
    }

    /// Focuses the first box when it is first drawn.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    /// Disables every box (dimmed to 50%).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The name of the group for assistive technology (EasyUI's `aria-label`, `One-time passcode`).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Runs `handler` with the joined code whenever a digit changes.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the code when every box is filled.
    pub fn on_complete(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }

    /// The code: the digits typed, joined.
    pub fn code(&self) -> String {
        self.digits.concat()
    }

    /// Replaces the code, running no handler.
    pub fn set_value(&mut self, value: impl AsRef<str>, cx: &mut Context<Self>) {
        self.digits = Self::split(value.as_ref(), self.length);
        self.sync_boxes(cx);
        cx.notify();
    }

    /// Disables or enables every box.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        for input in &self.boxes {
            input.update(cx, |input, cx| input.set_disabled(disabled, cx));
        }
        cx.notify();
    }

    /// `value?.[i] ?? ''` for each box: the characters of `value`, one a box.
    fn split(value: &str, length: usize) -> Vec<String> {
        let mut chars = value.chars();
        (0..length)
            .map(|_| chars.next().map(String::from).unwrap_or_default())
            .collect()
    }

    /// Makes a box for each digit the first time the row is drawn, or when the length has changed.
    fn ensure_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.boxes.len() == self.length {
            return;
        }
        self.digits.resize(self.length, String::new());
        self.boxes.truncate(self.length);
        self._subscriptions.truncate(self.length);
        for index in self.boxes.len()..self.length {
            let disabled = self.disabled;
            let digit = self.digits[index].clone();
            let input = cx.new(|cx| {
                TextInput::new(window, cx)
                    .max_length(1)
                    .default_value(digit)
                    .text_align(TextAlign::Center)
                    .arrow_keys_to_owner(true)
                    .paste_to_owner(true)
                    .disabled(disabled)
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

    fn focus_box(&self, index: usize, window: &mut Window, cx: &mut App) {
        if let Some(input) = self.boxes.get(index) {
            input.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    fn emit(&self, window: &mut Window, cx: &mut App) {
        let joined = self.code();
        if let Some(on_change) = self.on_change.clone() {
            on_change(&joined, window, cx);
        }
        if self.digits.iter().all(|digit| !digit.is_empty())
            && let Some(on_complete) = self.on_complete.clone()
        {
            on_complete(&joined, window, cx);
        }
    }

    fn set_digit_at(&mut self, index: usize, digit: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.digits[index] = digit.to_owned();
        self.sync_boxes(cx);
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
        match event {
            TextInputEvent::Change => {
                let text = input.read(cx).value().to_owned();
                let digit = text.chars().last().map(String::from).unwrap_or_default();
                if !digit.is_empty() && !digit.chars().all(|c| c.is_ascii_digit()) {
                    // A controlled `<input>` keeps its value when `onChange` takes nothing.
                    self.sync_boxes(cx);
                    return;
                }
                let filled = !digit.is_empty();
                self.set_digit_at(index, &digit, window, cx);
                if filled && index + 1 < self.length {
                    self.focus_box(index + 1, window, cx);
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
                let pasted: String = text.chars().filter(|c| c.is_ascii_digit()).take(self.length).collect();
                if pasted.is_empty() {
                    return;
                }
                self.digits = Self::split(&pasted, self.length);
                self.sync_boxes(cx);
                self.emit(window, cx);
                cx.notify();
                self.focus_box(pasted.chars().count().min(self.length - 1), window, cx);
            }
            TextInputEvent::Blur => cx.notify(),
            _ => {}
        }
    }
}

impl Focusable for OTPInput {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match self.boxes.first() {
            Some(input) => input.focus_handle(cx),
            None => cx.focus_handle(),
        }
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for OTPInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_boxes(window, cx);
        if std::mem::take(&mut self.auto_focus) {
            let first = self.boxes.first().cloned();
            cx.defer_in(window, move |_, window, cx| {
                if let Some(first) = first {
                    first.update(cx, |input, cx| input.focus(window, cx));
                }
            });
        }
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let disabled = self.disabled;
        div()
            .flex()
            .gap_2()
            .children(self.boxes.iter().enumerate().map(|(index, input)| {
                let focused = input.read(cx).is_focused(window);
                // `border-white focus:border-[#7C3AED] dark:border-border`: in the dark, `dark:` wins over `focus:`.
                let border = if dark {
                    theme.border
                } else if focused {
                    hex(0x7c3aed)
                } else {
                    hex(WHITE)
                };
                let (bg, text) = if dark {
                    (theme.surface, hex(WHITE))
                } else {
                    (hex(GRAY_200), gpui::black())
                };
                let target = input.clone();
                let radius = theme.rounded_md();
                let digit = div()
                    .id(("otp-input-box", index))
                    .h_12()
                    .w_10()
                    .flex()
                    .items_center()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_size(px(18.))
                    .line_height(px(28.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text)
                    .when(disabled, |digit| digit.opacity(0.5).cursor_not_allowed())
                    .when(!disabled, |digit| digit.cursor_text())
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        target.update(cx, |input, cx| input.focus(window, cx))
                    })
                    .child(input.clone());
                // The page's `:focus-visible` outline, which the box's `outline-none` does not take away.
                div().relative().child(digit).when(focused, |digit| {
                    digit.child(focus_visible(radius, theme.indicator_active))
                })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_split_into_one_character_a_box() {
        assert_eq!(OTPInput::split("12", 4), vec!["1", "2", "", ""]);
        assert_eq!(OTPInput::split("123456789", 3), vec!["1", "2", "3"]);
    }
}
