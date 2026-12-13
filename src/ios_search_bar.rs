//! EasyUI's iOS-style Search Bar (<https://easyui.site/components/ios-search-bar>): a rounded search pill that widens
//! with a spring while it is focused or holds a query, with a clear button that pops in.
//!
//! It is a view, as it holds its text and its focus:
//!
//! ```no_run
//! use egpui::IOSSearchBar;
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Telemetry {
//!     search: Entity<IOSSearchBar>,
//! }
//!
//! impl Telemetry {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let search = cx.new(|cx| {
//!             IOSSearchBar::new(window, cx)
//!                 .placeholder("Search telemetry...")
//!                 .on_change(|query, _, _| println!("{query}"))
//!                 .on_submit(|query, _, _| println!("search {query}"))
//!         });
//!         Self { search }
//!     }
//! }
//! # impl Render for Telemetry {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.search.clone() }
//! # }
//! ```
//!
//! # EasyUI との違い
//!
//! - `value` and `onChange` are a controlled pair in React; here the bar holds the text in its [`TextInput`] and
//!   reports each change to [`IOSSearchBar::on_change`]. [`IOSSearchBar::set_value`] puts a value in from outside.
//! - The clear button's `scale` (0.8 to 1) is its size about its center; Tailwind's `sm:` (the ⌘K hint) is a window
//!   at least 640px wide.
//! - `collapsedWidth` and `expandedWidth` are GPUI lengths: px, rems or a fraction of the parent's width. Two of a
//!   kind are animated between; a px and a fraction change at once.

use std::rc::Rc;

use gpui::{
    AbsoluteLength, App, Context, DefiniteLength, Entity, FocusHandle, Focusable, Hsla, IntoElement, ParentElement,
    Pixels, Render, SharedString, Styled, Window, div, prelude::*, px, relative, rgb,
};

use crate::focus::{is_focus_visible, outline};
use crate::form::keep_from_submitting;
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::tailwind::BREAKPOINT_SM;
use crate::tailwind::TailwindShadow;
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::ActiveTheme;

/// The clear button's `transition: { duration: 0.15 }` for its opacity, which framer-motion hands to the browser
/// with `easeOut`; its `scale` moves along [`Tween::ease_in_out`].
const CLEAR: Tween = Tween::new(0.15, Easing::EASE_OUT);

type TextHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
type ClearHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A search pill in the style of iOS.
pub struct IOSSearchBar {
    input: Entity<TextInput>,
    /// What the builder set, put into the field when the bar is first drawn.
    pending: Pending,
    disabled: bool,
    auto_focus: bool,
    collapsed_width: DefiniteLength,
    expanded_width: DefiniteLength,
    hovered: bool,
    /// The clear `<button>`: a tab stop while it shows.
    clear: FocusHandle,
    clear_hovered: bool,
    on_change: Option<TextHandler>,
    on_submit: Option<TextHandler>,
    on_clear: Option<ClearHandler>,
}

impl IOSSearchBar {
    /// An empty bar with EasyUI's placeholder (`Search...`), 220px wide, 340px while in use.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextInput::new(window, cx)
                .placeholder("Search...")
                .placeholder_color(rgb(0x6b6b6b))
        });
        cx.subscribe_in(&input, window, Self::on_input).detach();
        Self {
            input,
            pending: Pending::default(),
            disabled: false,
            auto_focus: false,
            collapsed_width: px(220.).into(),
            expanded_width: px(340.).into(),
            hovered: false,
            clear: cx.focus_handle().tab_stop(true),
            clear_hovered: false,
            on_change: None,
            on_submit: None,
            on_clear: None,
        }
    }

    /// The text it starts with.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.pending.value = Some(value.into());
        self
    }

    /// The placeholder.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.pending.placeholder = Some(placeholder.into());
        self
    }

    /// Disables the field (dimmed to 40%).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Focuses the field when the bar is first drawn.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    /// The width while it is neither focused nor holds a query.
    pub fn collapsed_width(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.collapsed_width = width.into();
        self
    }

    /// The width while it is focused or holds a query.
    pub fn expanded_width(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.expanded_width = width.into();
        self
    }

    /// Runs `handler` with the text whenever the user changes it, and with `""` when it is cleared.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the text when Enter is pressed.
    pub fn on_submit(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when the clear button is clicked.
    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }

    /// The text.
    pub fn value<'a>(&self, cx: &'a App) -> &'a str {
        self.input.read(cx).value()
    }

    /// Replaces the text, running no handler.
    pub fn set_value(&mut self, value: impl AsRef<str>, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.set_value(value, cx));
        cx.notify();
    }

    /// Disables or enables the field.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        self.input.update(cx, |input, cx| input.set_disabled(disabled, cx));
        cx.notify();
    }

    fn on_input(
        &mut self,
        input: &Entity<TextInput>,
        event: &TextInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextInputEvent::Change => {
                let value = input.read(cx).value().to_owned();
                if let Some(on_change) = self.on_change.clone() {
                    on_change(&value, window, cx);
                }
            }
            TextInputEvent::Enter => {
                let value = input.read(cx).value().to_owned();
                if let Some(on_submit) = self.on_submit.clone() {
                    on_submit(&value, window, cx);
                }
            }
            TextInputEvent::Escape => window.blur(),
            _ => {}
        }
        cx.notify();
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.clear(cx));
        self.clear_hovered = false;
        if let Some(on_change) = self.on_change.clone() {
            on_change("", window, cx);
        }
        if let Some(on_clear) = self.on_clear.clone() {
            on_clear(window, cx);
        }
        self.input.read(cx).focus(window);
        cx.notify();
    }
}

