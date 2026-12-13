//! [`Switch`]: a toggle with its label on the left.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, MouseButton, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px, rgb,
};

use super::{CHECKED, choice_text};
use crate::focus::{self, focus_ring};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A 36×20 toggle, its label and description on the left and the toggle at the far right.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: Option<AnyElement>,
    description: Option<SharedString>,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    /// A switch that is off.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            description: None,
            checked: None,
            default_checked: false,
            disabled: false,
            on_change: None,
        }
    }

    /// The label on the left; clicking it toggles the switch.
    pub fn label(mut self, label: impl IntoElement) -> Self {
        self.label = Some(label.into_any_element());
        self
    }

    /// A line below the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Whether it is on, which the parent keeps; toggling runs [`Switch::on_change`] only.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Whether it is on at first, while no [`Switch::checked`] is given.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Dims it (to 30%) and stops it from toggling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` with the new state when it is toggled.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let own = window.use_keyed_state((id.clone(), "on"), cx, |_, _| self.default_checked);
        let on = self.checked.unwrap_or(*own.read(cx));
        let focus: FocusHandle = window
            .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
            .tab_stop(!self.disabled);
        let focused = focus.is_focused(window);
        let f = if on { 1. } else { 0. };
        let colors = motion::animate(window, cx, (id.clone(), "colors"), f, Tween::tailwind(0.2));
        let x = motion::animate(window, cx, (id.clone(), "x"), if on { 16. } else { 2. }, Spring::SNAPPY);

        let toggle = {
            let controlled = self.checked.is_some();
            let on_change = self.on_change.clone();
            let disabled = self.disabled;
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if disabled {
                    return;
                }
                let next = !on;
                if !controlled {
                    own.update(cx, |own, cx| {
                        *own = next;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(&next, window, cx);
                }
            })
        };
        let key_toggle = toggle.clone();
        let click_toggle = toggle.clone();
        let label_toggle = toggle;
        let track = div()
            .id((id.clone(), "switch"))
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                if matches!(key, "space" | "enter") && !event.keystroke.modifiers.modified() {
                    key_toggle(window, cx);
                    cx.stop_propagation();
                } else {
                    focus::tab(event, window, cx);
                }
            })
            .h_5()
            .w_9()
            .flex()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(motion::mix(theme.border, rgb(CHECKED), colors))
            .bg(motion::mix(theme.surface_raised, rgb(CHECKED), colors))
            .map(|track| {
                if self.disabled {
                    track.cursor_not_allowed()
                } else {
                    track.cursor_pointer()
                }
            })
            // A click shows no focus ring (`:focus-visible`); the switch would take the focus on mouse down.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(move |_, window, cx| click_toggle(window, cx))
            .child(
                div()
                    .ml(px(x))
                    .size_3p5()
                    .flex_none()
                    .rounded_full()
                    .shadow_xs()
                    .bg(if on { theme.bg } else { rgb(0x6b6b6b).into() }),
            );
        div()
            .id(id.clone())
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .when(self.disabled, |row| row.opacity(0.3).cursor_not_allowed())
            .children(choice_text(self.label, self.description, cx).map(|text| {
                text.id((id, "label"))
                    .cursor_pointer()
                    .on_click(move |_, window, cx| label_toggle(window, cx))
            }))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(track)
                    .when(focused, |track| track.child(focus_ring(px(9999.), theme.accent_ring))),
            )
    }
}
