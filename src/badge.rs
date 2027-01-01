// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Badge (<https://easyui.site/components/badge>).
//!
//! ## Differences from EasyUI
//!
//! - EasyUI swaps its children up and down as they change only when they are text or a number. Here, text that is
//!   swapped is given with [`Badge::text`], and contents that are not swapped with `child`.
//! - The 2x scale of the dot's `animate-ping` changes the width and height, keeping the dot's center.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::pointer::Pointer;
use crate::pressable::{self, OutlineTransition, child_id};
use crate::tailwind::TailwindText;
use crate::tailwind::*;
use crate::theme::ActiveTheme;

/// How a [`Badge`] is filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BadgeVariant {
    /// A pale ground.
    #[default]
    Soft,
    /// A strong ground.
    Solid,
    /// Only a border.
    Outline,
}

/// The color of a [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BadgeTone {
    /// Gray.
    #[default]
    Neutral,
    /// Green.
    Success,
    /// Amber.
    Warning,
    /// Red.
    Danger,
}

type RemoveHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type ColorsEdit = Box<dyn Fn(&mut BadgeColors)>;

/// The colors of a [`Badge`], as [`Badge::colors`] gets them: those of its variant and tone.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct BadgeColors {
    /// The ground. An outline badge has none.
    pub background: Option<Hsla>,
    /// The border. Only an outline badge has one.
    pub border: Option<Hsla>,
    /// The text and the × button.
    pub text: Hsla,
    /// The status dot and its ping.
    pub dot: Hsla,
}

/// A small rounded label, with an optional status dot and remove button; its text rolls when it changes.
///
/// ```no_run
/// use egpui::{Badge, BadgeTone};
/// # fn view() -> impl gpui::IntoElement {
/// Badge::new("live").tone(BadgeTone::Success).dot(true).pulse(true).text("Live status")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Badge {
    id: ElementId,
    variant: BadgeVariant,
    tone: BadgeTone,
    dot: bool,
    pulse: bool,
    on_remove: Option<RemoveHandler>,
    text: Option<SharedString>,
    dot_element: Option<AnyElement>,
    colors: Option<ColorsEdit>,
    children: Vec<AnyElement>,
}

impl Badge {
    /// A soft, neutral badge.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: BadgeVariant::default(),
            tone: BadgeTone::default(),
            dot: false,
            pulse: false,
            on_remove: None,
            text: None,
            dot_element: None,
            colors: None,
            children: Vec::new(),
        }
    }

    /// How the badge is filled.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The color of the badge.
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Shows a status dot before the text.
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// Pings the dot, for live status.
    pub fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    /// Shows an × button that runs `handler`.
    pub fn on_remove(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }

    /// Text (a label or a count) that rolls up when it changes, before any children.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Puts `element` where the status dot goes, in place of the 6px dot and its ping: a dot you draw yourself. It
    /// shows whether or not [`Badge::dot`] is set.
    pub fn dot_element(mut self, element: impl IntoElement) -> Self {
        self.dot_element = Some(element.into_any_element());
        self
    }

    /// Changes the colors of the variant and tone.
    pub fn colors(mut self, edit: impl Fn(&mut BadgeColors) + 'static) -> Self {
        self.colors = Some(Box::new(edit));
        self
    }

    fn resolved_colors(&self, dark: bool) -> BadgeColors {
        let (background, border, text) = tone_colors(self.variant, self.tone, dark);
        let dot = if self.variant == BadgeVariant::Solid {
            text
        } else {
            hsla(match self.tone {
                BadgeTone::Neutral => NEUTRAL_400,
                BadgeTone::Success => EMERALD_500,
                BadgeTone::Warning => AMBER_500,
                BadgeTone::Danger => RED_500,
            })
        };
        let mut colors = BadgeColors {
            background,
            border,
            text,
            dot,
        };
        if let Some(edit) = &self.colors {
            edit(&mut colors);
        }
        colors
    }
}

