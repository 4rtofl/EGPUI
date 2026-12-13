//! CSS's `truncate` (`overflow: hidden; text-overflow: ellipsis; white-space: nowrap`) for a text whose box takes its
//! width from the layout.

use gpui::{App, Div, ElementId, Pixels, SharedString, Window, canvas, div, prelude::*};

/// `text` cut with "…" at the width its box gets, as CSS's `truncate` does. GPUI 0.2.2 lays a `nowrap` text out once,
/// at the width the first layout pass offers it, so a text whose box takes its width from flex (`flex_1`, `w_full`,
/// a `min_w_0` item that shrinks) is cut without "…"; this keeps the box's width from the last frame under `id` and
/// lays the text out at that width, drawing the view again when the width changes. Give the box its width and
/// `min_w_0`. A text with a width of its own (`w(px(..))`, `max_w`) needs none of this: GPUI's `truncate()` cuts it.
pub(crate) fn truncated(id: ElementId, text: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> Div {
    let width = window.use_keyed_state(
        ElementId::NamedChild(Box::new(id), "width".into()),
        cx,
        |_, _| None::<Pixels>,
    );
    let known = *width.read(cx);
    let text = text.into();
    div()
        .relative()
        .min_w_0()
        .overflow_hidden()
        .child(
            canvas(
                move |bounds, _, cx| {
                    if known != Some(bounds.size.width) {
                        width.update(cx, |width, cx| {
                            *width = Some(bounds.size.width);
                            cx.notify();
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .child(match known {
            Some(width) => div().w(width).truncate().child(text),
            None => div().whitespace_nowrap().child(text),
        })
}
