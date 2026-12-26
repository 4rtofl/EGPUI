// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! Focus as a browser gives it: Tab to the next element, and the outlines of EasyUI's `index.css`, which every page
//! draws around a focused element:
//!
//! - `:where(a, button, input, textarea, select, [tabindex]):focus-visible`: 2px of `--indicator-active`, 2px out.
//!   A component's `outline-none` does not take it away, as this rule comes later in the same layer;
//!   `focus-visible:outline-none` does.
//! - `.focus-ring:focus-visible`: 1px of `--accent-ring`, 1px out. It is outside any layer, so it wins over both.
//!
//! A text field shows its outline whenever it has the focus; a button only after a key moved the focus to it
//! ([`is_focus_visible`]).
//!
//! GPUI binds Tab to nothing and has no `:focus-visible`: give the window's root element [`root`].

use gpui::{
    App, ClickEvent, Div, ElementId, FocusHandle, Global, Hsla, InteractiveElement, KeyDownEvent, KeyboardButton,
    Keystroke, Modifiers, MouseButton, Pixels, ScrollHandle, Styled, WeakFocusHandle, Window, div, point, px,
};

use crate::theme::ActiveTheme;

/// What a browser's page gives the focus, on the window's root element, which tracks `focus` (a handle of its own,
/// focused when the window opens): Tab and Shift+Tab move the focus ([`tab`]), a click on nothing focusable gives the
/// focus back to the root, and [`accepts_click`] can tell the element a key was pressed on. As in Chrome, a key
/// pressed on the focused element makes it [`is_focus_visible`], and a press of the mouse makes no element so.
pub fn root(element: Div, focus: &FocusHandle, cx: &mut App) -> Div {
    if !cx.try_global::<RootFocus>().is_some_and(|root| root.0 == *focus) {
        cx.set_global(RootFocus(focus.downgrade()));
    }
    let root = focus.clone();
    element
        .track_focus(focus)
        .capture_key_down(note_key_down)
        .capture_any_mouse_down(|_, _, cx| note_mouse_down(cx))
        .on_key_down(|event, window, cx| {
            tab(event, window, cx);
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if !window.default_prevented() {
                window.focus(&root, cx);
            }
        })
}

/// The focus handle of the window's root element, which [`root`] tracks.
struct RootFocus(WeakFocusHandle);

impl Global for RootFocus {}

/// Gives the focus back to the page, as a browser does when the focused element is disabled: to the root element of
/// [`root`], on the next frame, as an element cannot move the focus while it is drawn. Left on an element that is not
/// drawn, the focus would take the keys away from the root element, and Tab would do nothing until a click.
pub fn leave(window: &mut Window, cx: &mut App) {
    window.defer(cx, |window, cx| {
        match cx.try_global::<RootFocus>().and_then(|root| root.0.upgrade()) {
            Some(root) => window.focus(&root, cx),
            None => window.blur(cx),
        }
    });
}

/// The element that had the focus when Enter or Space last went down.
struct KeyPress(Option<WeakFocusHandle>);

impl Global for KeyPress {}

/// Notes a key going down on the focused element: it now matches `:focus-visible`, and if the key is Enter or Space, it
/// is the element [`accepts_click`] lets a click by that key through on. [`root`] calls it before any element sees
/// the key.
pub fn note_key_down(event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let keystroke = &event.keystroke;
    let focused = window.focused(cx).map(|focus| focus.downgrade());
    if (keystroke.key == "enter" || keystroke.key == "space") && !keystroke.modifiers.modified() {
        cx.set_global(KeyPress(focused.clone()));
    }
    cx.set_global(KeyboardFocus(focused));
}

/// Notes a press of the mouse: no element matches `:focus-visible` until a key moves the focus again. [`root`] calls it
/// on every press; an app that does not use [`root`] calls it from its own root's `capture_any_mouse_down`.
pub fn note_mouse_down(cx: &mut App) {
    cx.set_global(KeyboardFocus(None));
}

