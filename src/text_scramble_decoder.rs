//! EasyUI's Text Scramble Decoder (<https://easyui.site/components/text-scramble-decoder>).
//!
//! ## EasyUI との違い
//!
//! - 解いている間の文字の光り（`drop-shadow-[0_0_8px_rgba(52,211,153,0.35)]`）は無い（GPUI は文字に影を付けられない）
//! - `tracking-tight`（字の間を詰める）は無い（GPUI に `letter-spacing` が無い）
//! - `prefers-reduced-motion` で解く動きを省く動きは無い

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, App, ElementId, FontWeight, IntoElement, ParentElement, Refineable, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, percentage, prelude::*, px, rgb,
};

use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Tween};
use crate::tailwind::EMERALD_400;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;
use crate::vector;

/// When a [`TextScrambleDecoder`] decodes its text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrambleTrigger {
    /// When it is first drawn, and again when its text changes.
    #[default]
    Mount,
    /// Each time the pointer enters it.
    Hover,
    /// When its replay button, drawn after it, is clicked.
    Manual,
}

const DEFAULT_CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_#@$%&";

/// Text that resolves from scrambled glyphs, left to right, into its own letters.
///
/// It is monospaced, 14px and medium by default; its [`Styled`] methods restyle the text.
///
/// ```no_run
/// use egpui::{ScrambleTrigger, TextScrambleDecoder};
/// # fn view() -> impl gpui::IntoElement {
/// TextScrambleDecoder::new("status", "EASYUI.REGISTRY.SYNCED")
///     .trigger(ScrambleTrigger::Manual)
///     .duration(1000.)
/// # }
/// ```
#[derive(IntoElement)]
pub struct TextScrambleDecoder {
    id: ElementId,
    text: SharedString,
    characters: SharedString,
    duration: f32,
    trigger: ScrambleTrigger,
    replay_label: SharedString,
    style: StyleRefinement,
}

impl TextScrambleDecoder {
    /// Decodes `text` when it is first drawn, in 800ms. `id` keeps the decoding from one frame to the next.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            characters: DEFAULT_CHARACTERS.into(),
            duration: 800.,
            trigger: ScrambleTrigger::default(),
            replay_label: "Replay text decode".into(),
            style: StyleRefinement::default(),
        }
    }

    /// The glyphs shown while a letter is still scrambled.
    pub fn characters(mut self, characters: impl Into<SharedString>) -> Self {
        self.characters = characters.into();
        self
    }

    /// How long decoding takes, in milliseconds.
    pub fn duration(mut self, milliseconds: f32) -> Self {
        self.duration = milliseconds;
        self
    }

    /// When it decodes.
    pub fn trigger(mut self, trigger: ScrambleTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    /// The accessible label of the replay button ([`ScrambleTrigger::Manual`]).
    pub fn replay_label(mut self, label: impl Into<SharedString>) -> Self {
        self.replay_label = label.into();
        self
    }
}

impl Styled for TextScrambleDecoder {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `performance.now()`'s clock: milliseconds since the first decoder was drawn.
static EPOCH: LazyLock<Instant> = LazyLock::new(Instant::now);

fn now_ms() -> f32 {
    EPOCH.elapsed().as_secs_f32() * 1000.
}

type Key = (SharedString, SharedString, u32, ScrambleTrigger);

struct Decoder {
    key: Key,
    run: Option<Run>,
}

struct Run {
    started: f32,
    resolved: Vec<f32>,
}

impl Decoder {
    fn start(&mut self) {
        let chars: Vec<char> = self.key.0.chars().collect();
        let last = chars.len().saturating_sub(1).max(1) as f32;
        let resolved = chars
            .iter()
            .enumerate()
            .map(|(index, c)| {
                if c.is_whitespace() {
                    0.
                } else {
                    0.15 + index as f32 / last * 0.7 + vector::random() * 0.08
                }
            })
            .collect();
        self.run = Some(Run {
            started: now_ms(),
            resolved,
        });
    }

