//! easyui.site's scrollbar: `src/styles/index.css`'s `::-webkit-scrollbar`, which Chrome puts at the end of every box
//! that scrolls and overflows. GPUI draws no scrollbar of its own.
//!
//! A scrolling box shows it like this, in a `relative` parent of the box's size:
//!
//! ```ignore
//! let shown = Scrollbar::shown(&scroll, true);
//! div()
//!     .relative()
//!     .child(scrolling_box.when(shown, |list| list.pr(px(scrollbar::WIDTH))))
//!     .when(shown, |parent| parent.child(Scrollbar::new(id.clone(), &scroll, true)))
//!     .child(scrollbar::watch_overflow(id, &scroll, true, shown, window, cx))
//! ```

use gpui::{
    App, Bounds, ElementId, FillOptions, FillRule, HitboxBehavior, Hsla, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PathBuilder, PathStyle, Pixels, Point, ScrollHandle, Window, canvas, div, point, prelude::*, px,
};
use std::sync::Arc;

use crate::layout;
use crate::theme::ActiveTheme;

/// How thick easyui.site's scrollbars are: `::-webkit-scrollbar { width: 6px; height: 6px }`. Chrome takes it from the
/// box's content: the box's content is this much narrower (or lower) while the bar is shown.
pub const WIDTH: f32 = 6.;

/// easyui.site's scrollbar for the box behind `scroll`: a track of `--bg` [`WIDTH`] px thick, with a fully rounded
/// thumb of `--border` (`--border-hover` under the pointer, and while dragged). The thumb is as long as the track's
/// share that the box shows ([`thumb`]), and can be dragged; a press on the track pages toward the press, by 87.5% of
/// the box as Page Up and Page Down do. As in Chrome, a press on the bar leaves the focus where it was (a text field
/// that blurs on a press outside it gets it back).
///
/// It lays itself over the last [`WIDTH`] px of its parent (along the right edge, or the bottom edge when not
/// `vertical`), as long as the parent: put it in a `relative` parent of the scrolling box's size while
/// [`Scrollbar::shown`]. The content behind `scroll` is the track's length plus the scroll's `max_offset`.
#[derive(IntoElement)]
pub struct Scrollbar {
    id: ElementId,
    scroll: ScrollHandle,
    vertical: bool,
    start_corner: Pixels,
    end_corner: Pixels,
    colors: Option<(Hsla, Hsla, Hsla)>,
    min_thumb: f32,
}

impl Scrollbar {
    /// The bar of the box behind `scroll`, along its right edge (`vertical`) or its bottom edge; `id` keys its
    /// drag.
    pub fn new(id: ElementId, scroll: &ScrollHandle, vertical: bool) -> Self {
        Self {
            id,
            scroll: scroll.clone(),
            vertical,
            start_corner: px(0.),
            end_corner: px(0.),
            colors: None,
            min_thumb: WIDTH,
        }
    }

    /// The radius of the box's corner at the start of the track (its top right, or its bottom left when not
    /// `vertical`), which the box's `overflow: hidden` and `border-radius` cut the track and the thumb by. GPUI's
    /// `overflow_hidden` cuts only to the box's rectangle, so the bar cuts itself.
    pub fn corner(mut self, radius: Pixels) -> Self {
        self.start_corner = radius;
        self
    }

    /// The radius of the box's corner at the end of the track (its bottom right), as [`Scrollbar::corner`].
    pub fn end_corner(mut self, radius: Pixels) -> Self {
        self.end_corner = radius;
        self
    }

    /// The colors of the track, of the thumb, and of the thumb under the pointer or while dragged, in place of
    /// `--bg`, `--border` and `--border-hover`.
    pub fn colors(mut self, track: Hsla, thumb: Hsla, thumb_hover: Hsla) -> Self {
        self.colors = Some((track, thumb, thumb_hover));
        self
    }

    /// The shortest the thumb gets, [`WIDTH`] by default.
    pub fn min_thumb(mut self, length: f32) -> Self {
        self.min_thumb = length;
        self
    }