/// Whether a click on the element `handle` focuses is one a browser makes: GPUI clicks the focused element when Enter
/// or Space comes up, even when the key went down on another element and moved the focus (a dialog closing and giving
/// the focus back to its trigger). A browser clicks a button on Enter's key down, so that never clicks the trigger.
pub fn accepts_click(handle: &FocusHandle, event: &ClickEvent, cx: &App) -> bool {
    match event {
        ClickEvent::Keyboard(_) => cx
            .try_global::<KeyPress>()
            .and_then(|press| press.0.as_ref())
            .is_some_and(|press| press == handle),
        _ => true,
    }
}

/// The element a key last moved the focus to: a button matches `:focus-visible` only then, not when clicked.
struct KeyboardFocus(Option<WeakFocusHandle>);

impl Global for KeyboardFocus {}

/// Moves the focus to `handle` from a key handler (an arrow key to the next item, Escape back to the trigger), so that
/// it matches `:focus-visible` as it does in a browser.
pub fn focus_from_key(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.focus(handle, cx);
    cx.set_global(KeyboardFocus(Some(handle.downgrade())));
}

/// The focus handle of the element of `key`, kept while it is drawn: a tab stop (a `<button>`, an `<a href>`, an element
/// with `tabIndex={0}`) when `tab_stop` is true; a disabled button is not one. Give it to the element's `track_focus`.
pub(crate) fn keyed_focus(window: &mut Window, cx: &mut App, key: impl Into<ElementId>, tab_stop: bool) -> FocusHandle {
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
        .tab_stop(tab_stop)
}

/// Whether `handle` has the focus and a key moved it there: CSS's `:focus-visible` for a button. A text field matches
/// it whenever it has the focus; check [`FocusHandle::is_focused`] for one.
pub fn is_focus_visible(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    handle.is_focused(window)
        && cx
            .try_global::<KeyboardFocus>()
            .and_then(|focus| focus.0.as_ref())
            .is_some_and(|focus| focus == handle)
}

/// Moves the focus to the next tab stop on Tab (the previous on Shift+Tab), as a browser does, and tells whether it
/// did. GPUI binds Tab to nothing: call this from the key handler of the window's root element, which needs a focus
/// handle of its own to get keys while no component has the focus (see the crate's docs). Components that do more on
/// Tab, such as closing a list, call it from their own key handlers.
pub fn tab(event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
    let keystroke = &event.keystroke;
    let shift = keystroke.modifiers.shift;
    let others = Modifiers {
        shift: false,
        ..keystroke.modifiers
    };
    if keystroke.key != "tab" || others.modified() {
        return false;
    }
    if shift {
        window.focus_prev(cx);
    } else {
        window.focus_next(cx);
    }
    let focused = window.focused(cx).map(|focus| focus.downgrade());
    cx.set_global(KeyboardFocus(focused));
    cx.stop_propagation();
    true
}

/// Whether a click is one `key` makes on the keyboard, or one of the mouse. A browser clicks an `<a href>` on Enter only
/// and an `<input type="checkbox">` on Space only; GPUI clicks the focused element on both, so a link's click handler
/// asks for `KeyboardButton::Enter`, and a checkbox's for `KeyboardButton::Space`.
pub fn clicked_by(event: &ClickEvent, key: KeyboardButton) -> bool {
    match event {
        ClickEvent::Keyboard(click) => click.button == key,
        _ => true,
    }
}