impl Focusable for IOSSearchBar {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

#[derive(Default)]
struct Pending {
    placeholder: Option<SharedString>,
    value: Option<String>,
}

/// A length's value in px, or as a fraction of the parent's width.
enum Width {
    Px(Pixels),
    Fraction(f32),
}

fn width(length: DefiniteLength, rem: Pixels) -> Width {
    match length {
        DefiniteLength::Absolute(AbsoluteLength::Pixels(pixels)) => Width::Px(pixels),
        DefiniteLength::Absolute(AbsoluteLength::Rems(rems)) => Width::Px(rems.to_pixels(rem)),
        DefiniteLength::Fraction(fraction) => Width::Fraction(fraction),
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for IOSSearchBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pending = std::mem::take(&mut self.pending);
        let disabled = self.disabled;
        self.input.update(cx, |input, cx| {
            if let Some(placeholder) = pending.placeholder {
                input.set_placeholder(placeholder, cx);
            }
            if let Some(value) = pending.value {
                input.set_value(value, cx);
            }
            if input.is_disabled() != disabled {
                input.set_disabled(disabled, cx);
            }
        });
        if std::mem::take(&mut self.auto_focus) {
            let input = self.input.clone();
            cx.defer_in(window, move |_, window, cx| input.read(cx).focus(window));
        }
        let theme = cx.theme().clone();
        let id = cx.entity_id().as_u64() as usize;
        let (focused, has_value) = {
            let input = self.input.read(cx);
            (input.is_focused(window), !input.value().is_empty())
        };
        let expanded = focused || has_value;
        let open = motion::animate(
            window,
            cx,
            ("ios-search-bar", id),
            if expanded { 1. } else { 0. },
            Spring::SMOOTH,
        );
        let rem = window.rem_size();
        let width: DefiniteLength = match (width(self.collapsed_width, rem), width(self.expanded_width, rem)) {
            (Width::Px(from), Width::Px(to)) => (from + (to - from) * open).into(),
            (Width::Fraction(from), Width::Fraction(to)) => relative(motion::lerp(from, to, open)),
            _ => {
                if expanded {
                    self.expanded_width
                } else {
                    self.collapsed_width
                }
            }
        };

        // `transition-all duration-200` between the resting, hovered and focused grounds and borders.
        let focus = motion::animate(
            window,
            cx,
            ("ios-search-bar-focus", id),
            f(focused),
            Tween::tailwind(0.2),
        );
        let hover = motion::animate(
            window,
            cx,
            ("ios-search-bar-hover", id),
            f(self.hovered && !focused),
            Tween::tailwind(0.2),
        );
        let bg = motion::mix_css(theme.surface, theme.surface_raised, focus);
        let border = motion::mix_css(
            motion::mix_css(theme.border, theme.border_hover, hover),
            theme.border_hover,
            focus,
        );
        let icon = motion::animate(window, cx, ("ios-search-bar-icon", id), f(focused), Tween::TAILWIND);
        let search_color = motion::mix_css(theme.text_subtle, theme.text_primary, icon);
        let clear = motion::presence(window, cx, ("ios-search-bar-clear", id), has_value, CLEAR);
        let clear_scale = motion::animate_from(
            window,
            cx,
            ("ios-search-bar-clear-scale", id),
            0.,
            f(has_value),
            Tween::ease_in_out(0.15),
        );
        let clear_focused = is_focus_visible(&self.clear, window, cx);
        let clear_hover = motion::animate(
            window,
            cx,
            ("ios-search-bar-clear-hover", id),
            f(self.clear_hovered),
            Tween::TAILWIND,
        );
        let sm = window.viewport_size().width >= BREAKPOINT_SM;

        let bar = div().relative().flex().items_center().w(width);
        // `onSubmit` takes Enter: `preventDefault()` keeps it from submitting a form around the bar.
        let bar = if self.on_submit.is_some() {
            keep_from_submitting(bar)
        } else {
            bar
        };
        bar.child(
            div()
                .id(("ios-search-bar-box", id))
                .relative()
                .w_full()
                .flex()
                .items_center()
                .h_10()
                .px(px(14.))
                .rounded_full()
                .border_1()
                .border_color(border)
                .bg(bg)
                .when(focused, |pill| pill.tw_shadow_xs())
                .on_hover(cx.listener(|this, hovered, _, cx| {
                    this.hovered = *hovered;
                    cx.notify();
                }))
                .child(div().mr(px(10.)).child(Icon::new(IconName::Search).color(search_color)))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .text_color(theme.text_primary)
                        .when(self.disabled, |field| field.opacity(0.4).cursor_not_allowed())
                        .child(self.input.clone())
                        // `focus-visible:ring-2 focus-visible:ring-[var(--indicator-active)]`, which wins over
                        // `focus:ring-0`, around the field only.
                        .when(focused, |field| {
                            field.child(outline(px(0.), 2., 0., theme.indicator_active))
                        }),
                )
                .when_some(clear, |pill, shown| {
                    // `scale: 0.8 → 1` about the button's center: 20px at rest.
                    let scale = motion::lerp(0.8, 1., clear_scale);
                    let side = px(20.) * scale;
                    pill.child(
                        div()
                            .ml_1p5()
                            .size_5()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .child(
                                // A `<button>`: a tab stop, clicked by Enter and Space too.
                                div()
                                    .id(("ios-search-bar-clear-button", id))
                                    .relative()
                                    .size(side)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .cursor_pointer()
                                    .opacity(shown)
                                    .bg(motion::mix_css(theme.surface_raised, theme.surface_hover, clear_hover))
                                    .on_hover(cx.listener(|this, hovered, _, cx| {
                                        this.clear_hovered = *hovered;
                                        cx.notify();
                                    }))
                                    .track_focus(&self.clear)
                                    .on_click(cx.listener(|this, _, window, cx| this.clear(window, cx)))
                                    .child(Icon::new(IconName::X).size(px(12.) * scale).color(motion::mix_css(
                                        theme.text_subtle,
                                        hex(0xffffff),
                                        clear_hover,
                                    )))
                                    // `focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-white`
                                    .when(clear_focused, |button| {
                                        button.child(outline(side / 2., 1., 0., hex(0xffffff)))
                                    }),
                            ),
                    )
                })
                .when(!expanded && sm, |pill| {
                    pill.child(
                        div()
                            .ml_1()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_0p5()
                            .text_size(px(9.))
                            .line_height(px(13.5))
                            .font_family(theme.font_mono.clone())
                            .text_color(theme.text_subtle)
                            .child(Icon::new(IconName::Command).size(px(10.)).color(theme.text_subtle))
                            .child("K"),
                    )
                }),
        )
    }
}

fn f(on: bool) -> f32 {
    if on { 1. } else { 0. }
}
