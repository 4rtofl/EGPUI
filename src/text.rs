//! Text set as CSS sets it where GPUI 0.2.2's own text cannot: letter spacing (`letter-spacing`, Tailwind's
//! `tracking-*`), and rows of text of different sizes on one baseline (`items-baseline`).
//!
//! # Letter spacing
//!
//! [`TrackedText`] is one line of text with CSS's `letter-spacing`: its font, size, weight, features, line height and
//! color come from the text style, as for plain text.
//!
//! ```no_run
//! use egpui::text::TrackedText;
//! use gpui::{ParentElement, Styled, div, px};
//! // `text-[22px] font-semibold tracking-[-0.03em]`
//! div()
//!     .text_size(px(22.))
//!     .font_weight(gpui::FontWeight::SEMIBOLD)
//!     .child(TrackedText::new("37.2%", -0.03));
//! ```
//!
//! # Baselines
//!
//! GPUI's text gives taffy no baseline, so `items_baseline()` lines the items' bottoms up. To put text of different
//! sizes on one baseline, lay the row out with `items_start()` and give each item the top margin
//! [`baseline_margins`] works out from where each item's baseline is ([`baseline`], [`mono_baseline`]):
//!
//! ```no_run
//! use egpui::text::{baseline, baseline_margins};
//! use gpui::{ParentElement, Styled, div, px};
//! // `flex items-baseline`: a 22px number on a 33px line and 13px words on a 19.5px line.
//! let [number, words] = baseline_margins([baseline(22., 33.), baseline(13., 19.5)]);
//! div()
//!     .flex()
//!     .items_start()
//!     .child(div().mt(number).text_size(px(22.)).line_height(px(33.)).child("37.2%"))
//!     .child(div().mt(words).text_size(px(13.)).line_height(px(19.5)).child("overall conversion"));
//! ```

use std::sync::Arc;

use gpui::{
    App, Bounds, Div, Element, ElementId, FontFeatures, FontId, GlobalElementId, GlyphId, Hsla, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, Point, SharedString, Styled, TextRun, Window, div, point, px, size,
};

/* ------------------------------ letter spacing ------------------------------ */

/// One line of text with CSS's `letter-spacing` (Tailwind's `tracking-*`) after each character, the last one too,
/// as Chrome puts it. The font, size, weight, features, line height and color come from the text style, as for
/// plain text; the element is as wide as the spaced line and as tall as the line height, and does not wrap.
///
/// GPUI 0.2.2's text has no letter spacing. The line is shaped whole, so the font's kerning stays, and each glyph
/// is painted after the spacing of the characters before it. The common ligatures (`liga`, `clig`) are turned off
/// while the spacing is not 0, as Chrome turns them off. A `div` per character would not do: GPUI rounds the width
/// of a text up to a whole pixel, which adds up along the characters (about 3.7px over 7 characters).
///
/// Underlines, strikethroughs and the text's background are not painted.
pub struct TrackedText {
    text: SharedString,
    spacing: Spacing,
}

/// How far apart [`TrackedText`] spaces its characters.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spacing {
    /// A fraction of the font size (`tracking-[-0.03em]`).
    Em(f32),
    /// Pixels (`tracking-[0.1px]`).
    Px(Pixels),
}

impl TrackedText {
    /// `text` with `em` of the font size after each character: `tracking-tight` is -0.025, `tracking-[0.18em]` is
    /// 0.18.
    pub fn new(text: impl Into<SharedString>, em: f32) -> Self {
        Self {
            text: text.into(),
            spacing: Spacing::Em(em),
        }
    }

    /// `text` with `spacing` pixels after each character (`tracking-[0.1px]`).
    pub fn px(text: impl Into<SharedString>, spacing: Pixels) -> Self {
        Self {
            text: text.into(),
            spacing: Spacing::Px(spacing),
        }
    }
}

/// A flex `div` with text `size` px high, holding a [`TrackedText`] of `text` with `em` of the size after each
/// character: the font, weight, color and the like are set on the `div`, and other children can follow the text.
pub(crate) fn tracked(text: &str, size: f32, em: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .text_size(px(size))
        .child(TrackedText::new(text.to_string(), em))
}

