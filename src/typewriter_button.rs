// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Typewriter Button (<https://easyui.site/components/typewriter-button>).
//!
//! ## Differences from EasyUI
//!
//! - The typewriter sound played for each letter (`soundEnabled` and `soundVolume`, a sound made with Web Audio) is not
//!   offered, as GPUI has no way to play sound.
//! - The 1.02 scale on hover and the 0.97 scale of a press are applied to the ground, the border, the shadow and the
//!   focus ring, which change size about their center. The text keeps its size. The rise of 1px on hover (`y: -1`)
//!   moves the `top` of a `relative()`.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnimationExt, App, AppContext as _, ClickEvent, ElementId, Entity, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Task, Window, div, prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::motion::{self, Spring, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, TAP_KEYS, child_id};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, Theme};

/// The look of a [`TypewriterButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TypewriterButtonVariant {
    /// Light and filled.
    #[default]
    Primary,
    /// On a surface, with a border.
    Secondary,
    /// Only a border.
    Outline,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type CompleteHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A monospaced button that, when clicked, types its label again one character at a time behind a blinking cursor.
///
/// ```no_run
/// use egpui::TypewriterButton;
/// # fn view() -> impl gpui::IntoElement {
/// TypewriterButton::new("add", "npx easyui add button").char_duration(65)
/// # }
/// ```
#[derive(IntoElement)]
pub struct TypewriterButton {
    id: ElementId,
    text: SharedString,
    char_duration: u64,
    variant: TypewriterButtonVariant,
    auto_start: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    on_complete: Option<CompleteHandler>,
}

impl TypewriterButton {
    /// A primary button labeled `text` (EasyUI's `children`), typing a character every 75ms.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            char_duration: 75,
            variant: TypewriterButtonVariant::default(),
            auto_start: false,
            disabled: false,
            on_click: None,
            on_complete: None,
        }
    }

    /// Milliseconds between two characters.
    pub fn char_duration(mut self, milliseconds: u64) -> Self {
        self.char_duration = milliseconds;
        self
    }

    /// The look of the button.
    pub fn variant(mut self, variant: TypewriterButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Starts typing the first time the button is drawn, from an empty label.
    pub fn auto_start(mut self, auto_start: bool) -> Self {
        self.auto_start = auto_start;
        self
    }

    /// Dims the button and stops it from being clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` when the button is clicked (not while it types).
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when the last character is typed.
    pub fn on_complete(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }
}

/// How much of the label is typed.
struct Typing {
    /// Characters shown; `None` for the whole label.
    shown: Option<usize>,
    typing: bool,
    /// Whether the button has been drawn before (for `autoStart`, which starts on the first draw).
    drawn: bool,
    /// The timer typing the characters; dropping it stops the typing.
    _task: Option<Task<()>>,
}

/// Before the first character, EasyUI waits 30ms.
const FIRST_DELAY: Duration = Duration::from_millis(30);

/// Types `count` characters into `state`, one every `step`, then runs `on_complete`.
fn start_typing(
    state: &Entity<Typing>,
    count: usize,
    step: Duration,
    on_complete: Option<CompleteHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let weak = state.downgrade();
    let handle = window.window_handle();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(FIRST_DELAY).await;
        for shown in 1..=count {
            let typed = weak.update(cx, |typing, cx| {
                typing.shown = Some(shown);
                cx.notify();
            });
            if typed.is_err() {
                return;
            }
            cx.background_executor().timer(step).await;
        }
        let ended = weak.update(cx, |typing, cx| {
            typing.shown = None;
            typing.typing = false;
            cx.notify();
        });
        if ended.is_ok()
            && let Some(on_complete) = on_complete
        {
            cx.update_window(handle, |_, window, cx| on_complete(window, cx)).ok();
        }
    });
    state.update(cx, |typing, cx| {
        typing.shown = Some(0);
        typing.typing = true;
        typing._task = Some(task);
        cx.notify();
    });
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors of a variant at rest and hovered: ground, border, text.
struct Colors {
    bg: (Hsla, Hsla),
    border: (Hsla, Hsla),
    text: Hsla,
}

impl Colors {
    fn of(variant: TypewriterButtonVariant, theme: &Theme) -> Self {
        let clear = gpui::transparent_black();
        match variant {
            TypewriterButtonVariant::Primary => Colors {
                bg: (hsla(0xfafafa), hsla(WHITE)),
                border: (clear, clear),
                text: hsla(0x050505),
            },
            TypewriterButtonVariant::Secondary => Colors {
                bg: (theme.surface, theme.surface_raised),
                border: (theme.border, theme.border_hover),
                text: theme.text_primary,
            },
            TypewriterButtonVariant::Outline => Colors {
                bg: (clear, theme.surface),
                border: (theme.border, theme.border_hover),
                text: theme.text_primary,
            },
        }
    }
}