    /// Whether the box behind `scroll` overflows (as its last layout found), so that Chrome gives it a scrollbar.
    pub fn shown(scroll: &ScrollHandle, vertical: bool) -> bool {
        let max = scroll.max_offset();
        (if vertical { max.y } else { max.x }) > px(0.5)
    }
}

/// An empty element to put after a scrolling box, which draws the view again when the box starts or stops
/// overflowing (`drawn` tells whether its [`Scrollbar`] is drawn this frame), so that the view adds the scrollbar or
/// takes it away. The box knows whether it overflows only after its layout; `id` keys the state that draws the view
/// again.
pub fn watch_overflow(
    id: ElementId,
    scroll: &ScrollHandle,
    vertical: bool,
    drawn: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let redraw = window.use_keyed_state(ElementId::NamedChild(Arc::new(id), "overflow".into()), cx, |_, _| ());
    let scroll = scroll.clone();
    layout::write_bounds(&redraw, move |_, _| Scrollbar::shown(&scroll, vertical) != drawn)
}

/// Where a scrollbar's thumb lies along a track `track` long, for content `max` longer than the track, scrolled `at`
/// along it: its start and its length. Chrome makes the thumb the track's share that the box shows (the track's
/// length squared over the content's), and no shorter than `shortest`, which is how thick the bar is
/// in Chrome.
pub(crate) fn thumb(shortest: f32, track: f32, max: f32, at: f32) -> (f32, f32) {
    if track <= 0. || max <= 0. {
        return (0., track.max(0.));
    }
    let length = (track * track / (track + max)).clamp(shortest.min(track), track);
    let start = (track - length) * (at / max).clamp(0., 1.);
    (start, length)
}

/// Where the content is scrolled to when the thumb, pressed at `from` with the content scrolled `scrolled`, is
/// dragged to `pointer` (all along the track): the thumb follows the pointer, its free room standing for `max`.
pub(crate) fn dragged(from: f32, scrolled: f32, pointer: f32, track: f32, length: f32, max: f32) -> f32 {
    let room = (track - length).max(1.);
    (scrolled + (pointer - from) * max / room).clamp(0., max)
}

/// Where a press on the track at `pointer` (from the track's start) scrolls the content to: a page of 87.5% of the
/// track toward the press, from `at`, for a thumb starting at `start`.
pub(crate) fn paged(at: f32, start: f32, pointer: f32, track: f32, max: f32) -> f32 {
    let page = track * 0.875;
    let next = if pointer < start { at - page } else { at + page };
    next.clamp(0., max)
}

#[derive(Clone, Copy, Default)]
struct Drag {
    /// The pointer and the scroll along the track when the thumb was pressed.
    from: Option<(f32, f32)>,
}