impl ParentElement for Badge {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// EasyUI's spring for the rolling text.
const ROLL: Spring = Spring::new(520., 36., 0.6);
/// 70% of the text's 16px line.
const ROLL_DISTANCE: f32 = 16. * 0.7;

/// The text on screen and the texts leaving it, each with the number of the change that brought it.
struct Roll {
    current: SharedString,
    changes: usize,
    leaving: Vec<(SharedString, usize)>,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The ground, border and text of a variant and tone.
fn tone_colors(variant: BadgeVariant, tone: BadgeTone, dark: bool) -> (Option<Hsla>, Option<Hsla>, Hsla) {
    let pick = |light: Hsla, night: Hsla| if dark { night } else { light };
    match variant {
        BadgeVariant::Soft => {
            let (bg, text) = match tone {
                BadgeTone::Neutral => (
                    pick(hsla(NEUTRAL_100), hsla(NEUTRAL_800)),
                    pick(hsla(NEUTRAL_700), hsla(NEUTRAL_300)),
                ),
                BadgeTone::Success => (
                    pick(hsla(EMERALD_50), hsla(EMERALD_500).opacity(0.1)),
                    pick(hsla(EMERALD_700), hsla(EMERALD_400)),
                ),
                BadgeTone::Warning => (
                    pick(hsla(AMBER_50), hsla(AMBER_500).opacity(0.1)),
                    pick(hsla(AMBER_700), hsla(AMBER_400)),
                ),
                BadgeTone::Danger => (
                    pick(hsla(RED_50), hsla(RED_500).opacity(0.1)),
                    pick(hsla(RED_700), hsla(RED_400)),
                ),
            };
            (Some(bg), None, text)
        }
        BadgeVariant::Solid => {
            let (bg, text) = match tone {
                BadgeTone::Neutral => (
                    pick(hsla(NEUTRAL_900), hsla(WHITE)),
                    pick(hsla(WHITE), hsla(NEUTRAL_900)),
                ),
                BadgeTone::Success => (
                    pick(hsla(EMERALD_600), hsla(EMERALD_500)),
                    pick(hsla(WHITE), hsla(EMERALD_950)),
                ),
                BadgeTone::Warning => (hsla(AMBER_500), hsla(AMBER_950)),
                BadgeTone::Danger => (pick(hsla(RED_600), hsla(RED_500)), pick(hsla(WHITE), hsla(RED_950))),
            };
            (Some(bg), None, text)
        }
        BadgeVariant::Outline => {
            let (border, text) = match tone {
                BadgeTone::Neutral => (
                    pick(hsla(NEUTRAL_200), hsla(NEUTRAL_800)),
                    pick(hsla(NEUTRAL_700), hsla(NEUTRAL_300)),
                ),
                BadgeTone::Success => (
                    pick(hsla(EMERALD_200), hsla(EMERALD_500).opacity(0.3)),
                    pick(hsla(EMERALD_700), hsla(EMERALD_400)),
                ),
                BadgeTone::Warning => (
                    pick(hsla(AMBER_200), hsla(AMBER_500).opacity(0.3)),
                    pick(hsla(AMBER_700), hsla(AMBER_400)),
                ),
                BadgeTone::Danger => (
                    pick(hsla(RED_200), hsla(RED_500).opacity(0.3)),
                    pick(hsla(RED_700), hsla(RED_400)),
                ),
            };
            (None, Some(border), text)
        }
    }
}

/// Tailwind's `animate-ping` `delta` of the way through its 1s: (scale, opacity from the dot's 0.6).
fn ping(delta: f32) -> (f32, f32) {
    let eased = Easing::CubicBezier(0., 0., 0.2, 1.).apply((delta / 0.75).min(1.));
    (1. + eased, 0.6 * (1. - eased))
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let BadgeColors {
            background: bg,
            border,
            text: text_color,
            dot: dot_color,
        } = self.resolved_colors(theme.is_dark());
        let id = self.id;
        let custom = self.dot_element;
        let dot = (self.dot && custom.is_none()).then(|| {
            let ping = self.pulse.then(|| {
                div().absolute().inset_0().child(
                    div().absolute().inset_0().rounded_full().bg(dot_color).with_animation(
                        child_id(&id, "ping"),
                        Tween::new(1., Easing::Linear).animation().repeat(),
                        |ring, delta| {
                            let (scale, opacity) = ping(delta);
                            let grow = px(-3. * (scale - 1.));
                            ring.top(grow).bottom(grow).left(grow).right(grow).opacity(opacity)
                        },
                    ),
                )
            });
            div()
                .relative()
                .flex()
                .flex_none()
                .size_1p5()
                .children(ping)
                .child(div().relative().size_1p5().rounded_full().bg(dot_color))
        });

        let roll = self.text.map(|text| {
            let state = window.use_keyed_state(child_id(&id, "roll"), cx, |_, _| Roll {
                current: text.clone(),
                changes: 0,
                leaving: Vec::new(),
            });
            state.update(cx, |roll, _| {
                if roll.current != text {
                    let old = std::mem::replace(&mut roll.current, text.clone());
                    roll.leaving.push((old, roll.changes));
                    roll.changes += 1;
                }
            });
            let (current, changes, leaving) = {
                let roll = state.read(cx);
                (roll.current.clone(), roll.changes, roll.leaving.clone())
            };
            let key = |change: usize, side: &'static str| {
                ElementId::NamedChild(Arc::new(child_id(&id, side)), change.to_string().into())
            };
            // `initial={false}`: the first text is there from the start.
            let enter = if changes == 0 {
                1.
            } else {
                motion::animate_from(window, cx, key(changes, "enter"), 0., 1., ROLL)
            };
            let mut gone = Vec::new();
            let leaving: Vec<_> = leaving
                .into_iter()
                .map(|(text, change)| {
                    let exit = motion::animate_from(window, cx, key(change, "exit"), 0., 1., ROLL);
                    if exit >= 1. {
                        gone.push(change);
                    }
                    // `mode="popLayout"`: the leaving text no longer takes room.
                    div()
                        .absolute()
                        .left_0()
                        .top(px(1. - ROLL_DISTANCE * exit))
                        .opacity((1. - exit).clamp(0., 1.))
                        .child(text)
                })
                .collect();
            if !gone.is_empty() {
                state.update(cx, |roll, _| roll.leaving.retain(|(_, change)| !gone.contains(change)));
            }
            div()
                .relative()
                .flex()
                .overflow_hidden()
                .py(px(1.))
                .tw_tabular_nums()
                .children(leaving)
                .child(
                    div()
                        .relative()
                        .top(px(ROLL_DISTANCE * (1. - enter)))
                        .opacity(enter.clamp(0., 1.))
                        .child(current),
                )
        });