impl RenderOnce for TypewriterButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let enabled = !self.disabled;
        let count = self.text.chars().count();
        let step = Duration::from_millis(self.char_duration);
        let auto_start = self.auto_start;
        let state = window.use_keyed_state(child_id(&id, "typing"), cx, |_, _| Typing {
            shown: auto_start.then_some(0),
            typing: false,
            drawn: false,
            _task: None,
        });
        if !state.read(cx).drawn {
            state.update(cx, |typing, _| typing.drawn = true);
            if auto_start && enabled {
                start_typing(&state, count, step, self.on_complete.clone(), window, cx);
            }
        }
        let (shown, typing) = {
            let typing = state.read(cx);
            (typing.shown, typing.typing)
        };

        let pointer = Pointer::of(window, cx, &id);
        // A `<button>`: a tab stop unless disabled; framer-motion's `whileTap` follows Enter too.
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), enabled);
        let key_press = pressable::key_press(window, cx, &id, "key-press", &focus);
        let mut now = pointer.clone();
        now.pressed |= *key_press.read(cx);
        let focus_visible = enabled && focus::is_focus_visible(&focus, window, cx);
        let lively = enabled && !typing;
        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if lively { now.pick(1., 1.02, 0.97) } else { 1. },
            Spring::SNAPPY,
        );
        let lift = motion::animate(
            window,
            cx,
            child_id(&id, "lift"),
            // `whileTap` gives no `y`, so `whileHover`'s stays while pressed.
            if lively && now.hovered { -1. } else { 0. },
            Spring::SNAPPY,
        );
        let hover = motion::animate(
            window,
            cx,
            child_id(&id, "hover"),
            if now.hovered && enabled { 1. } else { 0. },
            Tween::TAILWIND,
        );

        let theme = cx.theme();
        let colors = Colors::of(self.variant, theme);
        let pick = |(rest, hovered): (Hsla, Hsla)| motion::mix_css(rest, hovered, hover);
        let radius = theme.rounded_xl();
        // `focus-visible:ring-2 focus-visible:ring-white` (its `focus-visible:outline-none` takes the page's
        // outline away); `transition-colors` does not move a `box-shadow`.
        let ring = focus_visible.then(|| focus::outline(radius, 2., 0., hsla(WHITE)));
        let text: SharedString = match shown {
            Some(shown) => self.text.chars().take(shown).collect::<String>().into(),
            None => self.text.clone(),
        };

        let cursor = typing.then(|| {
            div().w_1p5().h_3p5().ml_0p5().bg(colors.text).with_animation(
                child_id(&id, "cursor"),
                Tween::ease_in_out(0.5).animation().repeat(),
                |cursor, delta| cursor.opacity(1. - delta),
            )
        });

        let element = div()
            .id(id)
            .relative()
            .top(px(lift))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .min_w(px(120.))
            // The 1px border is drawn by the ground below; the padding makes room for it.
            .px(px(17.))
            .py(px(11.))
            .tw_text_xs()
            .font_family(theme.font_mono.clone())
            .font_weight(FontWeight::MEDIUM)
            .text_color(colors.text);
        let element = if enabled {
            let element = pointer.track(element).cursor_pointer();
            let element = pressable::track_key_press(element, &key_press, TAP_KEYS).track_focus(&focus);
            let on_click = self.on_click;
            let on_complete = self.on_complete;
            let state = state.clone();
            element.on_click(move |event, window, cx| {
                if state.read(cx).typing {
                    return;
                }
                start_typing(&state, count, step, on_complete.clone(), window, cx);
                if let Some(on_click) = &on_click {
                    on_click(event, window, cx);
                }
            })
        } else {
            element.opacity(0.4)
        };

        element
            .child(
                pressable::scaled(scale)
                    .rounded(radius)
                    .bg(pick(colors.bg))
                    .border_1()
                    .border_color(pick(colors.border))
                    .when(self.variant == TypewriterButtonVariant::Primary, |ground| {
                        ground.tw_shadow_xs()
                    }),
            )
            .child(div().relative().flex().items_center().child(text).children(cursor))
            .children(ring.map(|ring| pressable::scaled(scale).child(ring)))
    }
}