fn set_along(scroll: &ScrollHandle, vertical: bool, at: f32) {
    let offset = scroll.offset();
    scroll.set_offset(if vertical {
        point(offset.x, px(-at))
    } else {
        point(px(-at), offset.y)
    });
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (track_color, thumb_color, thumb_hover) =
            self.colors.unwrap_or((theme.bg, theme.border, theme.border_hover));
        let min_thumb = self.min_thumb;
        let drag = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "drag".into()),
            cx,
            |_, _| Drag::default(),
        );
        let Self {
            scroll,
            vertical,
            start_corner,
            end_corner,
            ..
        } = self;
        let bar = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                let along = move |p: Point<Pixels>| f32::from(if vertical { p.y } else { p.x });
                let max = f32::from(if vertical {
                    scroll.max_offset().y
                } else {
                    scroll.max_offset().x
                });
                if max <= 0. {
                    return;
                }
                let origin = along(bounds.origin);
                let track = f32::from(if vertical {
                    bounds.size.height
                } else {
                    bounds.size.width
                });
                let at = -along(scroll.offset());
                let (start, length) = thumb(min_thumb, track, max, at);
                let thumb = if vertical {
                    Bounds::new(
                        point(bounds.origin.x, bounds.origin.y + px(start)),
                        gpui::size(bounds.size.width, px(length)),
                    )
                } else {
                    Bounds::new(
                        point(bounds.origin.x + px(start), bounds.origin.y),
                        gpui::size(px(length), bounds.size.height),
                    )
                };
                let dragging = drag.read(cx).from.is_some();
                let hovered = dragging || (hitbox.is_hovered(window) && thumb.contains(&window.mouse_position()));
                let corners = (f32::from(start_corner), f32::from(end_corner));
                let focused = window.focused(cx);
                fill(window, &clipped_bar(bounds, bounds, 0., corners, vertical), track_color);
                fill(
                    window,
                    &clipped_bar(thumb, bounds, WIDTH / 2., corners, vertical),
                    if hovered { thumb_hover } else { thumb_color },
                );

                // The thumb's color follows the pointer.
                let over = hitbox.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                    if phase.bubble()
                        && !dragging
                        && hovered != (over.is_hovered(window) && thumb.contains(&event.position))
                    {
                        window.refresh();
                    }
                });
                let press = hitbox.clone();
                let handle = scroll.clone();
                let state = drag.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if !phase.bubble() || event.button != MouseButton::Left || !press.is_hovered(window) {
                        return;
                    }
                    if let Some(focused) = focused.as_ref().filter(|focused| !focused.is_focused(window)) {
                        window.focus(focused, cx);
                    }
                    let pointer = along(event.position);
                    if thumb.contains(&event.position) {
                        state.update(cx, |drag, _| drag.from = Some((pointer, at)));
                    } else {
                        set_along(&handle, vertical, paged(at, start, pointer - origin, track, max));
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    window.refresh();
                });
                if let Some((from, scrolled)) = drag.read(cx).from {
                    let handle = scroll.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                        if phase.capture() {
                            let next = dragged(from, scrolled, along(event.position), track, length, max);
                            set_along(&handle, vertical, next);
                            window.refresh();
                        }
                    });
                    let state = drag.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase.capture() && event.button == MouseButton::Left {
                            state.update(cx, |drag, _| drag.from = None);
                            window.refresh();
                        }
                    });
                }
            },
        )
        .size_full();
        let edge = div().absolute().right_0().bottom_0().child(bar);
        if vertical {
            edge.top_0().w(px(WIDTH))
        } else {
            edge.left_0().h(px(WIDTH))
        }
    }
}

/// Fills the polygon `points` (window pixels) with `color`.
fn fill(window: &mut Window, points: &[(f32, f32)], color: Hsla) {
    if color.a <= 0. || points.len() < 3 {
        return;
    }
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
        fill_rule: FillRule::NonZero,
    }));
    let points: Vec<_> = points.iter().map(|&(x, y)| point(px(x), px(y))).collect();
    builder.add_polygon(&points, true);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// The outline of `bar` (rounded by `round` at its ends) inside `track`, whose corners on the outer edge are rounded