        let remove = self.on_remove.map(|on_remove| {
            let key = child_id(&id, "remove");
            let pointer = Pointer::of(window, cx, &key);
            let hovered = pointer.hovered;
            let hover = motion::animate(
                window,
                cx,
                child_id(&key, "hover"),
                if hovered { 1. } else { 0. },
                Tween::TAILWIND,
            );
            // A `<button>`: `focus-visible:ring-2 focus-visible:ring-current`, and the page's outline, which wins over
            // `outline-none`; `transition` moves the ring and the outline's color.
            let focus = keyed_focus(window, cx, child_id(&key, "focus"), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            let ring = pressable::css_ring(
                window,
                cx,
                child_id(&key, "ring"),
                focus_visible,
                px(8.),
                2.,
                text_color,
                Some(Tween::TAILWIND),
            );
            let outline = pressable::css_outline(
                window,
                cx,
                child_id(&key, "outline"),
                focus_visible,
                px(8.),
                2.,
                2.,
                theme.indicator_active,
                OutlineTransition::Colors(Tween::TAILWIND, text_color),
            );
            let tint = if theme.is_dark() {
                hsla(WHITE).opacity(0.15)
            } else {
                hsla(0x000000).opacity(0.1)
            };
            let button = div()
                .id(key)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size_4()
                .rounded_full()
                .cursor_pointer()
                .opacity(motion::lerp(0.6, 1., hover))
                .bg(tint.opacity(tint.a * hover))
                .track_focus(&focus)
                .child(Icon::new(IconName::X).size(px(12.)).color(text_color))
                .children(ring)
                .children(outline)
                .on_click(move |event, window, cx| on_remove(event, window, cx));
            pointer.track(button)
        });
        let removable = remove.is_some();

        div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .h_6()
            .items_center()
            .gap_1p5()
            .whitespace_nowrap()
            .rounded_full()
            .border_1()
            .border_color(border.unwrap_or(gpui::transparent_black()))
            .when_some(bg, |badge, bg| badge.bg(bg))
            .pl_2p5()
            .pr(px(if removable { 6. } else { 10. }))
            .tw_text_xs()
            .font_family(theme.font_sans.clone())
            .font_weight(FontWeight::MEDIUM)
            .text_color(text_color)
            .children(dot)
            .children(custom)
            .children(roll)
            .children(self.children)
            .children(remove)
    }
}

#[cfg(test)]
mod tests {
    use gpui::red;

    use super::{Badge, BadgeTone, ping};

    #[test]
    fn the_colors_start_from_the_tone_and_take_the_callers() {
        let plain = Badge::new("b").tone(BadgeTone::Success).resolved_colors(true);
        let edited = Badge::new("b")
            .tone(BadgeTone::Success)
            .colors(|colors| colors.dot = red())
            .resolved_colors(true);
        assert_eq!(edited.dot, red());
        assert_eq!(edited.text, plain.text);
        assert_eq!(edited.background, plain.background);
    }

    #[test]
    fn the_ping_fades_out_at_twice_the_size_by_three_quarters() {
        assert_eq!(ping(0.), (1., 0.6));
        let (scale, opacity) = ping(0.75);
        assert!((scale - 2.).abs() < 1e-4 && opacity.abs() < 1e-4);
        assert_eq!(ping(0.9), ping(0.75));
    }
}
