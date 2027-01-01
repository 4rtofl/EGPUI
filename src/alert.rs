// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Alert (<https://easyui.site/components/alert>).
//!
//! ## Differences from EasyUI
//!
//! - `icon` (a ReactNode or `false` in EasyUI) takes an [`IconName`], and [`Alert::no_icon`] removes it.
//! - The motion that takes the height to 0 on closing (`height: "auto"` to 0) shrinks it from the height measured in
//!   the previous frame.
//! - The 0.95 scale of the close button while it is pressed applies to the button's background, focus ring and outline;
//!   the size of the × does not change.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::{self, Easing, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, ACTIVE_KEYS, OutlineTransition, child_id};
use crate::tailwind::TailwindText;
use crate::tailwind::*;
use crate::theme::ActiveTheme;

/// The color and icon of an [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlertTone {
    /// Gray, with an info icon.
    #[default]
    Neutral,
    /// Sky blue, with an info icon.
    Info,
    /// Green, with a check.
    Success,
    /// Amber, with a triangle.
    Warning,
    /// Red, with a circled !.
    Danger,
}

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A bordered message with an icon, optionally an action and a dismiss button that collapses it.
///
/// ```no_run
/// use egpui::{Alert, AlertDescription, AlertTitle, AlertTone};
/// use gpui::ParentElement as _;
/// # fn view() -> impl gpui::IntoElement {
/// Alert::new("deployed")
///     .tone(AlertTone::Success)
///     .dismissible(true)
///     .child(AlertTitle::new().child("Operation successful"))
///     .child(AlertDescription::new().child("Your components have been deployed."))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    tone: AlertTone,
    icon: Option<Option<IconName>>,
    dismissible: bool,
    on_dismiss: Option<DismissHandler>,
    action: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Alert {
    /// A neutral alert.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: AlertTone::default(),
            icon: None,
            dismissible: false,
            on_dismiss: None,
            action: None,
            children: Vec::new(),
        }
    }

    /// The color, and the icon unless one is given.
    pub fn tone(mut self, tone: AlertTone) -> Self {
        self.tone = tone;
        self
    }

    /// The icon, in place of the tone's.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(Some(icon));
        self
    }

    /// Shows no icon.
    pub fn no_icon(mut self) -> Self {
        self.icon = Some(None);
        self
    }

    /// Shows a × button that collapses the alert.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Runs `handler` once the alert has collapsed.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// An element on the right, such as a button.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl ParentElement for Alert {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The border, ground and icon color of a tone.
fn tone_colors(tone: AlertTone, dark: bool) -> (Hsla, Hsla, Hsla) {
    let tinted = |light_border: u32, light_bg: u32, color: u32, light_icon: u32, dark_icon: u32| {
        if dark {
            (hsla(color).opacity(0.3), hsla(color).opacity(0.12), hsla(dark_icon))
        } else {
            (hsla(light_border), hsla(light_bg).opacity(0.7), hsla(light_icon))
        }
    };
    match tone {
        AlertTone::Neutral => {
            if dark {
                (hsla(NEUTRAL_800), hsla(NEUTRAL_900).opacity(0.6), hsla(NEUTRAL_400))
            } else {
                (hsla(NEUTRAL_200), hsla(NEUTRAL_50).opacity(0.7), hsla(NEUTRAL_500))
            }
        }
        AlertTone::Info => tinted(SKY_200, SKY_50, SKY_500, SKY_600, SKY_400),
        AlertTone::Success => tinted(EMERALD_200, EMERALD_50, EMERALD_500, EMERALD_600, EMERALD_400),
        AlertTone::Warning => tinted(AMBER_200, AMBER_50, AMBER_500, AMBER_600, AMBER_400),
        AlertTone::Danger => tinted(RED_200, RED_50, RED_500, RED_600, RED_400),
    }
}

/// Whether the alert is shown, collapsing or gone, and its height when last drawn open.
struct Shown {
    dismissed: bool,
    height: f32,
}

