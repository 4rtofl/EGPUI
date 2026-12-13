//! Focus as a browser gives it: Tab to the next element, and the outlines of EasyUI's `index.css`, which every page
//! draws around a focused element:
//!
//! - `:where(a, button, input, textarea, select, [tabindex]):focus-visible`: 2px of `--indicator-active`, 2px out.
//!   A component's `outline-none` does not take it away, as this rule comes later in the same layer;
//!   `focus-visible:outline-none` does.
//! - `.focus-ring:focus-visible`: 1px of `--accent-ring`, 1px out. It is outside any layer, so it wins over both.
//!
//! A text field shows its outline whenever it has the focus; a button only after a key moved the focus to it, so the
//! components here focus their buttons from the keyboard only.

use gpui::{
    App, Div, FocusHandle, Global, Hsla, KeyDownEvent, Modifiers, Pixels, Styled, WeakFocusHandle, Window, div, px,
};

/// The element a key last moved the focus to: a button matches `:focus-visible` only then, not when clicked.
struct KeyboardFocus(Option<WeakFocusHandle>);

impl Global for KeyboardFocus {}

/// Moves the focus to `handle` from a key handler (an arrow key to the next item, Escape back to the trigger), so that
/// it matches `:focus-visible` as it does in a browser.
pub fn focus_from_key(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.focus(handle);
    cx.set_global(KeyboardFocus(Some(handle.downgrade())));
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
        window.focus_prev();
    } else {
        window.focus_next();
    }
    let focused = window.focused(cx).map(|focus| focus.downgrade());
    cx.set_global(KeyboardFocus(focused));
    cx.stop_propagation();
    true
}

/// A line of `width` around a box with corners of `radius`, `offset` outside it: CSS's `outline`. Put it last in a
/// parent of the box's size; unlike a `box-shadow` in GPUI, it leaves the box and the gap uncovered.
pub(crate) fn outline(radius: Pixels, width: f32, offset: f32, color: Hsla) -> Div {
    let out = px(-(width + offset));
    div()
        .absolute()
        .top(out)
        .left(out)
        .right(out)
        .bottom(out)
        .rounded(radius + px(width + offset))
        .border(px(width))
        .border_color(color)
}

/// The `:focus-visible` outline: 2px of `indicator_active`, 2px out.
pub(crate) fn focus_visible(radius: Pixels, color: Hsla) -> Div {
    outline(radius, 2., 2., color)
}

/// The `.focus-ring` outline: 1px of `accent_ring`, 1px out.
pub(crate) fn focus_ring(radius: Pixels, color: Hsla) -> Div {
    outline(radius, 1., 1., color)
}