    /// The text to show now, and whether it is still decoding.
    fn frame(&mut self, duration: f32) -> (String, bool) {
        let text = self.key.0.clone();
        let Some(run) = &self.run else {
            return (text.to_string(), false);
        };
        let now = now_ms();
        let progress = ((now - run.started) / duration.max(1.)).min(1.);
        if progress >= 1. {
            self.run = None;
            return (text.to_string(), false);
        }
        let glyphs: Vec<char> = self.key.1.chars().collect();
        let shown = text
            .chars()
            .enumerate()
            .map(|(index, c)| {
                if progress >= run.resolved.get(index).copied().unwrap_or(0.) || glyphs.is_empty() {
                    return c;
                }
                let cadence = ((now + index as f32 * 19.) / 36.).floor() as usize;
                glyphs[(cadence + index * 7) % glyphs.len()]
            })
            .collect();
        (shown, true)
    }
}

impl RenderOnce for TextScrambleDecoder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let key: Key = (
            self.text.clone(),
            self.characters.clone(),
            self.duration.to_bits(),
            self.trigger,
        );
        let trigger = self.trigger;
        let state = window.with_id(self.id.clone(), |window| {
            window.use_keyed_state("decoder", cx, |_, _| {
                let mut decoder = Decoder {
                    key: key.clone(),
                    run: None,
                };
                if trigger == ScrambleTrigger::Mount {
                    decoder.start();
                }
                decoder
            })
        });
        let duration = self.duration;
        let (shown, decoding) = state.update(cx, |decoder, _| {
            if decoder.key != key {
                decoder.key = key;
                decoder.run = None;
                if trigger == ScrambleTrigger::Mount {
                    decoder.start();
                }
            }
            decoder.frame(duration)
        });
        if decoding {
            window.request_animation_frame();
        }
        // `transition-colors duration-150`.
        let tint = window.with_id(self.id.clone(), |window| {
            motion::animate(
                window,
                cx,
                "tint",
                if decoding { 1. } else { 0. },
                Tween::new(0.15, Easing::CubicBezier(0.4, 0., 0.2, 1.)),
            )
        });
        let emerald = rgb(EMERALD_400);

        let mut text = div()
            .id(self.id.clone())
            .font_family(theme.font_mono.clone())
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(motion::mix(theme.text_primary, emerald, tint))
            .child(shown);
        text.style().refine(&self.style);
        if trigger == ScrambleTrigger::Hover {
            let state = state.clone();
            text = text.on_hover(move |hovered, _, cx| {
                if *hovered {
                    state.update(cx, |decoder, cx| {
                        decoder.start();
                        cx.notify();
                    });
                }
            });
        }
        if trigger != ScrambleTrigger::Manual {
            return text.into_any_element();
        }

        let hovered = window.with_id(self.id.clone(), |window| {
            window.use_keyed_state("hovered", cx, |_, _| false)
        });
        let is_hovered = *hovered.read(cx) && !decoding;
        let icon_color = if decoding {
            emerald.into()
        } else if is_hovered {
            theme.text_primary
        } else {
            theme.text_subtle
        };
        let icon = Icon::new(IconName::RefreshCw).size(px(14.)).color(icon_color);
        let icon = if decoding {
            icon.with_animation(
                "spin",
                Animation::new(Duration::from_secs(1)).repeat(),
                |icon, delta| icon.rotate(percentage(delta)),
            )
            .into_any_element()
        } else {
            icon.into_any_element()
        };
        let mut button = div()
            .id(vector::child_id(&self.id, "replay"))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_7()
            .rounded(theme.rounded_lg())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .child(icon);
        if decoding {
            button = button.opacity(0.5);
        } else {
            let state = state.clone();
            button = button
                .cursor_pointer()
                .hover(|button| button.border_color(theme.border_hover).bg(theme.surface_raised))
                .on_hover(move |hover, _, cx| {
                    hovered.update(cx, |hovered, cx| {
                        *hovered = *hover;
                        cx.notify();
                    })
                })
                .on_click(move |_, _, cx| {
                    state.update(cx, |decoder, cx| {
                        decoder.start();
                        cx.notify();
                    });
                });
        }

        div()
            .flex()
            .items_center()
            .gap_2p5()
            .child(text)
            .child(button)
            .into_any_element()
    }
}