impl IntoElement for TrackedText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TrackedText {
    /// The shaped line and the line height.
    type RequestLayoutState = (TrackedLine, Pixels);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        // As GPUI's own text takes it, not rounded.
        let line_height = style.line_height.to_pixels(font_size.into(), window.rem_size());
        let spacing = match self.spacing {
            Spacing::Em(em) => font_size * em,
            Spacing::Px(spacing) => spacing,
        };
        let line = TrackedLine::shape(
            window,
            self.text.clone(),
            font_size,
            style.to_run(self.text.len()),
            spacing,
        );
        let layout = gpui::Style {
            size: size(line.width.into(), line_height.into()),
            flex_shrink: 0.,
            ..Default::default()
        };
        (window.request_layout(layout, [], cx), (line, line_height))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (line, line_height): &mut Self::RequestLayoutState,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let color = window.text_style().color;
        line.paint(bounds.origin, *line_height, color, window);
    }
}

/// A line of text shaped with CSS's `letter-spacing`, as [`TrackedText`] lays it out and paints it, to measure and
/// paint where an element cannot be laid out (on a `canvas`, in a 3D scene, broken into lines).
#[derive(Clone, Debug, Default)]
pub struct TrackedLine {
    /// Each glyph, at its x with the spacing of the characters before it.
    pub glyphs: Vec<TrackedGlyph>,
    /// Where each character starts, with the spacing of the characters before it, and last where the line ends,
    /// with the spacing after its last character.
    pub starts: Vec<Pixels>,
    /// The width with the spacing, the last character's too.
    pub width: Pixels,
    /// The font's ascent at the size.
    pub ascent: Pixels,
    /// The font's descent at the size.
    pub descent: Pixels,
    /// The size the line was shaped at.
    pub font_size: Pixels,
}

/// A glyph of a [`TrackedLine`].
#[derive(Clone, Copy, Debug)]
pub struct TrackedGlyph {
    /// The font it is drawn from (a fallback font for a character the line's font does not have).
    pub font_id: FontId,
    /// The glyph in that font.
    pub id: GlyphId,
    /// Whether it is an emoji, painted in its own colors.
    pub is_emoji: bool,
    /// The character (counted from 0) the glyph starts at.
    pub char_index: usize,
    /// Its place from the line's start on the baseline, with the spacing of the characters before it.
    pub position: Point<Pixels>,
}

impl TrackedLine {
    /// Shapes `text` in `run`'s font (its length is taken from `text`) at `font_size`, with `spacing` after each
    /// character.
    pub fn shape(
        window: &mut Window,
        text: SharedString,
        font_size: Pixels,
        mut run: TextRun,
        spacing: Pixels,
    ) -> Self {
        if text.is_empty() {
            return Self {
                starts: vec![px(0.)],
                font_size,
                ..Default::default()
            };
        }
        if spacing != px(0.) {
            run.font.features = without_common_ligatures(&run.font.features);
        }
        run.len = text.len();
        let line = window.text_system().shape_line(text.clone(), font_size, &[run], None);
        let char_bytes: Vec<usize> = text.char_indices().map(|(byte, _)| byte).collect();
        let starts = char_bytes
            .iter()
            .enumerate()
            .map(|(index, &byte)| line.x_for_index(byte) + spacing * index as f32)
            .chain([line.width + spacing * char_bytes.len() as f32])
            .collect();
        let glyphs = line
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
            .map(|(font_id, glyph)| {
                let char_index = char_index_at(&char_bytes, glyph.index);
                TrackedGlyph {
                    font_id,
                    id: glyph.id,
                    is_emoji: glyph.is_emoji,
                    char_index,
                    position: point(glyph.position.x + spacing * char_index as f32, glyph.position.y),
                }
            })
            .collect();
        Self {
            glyphs,
            starts,
            width: line.width + spacing * char_bytes.len() as f32,
            ascent: line.ascent,
            descent: line.descent,
            font_size,
        }
    }

    /// Where the baseline is in a line box `line_height` high, as GPUI puts it: the space the line's ascent and
    /// descent leave split above and below.
    pub fn baseline_in(&self, line_height: Pixels) -> Pixels {
        (line_height - self.ascent - self.descent) / 2. + self.ascent
    }

    /// Paints the line in a line box `line_height` high whose top left corner is `origin`.
    pub fn paint(&self, origin: Point<Pixels>, line_height: Pixels, color: Hsla, window: &mut Window) {
        self.paint_on_baseline(point(origin.x, origin.y + self.baseline_in(line_height)), color, window);
    }

    /// Paints the line with its start on the baseline at `origin`.
    pub fn paint_on_baseline(&self, origin: Point<Pixels>, color: Hsla, window: &mut Window) {
        self.paint_glyphs(origin, color, window, |_| true);
    }