/// Scrolls `scroll` as Chrome scrolls a focused scrolling box (`tabIndex={0}`) for the key of `event`, and tells
/// whether it moved: ↑ ↓ (← → when not `vertical`) by 40px, Page Up and Page Down by 87.5% of the box, Home and End to
/// its ends, and Space (Shift+Space back) by a page when the box itself has the focus (`own`; a button in it takes
/// Space). GPUI does not scroll a box on keys: call it from the box's key handler, and notify the view when it moved.
pub fn scroll_by_key(scroll: &ScrollHandle, event: &KeyDownEvent, own: bool, vertical: bool) -> bool {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return false;
    }
    let shift = modifiers.shift;
    let size = scroll.bounds().size;
    let page = f32::from(if vertical { size.height } else { size.width }) * 0.875;
    let far = f32::INFINITY;
    let step = match (keystroke.key.as_str(), vertical) {
        ("up", true) | ("left", false) if !shift => -40.,
        ("down", true) | ("right", false) if !shift => 40.,
        ("pageup", true) if !shift => -page,
        ("pagedown", true) if !shift => page,
        ("home", true) if !shift => -far,
        ("end", true) if !shift => far,
        ("space", true) if own => {
            if shift {
                -page
            } else {
                page
            }
        }
        _ => return false,
    };
    let offset = scroll.offset();
    let max = scroll.max_offset();
    let (now, most) = if vertical {
        (-f32::from(offset.y), f32::from(max.y))
    } else {
        (-f32::from(offset.x), f32::from(max.x))
    };
    let next = (now + step).clamp(0., most.max(0.));
    if (next - now).abs() < 0.5 {
        return false;
    }
    scroll.set_offset(if vertical {
        point(offset.x, px(-next))
    } else {
        point(px(-next), offset.y)
    });
    true
}

/// Tab and Shift+Tab between a trigger and the tab stops on the popover it opened, `stops` in the order of EasyUI's
/// DOM, for the key handler of an element holding both. GPUI puts what `deferred` draws at the end of the window's tab
/// order; a browser has the popover's buttons right after the trigger, as they follow it in the DOM. Tells whether it
/// moved the focus.
pub(crate) fn popover_tab(
    event: &KeyDownEvent,
    trigger: &FocusHandle,
    stops: &[FocusHandle],
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;
    if keystroke.key != "tab" || modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return false;
    }
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return false;
    };
    let backwards = modifiers.shift;
    if !backwards && trigger.is_focused(window) {
        focus_from_key(first, window, cx);
    } else if backwards && first.is_focused(window) {
        focus_from_key(trigger, window, cx);
    } else if !backwards && last.is_focused(window) {
        // On to what follows the trigger, past the popover's stops at the end of the order.
        trigger.focus(window, cx);
        for _ in 0..=stops.len() {
            tab(event, window, cx);
            if !stops.iter().any(|stop| stop.is_focused(window)) {
                break;
            }
        }
    } else {
        return false;
    }
    cx.stop_propagation();
    true
}

/// A line of `width` around a box with corners of `radius`, `offset` outside it: CSS's `outline`, whose corners follow
/// the box's (square around a square box). Put it last in a parent of the box's size; unlike a `box-shadow` in GPUI,
/// it leaves the box and the gap uncovered. For a box with a border, use [`outline_with_border`].
pub fn outline(radius: Pixels, width: f32, offset: f32, color: Hsla) -> Div {
    outline_with_border(radius, 0., width, offset, color)
}

/// [`outline`] for a box with a border `border` wide. GPUI places an absolute child from inside the border (the padding
/// box) and CSS draws an outline from outside it, so the outline moves out by the border; `radius` is the box's outer
/// corner.
pub fn outline_with_border(radius: Pixels, border: f32, width: f32, offset: f32, color: Hsla) -> Div {
    let out = px(-(width + offset + border));
    let corners = if radius > px(0.) {
        radius + px(width + offset)
    } else {
        px(0.)
    };
    div()
        .absolute()
        .top(out)
        .left(out)
        .right(out)
        .bottom(out)
        .rounded(corners)
        .border(px(width))
        .border_color(color)
}

/// The `:focus-visible` outline: 2px of `indicator_active`, 2px out.
pub fn focus_visible(radius: Pixels, color: Hsla) -> Div {
    outline(radius, 2., 2., color)
}

