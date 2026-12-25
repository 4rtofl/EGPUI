// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! CSS's `truncate` (`overflow: hidden; text-overflow: ellipsis; white-space: nowrap`) for a text whose box takes its
//! width from the layout.
//!
//! GPUI 0.2.2 measured a `nowrap` text once, at the width the first layout pass offered it (the whole line, while the
//! layout asked for the content's width), and kept that line (`elements/text.rs`): a text whose box takes its width from
//! flex (a `min_w_0` item that shrinks, `flex_1`, a `w_full` box in one) was cut by the box without "…".
//! [`TruncatedText`] lays its line out after the layout, at the width it got. GPUI 0.3.0 measures such a text again at
//! another width, so its own `truncate()` may do; `TruncatedText` is kept as it was.

use gpui::{
    App, AvailableSpace, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    SharedString, Style, Styled, TruncateFrom, Window, WrappedLine, div, prelude::*, size,
};

/// `text` in one line, cut with "…" at the width its box gets, as CSS's `truncate` does: a `min_w_0` box that hides
/// what overflows it, with a [`TruncatedText`] in it. Give the box its width (`flex_1`, `w_full`, a `w`).
pub(crate) fn truncated(text: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .child(TruncatedText::new(text))
}

/// A line of text as wide as the line, or as its box when the box is narrower, where it ends in "…". Put it in a box
/// that hides what overflows it (GPUI's `truncate()`, or [`truncated`]) in place of the text. The line takes the text
/// style of its box. For a line with letter spacing, use [`TrackedText::truncate`](crate::text::TrackedText::truncate).
pub(crate) struct TruncatedText {
    text: SharedString,
}

impl TruncatedText {
    pub(crate) fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

/// The font size and the line height of the text style of the window's current element.
fn metrics(window: &Window) -> (Pixels, Pixels) {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let line_height = style.line_height.to_pixels(font_size.into(), window.rem_size());
    (font_size, line_height)
}

/// The width the line takes where the layout offers it `available`: as much of the line as fits, and the whole line
/// when the layout asks for the content's width (a text that does not wrap is as narrow as its line; the `min_w_0` box
/// around it shrinks).
fn width_in(line: Pixels, available: AvailableSpace) -> Pixels {
    match available {
        AvailableSpace::Definite(available) => line.min(available),
        AvailableSpace::MinContent | AvailableSpace::MaxContent => line,
    }
}

impl Element for TruncatedText {
    /// The width of the whole line, as GPUI lays it out.
    type RequestLayoutState = Pixels;
    type PrepaintState = Option<(WrappedLine, Pixels)>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, Pixels) {
        let (font_size, line_height) = metrics(window);
        let run = window.text_style().to_run(self.text.len());
        let whole = window
            .text_system()
            .shape_line(self.text.clone(), font_size, &[run], None)
            .width;
        let line = whole.ceil();
        let layout = window.request_measured_layout(Style::default(), move |known, available, _, _| {
            size(
                known.width.unwrap_or_else(|| width_in(line, available.width)),
                known.height.unwrap_or(line_height),
            )
        });
        (layout, whole)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        whole: &mut Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (font_size, line_height) = metrics(window);
        let style = window.text_style();
        let mut runs = vec![style.to_run(self.text.len())];
        // GPUI's `truncate_line` adds up the widths of the characters, without the kerning of the laid out line, so it
        // finds a line that just fits too wide: only a line wider than its box is cut.
        let text = if *whole <= bounds.size.width {
            self.text.clone()
        } else {
            let (text, cut) = cx.text_system().line_wrapper(style.font(), font_size).truncate_line(
                self.text.clone(),
                bounds.size.width,
                "…",
                &runs,
                TruncateFrom::End,
            );
            runs = cut.into_owned();
            text
        };
        let line = window
            .text_system()
            .shape_text(text, font_size, &runs, None, None)
            .ok()?
            .into_iter()
            .next()?;
        Some((line, line_height))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Pixels,
        line: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((line, line_height)) = line else {
            return;
        };
        let align = window.text_style().text_align;
        line.paint_background(bounds.origin, *line_height, align, Some(bounds), window, cx)
            .ok();
        line.paint(bounds.origin, *line_height, align, Some(bounds), window, cx)
            .ok();
    }
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::*;

    // The width decides where "…" comes: easy to break unseen.
    #[test]
    fn the_line_is_as_wide_as_the_box_offers() {
        assert_eq!(width_in(px(120.), AvailableSpace::MaxContent), px(120.));
        assert_eq!(width_in(px(120.), AvailableSpace::Definite(px(80.))), px(80.));
        assert_eq!(width_in(px(60.), AvailableSpace::Definite(px(80.))), px(60.));
        assert_eq!(width_in(px(120.), AvailableSpace::MinContent), px(120.));
    }
}
