//! EasyUI's StretchSwitch (<https://easyui.site/components/stretch-switch>).
//!
//! ## EasyUI との違い
//!
//! - 押している間の横 1.18 倍・縦 0.86 倍は、つまみの中心を保って幅と高さを変えています

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px, relative,
};

use crate::focus::{self, keyed_focus};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::pressable::{self, OutlineTransition, child_id};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type ToggleHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A small switch whose thumb stretches while pressed and springs to its side.
///
/// ```no_run
/// use egpui::StretchSwitch;
/// # fn view() -> impl gpui::IntoElement {
/// StretchSwitch::new("motion")
///     .default_checked(true)
///     .label("Reduce motion")
///     .description("Disable spring animations")
/// # }
/// ```
#[derive(IntoElement)]
pub struct StretchSwitch {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    label: Option<AnyElement>,
    description: Option<SharedString>,
}

impl StretchSwitch {
    /// An off switch with no label.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            disabled: false,
            on_change: None,
            label: None,
            description: None,
        }
    }

    /// Makes the parent hold whether it is on.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Whether it starts on, while the switch holds its value itself.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Dims the switch and stops it from changing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` with the new value when toggled.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The text before the switch; clicking it toggles the switch too.
    pub fn label(mut self, label: impl IntoElement) -> Self {
        self.label = Some(label.into_any_element());
        self
    }

    /// The smaller text under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

const TRACK_WIDTH: f32 = 36.;
const THUMB_SIZE: f32 = 14.;
const TRACK_PADDING: f32 = 2.;
/// EasyUI leaves the track's border out, so the thumb ends on it when on.
const TRAVEL: f32 = TRACK_WIDTH - THUMB_SIZE - TRACK_PADDING * 2.;

impl RenderOnce for StretchSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let default_checked = self.default_checked;
        let internal = window.use_keyed_state(child_id(&id, "checked"), cx, |_, _| default_checked);
        let current = self.checked.unwrap_or(*internal.read(cx));
        let enabled = !self.disabled;

        let toggle: ToggleHandler = {
            let controlled = self.checked.is_some();
            let internal = internal.clone();
            let on_change = self.on_change.clone();
            Rc::new(move |window, cx| {
                let next = !current;
                if !controlled {
                    internal.update(cx, |checked, cx| {
                        *checked = next;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(&next, window, cx);
                }
            })
        };

        let switch_id = child_id(&id, "switch");
        let pointer = pressable::pointer(window, cx, &switch_id);
        let pressed = pointer.read(cx).pressed && enabled;
        // A `<button>`: a tab stop unless disabled; a disabled one takes no focus from a click either.
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), enabled);
        let focus_visible = enabled && focus::is_focus_visible(&focus, window, cx);
        let x = motion::animate(
            window,
            cx,
            child_id(&id, "x"),
            if current { TRAVEL } else { 0. },
            Spring::SNAPPY,
        );
        let on = motion::animate(
            window,
            cx,
            child_id(&id, "colors"),
            if current { 1. } else { 0. },
            Tween::tailwind(0.2),
        );
        // `.focus-ring`, its color moved by `transition-colors duration-200` from the inherited text color.
        let (accent_ring, text) = (cx.theme().accent_ring, cx.theme().text_primary);
        let outline = pressable::css_outline(
            window,
            cx,
            child_id(&id, "outline"),
            focus_visible,
            px(10.),
            1.,
            1.,
            accent_ring,
            OutlineTransition::Colors(Tween::tailwind(0.2), text),
        );

        let theme = cx.theme();
        let pick = |off: Hsla, on_color: Hsla| motion::mix_css(off, on_color, on);
        let (stretch_x, stretch_y) = if pressed { (1.18, 0.86) } else { (1., 1.) };

        let switch = div()
            .id(switch_id)
            .relative()
            .flex_none()
            .w(px(TRACK_WIDTH))
            .h(px(20.))
            .rounded_full()
            .border_1()
            .border_color(pick(theme.border, theme.text_primary))
            .bg(pick(theme.surface_raised, theme.text_primary))
            .child(
                div()
                    .absolute()
                    .left(px(TRACK_PADDING + x))
                    .top(relative(0.5))
                    .mt(px(-THUMB_SIZE / 2.))
                    .size(px(THUMB_SIZE))
                    .child(
                        pressable::scaled_xy(stretch_x, stretch_y)
                            .rounded_full()
                            .tw_shadow_xs()
                            .bg(if current { theme.bg } else { theme.text_secondary }),
                    ),
            )
            .children(outline.map(|outline| pressable::border_box(1.).child(outline)))
            .track_focus(&focus);
        let switch = pressable::track_pointer(switch, &pointer).map(|switch| {
            if enabled {
                let toggle = toggle.clone();
                switch
                    .cursor_pointer()
                    .on_click(move |_, window, cx| toggle(window, cx))
            } else {
                switch.on_mouse_down(gpui::MouseButton::Left, |_, window, _| window.prevent_default())
            }
        });

        let text = (self.label.is_some() || self.description.is_some()).then(|| {
            div()
                .id(child_id(&id, "text"))
                .text_left()
                .when(enabled, |text| {
                    let toggle = toggle.clone();
                    text.cursor_pointer().on_click(move |_, window, cx| toggle(window, cx))
                })
                .children(self.label.map(|label| {
                    div()
                        .tw_text_xs()
                        .line_height(relative(1.25))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme.text_primary)
                        .child(label)
                }))
                .children(self.description.map(|description| {
                    div()
                        .text_size(px(11.))
                        .line_height(relative(1.625))
                        .mt_0p5()
                        .text_color(theme.text_muted)
                        .child(description)
                }))
        });

        div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .when(!enabled, |row| row.opacity(0.3))
            .children(text)
            .child(switch)
    }
}