/// Draws the page's outline of the parts of the charts and of [`DataTable`](crate::DataTable), and of the buttons that
/// show a ring of their own as theirs do, in `color` in place of the theme's `indicator_active`. Transparent is none, for
/// a page whose `outline-none` takes the outline away: their own rings stay, and a chart's plot without one then shows
/// nothing. `None`, as at first, is the theme's.
pub fn set_chart_outline(color: Option<Hsla>, cx: &mut App) {
    cx.set_global(ChartOutline(color));
}

/// Whether the page's outline goes where EasyUI's `outline-none` says, in the charts and [`DataTable`](crate::DataTable):
/// the parts that have the class (the buttons, a table's headings and search field, the plots) show their own rings
/// alone, and a plot without one shows nothing. The parts without it keep the outline, which is all that tells where the
/// focus is: the link under a [`CandlestickChart`](crate::CandlestickChart), the scrolling box of a table's rows, and
/// the ranges and the copy buttons of a [`MetricHUD`](crate::MetricHUD). `false`, as at first, draws it around all of
/// them, as easyui.site's own rule does.
///
/// With [`set_chart_outline`] as well, the parts that keep the outline draw it in that color, and the others still show
/// none.
pub fn set_chart_outline_none(none: bool, cx: &mut App) {
    cx.set_global(ChartOutlineNone(none));
}

struct ChartOutlineNone(bool);

impl Global for ChartOutlineNone {}

/// The page's outline of a part with `outline-none`: [`page_outline`], or none where [`set_chart_outline_none`] says so.
pub(crate) fn chart_outline(cx: &App) -> Hsla {
    if cx.try_global::<ChartOutlineNone>().is_some_and(|none| none.0) {
        gpui::transparent_black()
    } else {
        page_outline(cx)
    }
}

/// The page's outline of a part without `outline-none`: in the color [`set_chart_outline`] gave, or the theme's.
pub(crate) fn page_outline(cx: &App) -> Hsla {
    cx.try_global::<ChartOutline>()
        .and_then(|outline| outline.0)
        .unwrap_or_else(|| cx.theme().indicator_active)
}

struct ChartOutline(Option<Hsla>);

impl Global for ChartOutline {}

/// The `.focus-ring` outline: 1px of `accent_ring`, 1px out.
pub fn focus_ring(radius: Pixels, color: Hsla) -> Div {
    outline(radius, 1., 1., color)
}

/// Whether `keystroke` is an arrow, Home, End, Page Up or Page Down with a modifier held. A component that moves by
/// these keys leaves such a keystroke to what holds it: Alt+← and → go back and forward on Linux and Windows.
pub(crate) fn modified_move(keystroke: &Keystroke) -> bool {
    matches!(
        keystroke.key.as_str(),
        "left" | "right" | "up" | "down" | "home" | "end" | "pageup" | "pagedown"
    ) && keystroke.modifiers.modified()
}

/// What a test window holds in the tests of keys and timers: the element `draw` returns, with the keys that reach
/// what holds it.
#[cfg(test)]
pub(crate) struct Holder {
    pub(crate) draw: std::rc::Rc<dyn Fn() -> gpui::AnyElement>,
    pub(crate) keys: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

#[cfg(test)]
impl gpui::Render for Holder {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::{InteractiveElement, ParentElement, Styled};

        let keys = self.keys.clone();
        gpui::div()
            .size_full()
            .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                let stroke = &event.keystroke;
                let alt = if stroke.modifiers.alt { "alt-" } else { "" };
                keys.borrow_mut().push(format!("{alt}{}", stroke.key));
            })
            .child((self.draw)())
    }
}