/// by `corners` (at the track's start and at its end), as the scrolling box's `overflow: hidden` rounds it: a polygon
/// in window pixels.
fn clipped_bar(
    bar: Bounds<Pixels>,
    track: Bounds<Pixels>,
    round: f32,
    corners: (f32, f32),
    vertical: bool,
) -> Vec<(f32, f32)> {
    // Work along the bar (`a`) and across it (`b`, toward the box's outer edge).
    let (a0, a1, b0, b1) = if vertical {
        (
            f32::from(bar.top()),
            f32::from(bar.bottom()),
            f32::from(bar.left()),
            f32::from(bar.right()),
        )
    } else {
        (
            f32::from(bar.left()),
            f32::from(bar.right()),
            f32::from(bar.top()),
            f32::from(bar.bottom()),
        )
    };
    let (track_start, track_end, outer) = if vertical {
        (
            f32::from(track.top()),
            f32::from(track.bottom()),
            f32::from(track.right()),
        )
    } else {
        (
            f32::from(track.left()),
            f32::from(track.right()),
            f32::from(track.bottom()),
        )
    };
    let (start_corner, end_corner) = corners;
    let middle = (b0 + b1) / 2.;
    let half = (b1 - b0) / 2.;
    // How far toward the outer edge a corner of `radius` lets the bar reach, `d` before the corner's end.
    let reach = |radius: f32, d: f32| outer - radius + (radius * radius - d * d).max(0.).sqrt();
    // How far across the bar reaches at `a`: its rounded ends, and the box's rounded corners.
    let span = |a: f32| -> (f32, f32) {
        let end = round.min((a1 - a0) / 2.);
        let from_end = (a - a0).min(a1 - a);
        let (mut low, mut high) = if end > 0. && from_end < end {
            let d = end - from_end;
            let w = (end * end - d * d).max(0.).sqrt() * half / end;
            (middle - w, middle + w)
        } else {
            (b0, b1)
        };
        if start_corner > 0. && a < track_start + start_corner {
            high = high.min(reach(start_corner, track_start + start_corner - a));
        }
        if end_corner > 0. && a > track_end - end_corner {
            high = high.min(reach(end_corner, a - (track_end - end_corner)));
        }
        low = low.min(high);
        (low, high)
    };
    let steps = ((a1 - a0) / 0.25).ceil().max(1.) as usize;
    let samples: Vec<(f32, (f32, f32))> = (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / steps as f32;
            (a, span(a))
        })
        .collect();
    let mut points: Vec<(f32, f32)> = samples.iter().map(|&(a, (low, _))| (a, low)).collect();
    points.extend(samples.iter().rev().map(|&(a, (_, high))| (a, high)));
    if vertical {
        points.into_iter().map(|(a, b)| (b, a)).collect()
    } else {
        points
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_is_the_share_of_the_box_shown() {
        // Data Table's demo on easyui.site: a 520px box over 12 rows of 62.9px under a 45px header; Chrome drew a
        // thumb 338px long.
        let content = 45. + 12. * 62.9;
        let (start, length) = thumb(WIDTH, 520., content - 520., 0.);
        assert_eq!(start, 0.);
        assert!((length - 338.).abs() < 1.);
        // Scrolled to the end, the thumb reaches the end of the track.
        let (start, length) = thumb(WIDTH, 520., content - 520., content - 520.);
        assert!((start + length - 520.).abs() < 0.01);
        // Nothing to scroll: the thumb fills the track.
        assert_eq!(thumb(WIDTH, 520., 0., 0.), (0., 520.));
        // Never shorter than the bar is thick.
        assert_eq!(thumb(WIDTH, 100., 100_000., 0.).1, WIDTH);
    }

    // Dragging the thumb over its whole free room scrolls the whole content; a press pages toward itself.
    #[test]
    fn a_drag_and_a_press_on_the_track_scroll_as_in_chrome() {
        let (track, max) = (200., 600.);
        let (_, length) = thumb(WIDTH, track, max, 0.);
        assert_eq!(dragged(10., 0., 10. + (track - length), track, length, max), max);
        assert_eq!(dragged(10., 300., 10., track, length, max), 300.);
        assert_eq!(dragged(10., 300., -500., track, length, max), 0.);
        assert_eq!(paged(100., 20., 150., track, max), 275.);
        assert_eq!(paged(100., 20., 5., track, max), 0.);
    }

    // The corner at the track's end cuts the bar's outer side there, as the box's rounded corner does.
    #[test]
    fn a_rounded_corner_cuts_the_bar() {
        let track = Bounds::new(point(px(94.), px(0.)), gpui::size(px(6.), px(100.)));
        let points = clipped_bar(track, track, 0., (0., 10.), true);
        let reach_at = |y: f32| {
            points
                .iter()
                .filter(|&&(_, py)| (py - y).abs() < 0.13)
                .map(|&(x, _)| x)
                .fold(f32::MIN, f32::max)
        };
        assert!((reach_at(50.) - 100.).abs() < 1e-3);
        // 1px above the bottom, a corner of 10 reaches 10 - √(10² - 9²) ≈ 5.64 short of the edge.
        assert!((reach_at(99.) - (90. + (100f32 - 81.).sqrt())).abs() < 0.2);
    }

    #[test]
    fn a_callers_shortest_thumb_holds() {
        assert_eq!(thumb(17., 100., 10_000., 0.), (0., 17.));
        // A track shorter than it is all thumb.
        assert_eq!(thumb(17., 12., 100., 0.), (0., 12.));
    }
}