impl RenderOnce for Alert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let state = window.use_keyed_state(child_id(&id, "shown"), cx, |_, _| Shown {
            dismissed: false,
            height: 0.,
        });
        let dismissed = state.read(cx).dismissed;
        let collapse = Tween::new(0.25, Easing::CubicBezier(0.32, 0.72, 0., 1.));
        let progress = motion::animate(
            window,
            cx,
            child_id(&id, "collapse"),
            if dismissed { 0. } else { 1. },
            collapse,
        );
        let gone = dismissed && progress <= 0.;
        let ended = window.use_keyed_state(child_id(&id, "ended"), cx, |_, _| false);
        if gone && !*ended.read(cx) {
            ended.update(cx, |ended, _| *ended = true);
            if let Some(on_dismiss) = self.on_dismiss.clone() {
                // `onExitComplete` runs after the frame, like a React effect.
                window.defer(cx, move |window, cx| on_dismiss(window, cx));
            }
        }
        if gone {
            return div().id(id);
        }

        let (border, bg, icon_color) = tone_colors(self.tone, dark);
        let icon = match self.icon {
            Some(icon) => icon,
            None => Some(match self.tone {
                AlertTone::Neutral | AlertTone::Info => IconName::Info,
                AlertTone::Success => IconName::CircleCheck,
                AlertTone::Warning => IconName::TriangleAlert,
                AlertTone::Danger => IconName::CircleAlert,
            }),
        };

        let dismiss = self.dismissible.then(|| {
            let key = child_id(&id, "dismiss");
            let pointer = Pointer::of(window, cx, &key);
            let now = pointer.clone();
            // A `<button>`: Space holds `:active`.
            let focus = keyed_focus(window, cx, child_id(&key, "focus"), true);
            let key_press = pressable::key_press(window, cx, &key, "key-press", &focus);
            let pressed = now.pressed || *key_press.read(cx);
            let hover = motion::animate(
                window,
                cx,
                child_id(&key, "hover"),
                if now.hovered { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let press = motion::animate(
                window,
                cx,
                child_id(&key, "press"),
                if pressed { 0.95 } else { 1. },
                Tween::TAILWIND,
            );
            let (tint, hovered_text) = if dark {
                (hsla(WHITE).opacity(0.1), hsla(WHITE))
            } else {
                (hsla(0x000000).opacity(0.05), hsla(NEUTRAL_900))
            };
            let text = motion::mix_css(hsla(NEUTRAL_400), hovered_text, hover);
            // `focus-visible:ring-2`, and the page's outline, which wins over `outline-none`; `transition` moves the
            // ring and the outline's color.
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            let ring = pressable::css_ring(
                window,
                cx,
                child_id(&key, "ring"),
                focus_visible,
                theme.rounded_lg(),
                2.,
                if dark {
                    hsla(NEUTRAL_600).opacity(0.6)
                } else {
                    hsla(NEUTRAL_400).opacity(0.5)
                },
                Some(Tween::TAILWIND),
            );
            let outline = pressable::css_outline(
                window,
                cx,
                child_id(&key, "outline"),
                focus_visible,
                theme.rounded_lg(),
                2.,
                2.,
                theme.indicator_active,
                OutlineTransition::Colors(Tween::TAILWIND, text),
            );
            let state = state.clone();
            let button = div()
                .id(key)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size_7()
                .mr(px(-4.))
                .mt(px(-4.))
                .cursor_pointer()
                .track_focus(&focus)
                .child(
                    pressable::scaled(press)
                        .rounded(theme.rounded_lg())
                        .bg(tint.opacity(tint.a * hover)),
                )
                .child(Icon::new(IconName::X).size(px(16.)).color(text))
                .child(pressable::scaled(press).children(ring).children(outline))
                .on_click(move |_, _, cx| {
                    state.update(cx, |shown, cx| {
                        shown.dismissed = true;
                        cx.notify();
                    })
                });
            pressable::track_key_press(pointer.track(button), &key_press, ACTIVE_KEYS)
        });

        let measured = state.clone();
        let content = div()
            .relative()
            .flex()
            .items_start()
            .gap_3()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(border)
            .bg(bg)
            .p_4()
            .tw_text_sm()
            .child(layout::on_bounds(move |bounds, _, cx| {
                measured.update(cx, |shown, _| {
                    if !shown.dismissed {
                        shown.height = f32::from(bounds.size.height);
                    }
                })
            }))
            .children(icon.map(|icon| {
                div()
                    .mt_0p5()
                    .flex_none()
                    .child(Icon::new(icon).size(px(16.)).color(icon_color))
            }))
            .child(div().min_w_0().flex_1().children(self.children))
            .children(self.action.map(|action| div().my(px(-4.)).flex_none().child(action)))
            .children(dismiss);

        let height = state.read(cx).height;
        div()
            .id(id)
            .overflow_hidden()
            .opacity(progress.clamp(0., 1.))
            .when(dismissed, |wrapper| wrapper.h(px(height * progress.max(0.))))
            .child(content)
    }
}

/// The bold first line of an [`Alert`].
#[derive(IntoElement, Default)]
pub struct AlertTitle {
    children: Vec<AnyElement>,
}

impl AlertTitle {
    /// An empty title; add its text with `child`.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for AlertTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AlertTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        div()
            .font_weight(FontWeight::MEDIUM)
            .text_color(hsla(if dark { NEUTRAL_100 } else { NEUTRAL_900 }))
            .children(self.children)
    }
}

/// The lighter text under an [`AlertTitle`].
#[derive(IntoElement, Default)]
pub struct AlertDescription {
    children: Vec<AnyElement>,
}

impl AlertDescription {
    /// An empty description; add its text with `child`.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for AlertDescription {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AlertDescription {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        div()
            .mt_0p5()
            .text_color(hsla(if dark { NEUTRAL_400 } else { NEUTRAL_600 }))
            .children(self.children)
    }
}