    /// Paints the glyphs `keep` takes, the line's start on the baseline at `origin`.
    pub fn paint_glyphs(
        &self,
        origin: Point<Pixels>,
        color: Hsla,
        window: &mut Window,
        keep: impl Fn(&TrackedGlyph) -> bool,
    ) {
        for glyph in self.glyphs.iter().filter(|glyph| keep(glyph)) {
            let at = origin + glyph.position;
            let _ = if glyph.is_emoji {
                window.paint_emoji(at, glyph.font_id, glyph.id, self.font_size)
            } else if color.a > 0. {
                window.paint_glyph(at, glyph.font_id, glyph.id, self.font_size, color)
            } else {
                Ok(())
            };
        }
    }
}

/// The character (counted from 0) that starts at or holds the byte `index`, given where each character starts.
fn char_index_at(char_bytes: &[usize], index: usize) -> usize {
    char_bytes.partition_point(|&byte| byte <= index).saturating_sub(1)
}

/// `features` with the common ligatures (`liga`, `clig`) turned off, unless they are set: Chrome turns them off where
/// the letter spacing is not 0.
fn without_common_ligatures(features: &FontFeatures) -> FontFeatures {
    let mut list = features.tag_value_list().to_vec();
    for tag in ["liga", "clig"] {
        if !list.iter().any(|(set, _)| set == tag) {
            list.push((tag.into(), 0));
        }
    }
    FontFeatures(Arc::new(list))
}

/* --------------------------------- baselines -------------------------------- */

/// How far below the top of its line box a line of Geist (the theme's `font_sans`) has its baseline, given its font
/// size and line height in pixels: half the line height plus 0.355 em, as Geist's ascent is 1.005 em and its descent
/// 0.295 em. Chrome and GPUI both put the space the ascent and descent leave half above and half below.
pub fn baseline(font_size: f32, line_height: f32) -> f32 {
    line_height / 2. + (1.005 - 0.295) / 2. * font_size
}

/// [`baseline`] for JetBrains Mono (the theme's `font_mono`), whose ascent is 1.02 em and descent 0.3 em: half the
/// line height plus 0.36 em.
pub fn mono_baseline(font_size: f32, line_height: f32) -> f32 {
    line_height / 2. + (1.02 - 0.3) / 2. * font_size
}

/// The top margins that put the baselines of a row's items on one line, as CSS's `items-baseline` does, given how
/// far below each item's top its first baseline is ([`baseline`]). GPUI's text gives taffy no baseline, so
/// `items_baseline()` lines the items' bottoms up instead: lay the row out with `items_start()` and these margins.
pub fn baseline_margins<const N: usize>(baselines: [f32; N]) -> [Pixels; N] {
    let top = baselines.iter().copied().fold(0., f32::max);
    baselines.map(|b| px(top - b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glyph_belongs_to_the_character_it_starts_at() {
        // "aé b": `é` takes two bytes.
        let char_bytes = [0, 1, 3, 4];
        assert_eq!(char_index_at(&char_bytes, 0), 0);
        assert_eq!(char_index_at(&char_bytes, 1), 1);
        assert_eq!(char_index_at(&char_bytes, 3), 2);
        assert_eq!(char_index_at(&char_bytes, 4), 3);
        // A byte inside a character belongs to it.
        assert_eq!(char_index_at(&char_bytes, 2), 1);
    }

    #[test]
    fn ligatures_are_turned_off_unless_set() {
        let set = FontFeatures(Arc::new(vec![("tnum".into(), 1), ("liga".into(), 1)]));
        let features = without_common_ligatures(&set);
        assert_eq!(
            features.tag_value_list(),
            &[("tnum".into(), 1), ("liga".into(), 1), ("clig".into(), 0)]
        );
    }

    #[test]
    fn baselines_line_up_on_the_lowest() {
        // `text-[22px]` and `text-[13px]` with `line-height: 1.5`, as in EasyUI's Funnel Chart: easyui.site draws
        // the smaller text's content box 9px lower (79.8 and 88.8, the ascents 22.11 and 13.07 apart). Their line
        // boxes, 2.2 and 1.3 above the content boxes, are 9.945 apart.
        let [number, words] = baseline_margins([baseline(22., 33.), baseline(13., 19.5)]);
        assert_eq!(number, px(0.));
        assert!((f32::from(words) - 9.945).abs() < 1e-4, "{words:?}");
        assert!((mono_baseline(10., 15.) - baseline(10., 15.) - 0.05).abs() < 1e-5);
    }
}
