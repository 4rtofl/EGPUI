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
    App, ClickEvent, Div, FocusHandle, Global, Hsla, InteractiveElement, KeyDownEvent, Modifiers, MouseButton, Pixels,
    Styled, WeakFocusHandle, Window, div, px,
};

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
        .capture_any_mouse_down(|_, _, cx| cx.set_global(KeyboardFocus(None)))
        .on_key_down(|event, window, cx| {
            tab(event, window, cx);
        })
        .on_mouse_down(MouseButton::Left, move |_, window, _| {
            if !window.default_prevented() {
                window.focus(&root);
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
            Some(root) => window.focus(&root),
            None => window.blur(),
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

/// The `.focus-ring` outline: 1px of `accent_ring`, 1px out.
pub fn focus_ring(radius: Pixels, color: Hsla) -> Div {
    outline(radius, 1., 1., color)
}