/// Where `parts` are, once `draw` is laid out in a test window.
#[cfg(test)]
pub(crate) fn laid_out<const N: usize>(
    cx: &mut gpui::TestAppContext,
    parts: [&'static str; N],
    draw: impl Fn() -> gpui::AnyElement + 'static,
) -> [gpui::Bounds<Pixels>; N] {
    let (_, cx) = cx.add_window_view(|_, _| Holder {
        draw: std::rc::Rc::new(draw),
        keys: Default::default(),
    });
    for _ in 0..4 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    parts.map(|part| cx.debug_bounds(part).expect("drawn"))
}

/// How many rings each tab stop of a test window shows, in the order Tab goes to them: its own (`ring-2`), and the
/// page's outline (in the theme's color).
#[cfg(test)]
pub(crate) fn rings_at_each_stop(cx: &mut gpui::VisualTestContext) -> Vec<(usize, usize)> {
    let mut first = None;
    let mut stops = Vec::new();
    cx.update(|window, cx| window.blur(cx));
    loop {
        let stop = cx.update(|window, cx| {
            window.focus_next(cx);
            let stop = window.focused(cx).expect("a tab stop");
            focus_from_key(&stop, window, cx);
            stop
        });
        if first.as_ref() == Some(&stop) {
            return stops;
        }
        first.get_or_insert(stop);
        // A field's ring comes in over 150ms.
        for _ in 0..2 {
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            cx.executor().advance_clock(std::time::Duration::from_millis(200));
        }
        stops.push(cx.update(|window, cx| {
            let page = cx.theme().indicator_active;
            let ring = gpui::ScaledPixels(2. * window.scale_factor());
            let (mut own, mut outlines) = (Vec::new(), Vec::new());
            for quad in window.painted_quads() {
                // GPUI paints a border in strips, each with the bounds of the box; a square one as grounds.
                let border = quad.border_widths.top.0 > 0.;
                let rings = if quad.background.as_solid() == Some(page) || (border && quad.border_color == page) {
                    &mut outlines
                } else if quad.border_widths.top == ring && quad.border_color.a > 0. {
                    &mut own
                } else {
                    continue;
                };
                if !rings.contains(&quad.bounds) {
                    rings.push(quad.bounds);
                }
            }
            (own.len(), outlines.len())
        }));
    }
}

#[cfg(test)]
mod tests {
    use gpui::Keystroke;

    use super::modified_move;

    #[test]
    fn a_move_with_a_modifier_is_not_a_components() {
        let held = |keys: &'static str| modified_move(&Keystroke::parse(keys).unwrap());
        for keys in [
            "alt-left",
            "alt-right",
            "ctrl-left",
            "cmd-right",
            "shift-left",
            "alt-up",
            "ctrl-end",
        ] {
            assert!(held(keys), "{keys}");
        }
        for keys in [
            "left",
            "right",
            "up",
            "home",
            "pagedown",
            "alt-enter",
            "shift-tab",
            "cmd-k",
        ] {
            assert!(!held(keys), "{keys}");
        }
    }

    #[gpui::test]
    fn the_outline_of_the_charts_is_the_themes_until_it_is_given_one(cx: &mut gpui::TestAppContext) {
        use super::{chart_outline, set_chart_outline};
        use crate::theme::ActiveTheme;

        cx.update(|cx| {
            let own = cx.theme().indicator_active;
            assert_eq!(chart_outline(cx), own);
            set_chart_outline(Some(gpui::red()), cx);
            assert_eq!(chart_outline(cx), gpui::red());
            set_chart_outline(None, cx);
            assert_eq!(chart_outline(cx), own);
        });
    }

    #[gpui::test]
    fn outline_none_takes_the_outline_from_the_parts_that_have_it_whatever_its_color(cx: &mut gpui::TestAppContext) {
        use super::{chart_outline, page_outline, set_chart_outline, set_chart_outline_none};
        use crate::theme::ActiveTheme;

        cx.update(|cx| {
            let own = cx.theme().indicator_active;
            set_chart_outline_none(true, cx);
            assert_eq!((chart_outline(cx).a, page_outline(cx)), (0., own));
            set_chart_outline(Some(gpui::red()), cx);
            assert_eq!((chart_outline(cx).a, page_outline(cx)), (0., gpui::red()));
            set_chart_outline_none(false, cx);
            assert_eq!((chart_outline(cx), page_outline(cx)), (gpui::red(), gpui::red()));
        });
    }
}
