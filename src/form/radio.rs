//! [`RadioGroup`] and [`RadioGroupItem`]: radios of one name, whose dot slides to the one checked.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, IntoElement, KeyDownEvent, KeyboardButton, KeyboardClickEvent,
    ParentElement, Pixels, Point, RenderOnce, SharedString, Styled, Window, canvas, div, prelude::*, rgb,
};

use super::{CHECKED, Handler, choice_text, field::set_hovered, submit};
use crate::focus;
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type KeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) + 'static>;

/// An option of a [`RadioGroup`].
#[derive(Clone, Debug)]
pub struct RadioOption {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
}

impl RadioOption {
    /// An option worth `value`, reading `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// A line below the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Makes the option impossible to pick.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Radios of one name in a column, 8px apart: one for each of its options, or its children.
#[derive(IntoElement)]
pub struct RadioGroup {
    name: SharedString,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    options: Vec<RadioOption>,
    on_change: Option<ChangeHandler>,
    children: Vec<AnyElement>,
}

impl RadioGroup {
    /// A group named `name` (its radios' `name`, and its element's id).
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            value: None,
            default_value: None,
            options: Vec::new(),
            on_change: None,
            children: Vec::new(),
        }
    }

    /// The value picked, which the parent keeps; picking runs [`RadioGroup::on_change`] only.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The value picked at first, while no [`RadioGroup::value`] is given.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// The options, a radio each; without them, the group shows its children.
    pub fn options(mut self, options: impl IntoIterator<Item = RadioOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// Runs `handler` with the value of the radio clicked (the checked one too, as EasyUI does).
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for RadioGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// The next option from `from` that can be picked, `step` (1 or -1) at a time, round the ends.
fn wrap_enabled(options: &[RadioOption], from: usize, step: isize) -> usize {
    let len = options.len() as isize;
    let mut index = from as isize;
    for _ in 0..len {
        index = (index + step).rem_euclid(len);
        if !options[index as usize].disabled {
            return index as usize;
        }
    }
    from
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let name_id = ElementId::from(self.name.clone());
        let own = window.use_keyed_state((name_id.clone(), "value"), cx, |_, _| {
            self.default_value.clone().unwrap_or_default()
        });
        let controlled = self.value.is_some();
        let current = self.value.clone().unwrap_or_else(|| own.read(cx).clone());
        let select: ChangeHandler = {
            let on_change = self.on_change.clone();
            Rc::new(move |value: &SharedString, window: &mut Window, cx: &mut App| {
                if !controlled {
                    own.update(cx, |own, cx| {
                        *own = value.clone();
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(value, window, cx);
                }
            })
        };

        let options = Rc::new(self.options);
        let handles: Rc<Vec<FocusHandle>> = Rc::new(
            options
                .iter()
                .map(|option| {
                    window
                        .use_keyed_state((name_id.clone(), option.value.clone()), cx, |_, cx| cx.focus_handle())
                        .read(cx)
                        .clone()
                })
                .collect(),
        );
        // One Tab stop for the group: the checked radio, or the first that can be picked.
        let stop = options
            .iter()
            .position(|option| option.value == current && !option.disabled)
            .or_else(|| options.iter().position(|option| !option.disabled));
        let items = options.iter().enumerate().map(|(index, option)| {
            let value = option.value.clone();
            let on_select = select.clone();
            let on_key: KeyHandler = {
                let options = options.clone();
                let handles = handles.clone();
                let select = select.clone();
                Rc::new(move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let step = match event.keystroke.key.as_str() {
                        "down" | "right" => 1,
                        "up" | "left" => -1,
                        _ => return,
                    };
                    let next = wrap_enabled(&options, index, step);
                    focus::focus_from_key(&handles[next], window, cx);
                    select(&options[next].value, window, cx);
                    cx.stop_propagation();
                })
            };
            let mut item = RadioGroupItem::new(self.name.clone(), value.clone())
                .checked(current == value)
                .disabled(option.disabled)
                .label(option.label.clone())
                .on_change(move |window, cx| on_select(&value, window, cx));
            if let Some(description) = option.description.clone() {
                item = item.description(description);
            }
            item.focus = Some(handles[index].clone().tab_stop(stop == Some(index)));
            item.on_key = Some(on_key);
            item.into_any_element()
        });
        let items: Vec<AnyElement> = items.collect();
        div().id(name_id).flex().flex_col().gap_2().map(|group| {
            if items.is_empty() {
                group.children(self.children)
            } else {
                group.children(items)
            }
        })
    }
}

/// A radio with a label and a description beside it.
#[derive(IntoElement)]
pub struct RadioGroupItem {
    name: SharedString,
    value: SharedString,
    checked: bool,
    disabled: bool,
    on_change: Option<Handler>,
    label: Option<AnyElement>,
    description: Option<SharedString>,
    /// The handle and the arrow keys a [`RadioGroup`] gives its radios.
    focus: Option<FocusHandle>,
    on_key: Option<KeyHandler>,
}

/// Where the dot of a name was, to slide it from there (framer-motion's `layoutId`).
#[derive(Default)]
struct Dot {
    /// The center of each radio of the name, as last drawn.
    centers: HashMap<SharedString, Point<Pixels>>,
    checked: Option<SharedString>,
    /// From the radio checked now to the one checked before.
    offset: Point<Pixels>,
    moves: usize,
}

impl RadioGroupItem {
    /// The radio worth `value` among the radios named `name`.
    pub fn new(name: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            checked: false,
            disabled: false,
            on_change: None,
            label: None,
            description: None,
            focus: None,
            on_key: None,
        }
    }

    /// Whether it is checked.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Dims it (to 30%) and stops it from being picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` when it is clicked.
    pub fn on_change(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The label beside the radio; clicking it picks the radio.
    pub fn label(mut self, label: impl IntoElement) -> Self {
        self.label = Some(label.into_any_element());
        self
    }

    /// A line below the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl RenderOnce for RadioGroupItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let name_id = ElementId::from(self.name.clone());
        let id = ElementId::from((name_id.clone(), self.value.clone()));
        let value = self.value.clone();
        let focus = match self.focus {
            Some(focus) => focus,
            None => window
                .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
                .tab_stop(!self.disabled),
        };
        let hovered = window.use_keyed_state((id.clone(), "hovered"), cx, |_, _| false);
        let f = |on: bool| if on { 1. } else { 0. };
        let hover = motion::animate(window, cx, (id.clone(), "hover"), f(*hovered.read(cx)), Tween::TAILWIND);
        let ring = motion::animate(window, cx, (id.clone(), "checked"), f(self.checked), Tween::TAILWIND);
        let border = motion::mix_css(
            motion::mix_css(theme.border, theme.border_hover, hover),
            rgb(CHECKED),
            ring,
        );

        let dot_state = window.use_keyed_state((name_id, "radio-dot"), cx, |_, _| Dot::default());
        let dot = self.checked.then(|| {
            let (offset, moves) = dot_state.update(cx, |dot, _| {
                if dot.checked.as_ref() != Some(&value) {
                    let before = dot.checked.as_ref().and_then(|checked| dot.centers.get(checked));
                    dot.offset = match (before, dot.centers.get(&value)) {
                        (Some(before), Some(now)) => *before - *now,
                        _ => Point::default(),
                    };
                    dot.moves += 1;
                    dot.checked = Some(value.clone());
                }
                (dot.offset, dot.moves)
            });
            let moved = motion::animate_from(
                window,
                cx,
                (
                    ElementId::from((id.clone(), "dot")),
                    SharedString::from(moves.to_string()),
                ),
                0.,
                1.,
                Spring::SNAPPY,
            );
            let left = offset * (1. - moved);
            div()
                .relative()
                .left(left.x)
                .top(left.y)
                .size_2()
                .rounded_full()
                .bg(rgb(CHECKED))
        });

        let pick = {
            let on_change = self.on_change.clone();
            let disabled = self.disabled;
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if !disabled && let Some(on_change) = &on_change {
                    on_change(window, cx);
                }
            })
        };
        let key_pick = pick.clone();
        let circle_pick = pick.clone();
        let label_pick = pick;
        let on_key = self.on_key;
        let disabled = self.disabled;
        let label_focus = focus.clone();
        div()
            .id(id.clone())
            .flex()
            .items_start()
            .gap_2p5()
            .when(disabled, |row| row.opacity(0.3).cursor_not_allowed())
            .child(
                div()
                    .id((id.clone(), "control"))
                    .relative()
                    .mt_0p5()
                    .flex()
                    .items_center()
                    .justify_center()
                    // The `sr-only` `<input type="radio">`: of no size, so that a click on the circle does not focus
                    // it. Its outline is clipped away, and `focus-ring` is on the circle, which takes no focus.
                    .when(!disabled, |control| {
                        control.child(
                            div()
                                .id((id.clone(), "input"))
                                .absolute()
                                .size_0()
                                .track_focus(&focus)
                                .on_key_down(move |event, window, cx| {
                                    if event.keystroke.key == "enter" && !event.keystroke.modifiers.modified() {
                                        submit(window, cx);
                                    } else if let Some(on_key) = &on_key {
                                        on_key(event, window, cx);
                                    }
                                })
                                // A radio is checked on Space's key up; Enter does not click it.
                                .on_click(move |event, window, cx| {
                                    if let ClickEvent::Keyboard(KeyboardClickEvent {
                                        button: KeyboardButton::Space,
                                        ..
                                    }) = event
                                    {
                                        key_pick(window, cx);
                                    }
                                }),
                        )
                    })
                    .child(
                        div()
                            .id((id.clone(), "circle"))
                            .size_4()
                            .rounded_full()
                            .border_1()
                            .border_color(border)
                            .bg(theme.surface_raised)
                            .flex()
                            .items_center()
                            .justify_center()
                            .map(|circle| {
                                if disabled {
                                    circle.cursor_not_allowed()
                                } else {
                                    circle.cursor_pointer()
                                }
                            })
                            .on_hover(move |over, _, cx| set_hovered(&hovered, *over, cx))
                            .on_click(move |_, window, cx| circle_pick(window, cx))
                            .children(dot)
                            // Records where the radio is, for the dot to slide from.
                            .child({
                                let value = self.value.clone();
                                canvas(
                                    move |bounds, _, cx| {
                                        dot_state.update(cx, |dot, _| {
                                            dot.centers.insert(value, bounds.center());
                                        })
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .size_full()
                            }),
                    ),
            )
            .children(choice_text(self.label, self.description, cx).map(|text| {
                text.id((id, "label"))
                    .cursor_pointer()
                    // `<label htmlFor>`: it focuses the radio and clicks it.
                    .on_click(move |_, window, cx| {
                        if !disabled {
                            window.focus(&label_focus);
                        }
                        label_pick(window, cx);
                    })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_keys_go_round_and_skip_disabled_radios() {
        let options = [
            RadioOption::new("a", "A"),
            RadioOption::new("b", "B").disabled(true),
            RadioOption::new("c", "C"),
        ];
        assert_eq!(wrap_enabled(&options, 0, 1), 2);
        assert_eq!(wrap_enabled(&options, 2, 1), 0);
        assert_eq!(wrap_enabled(&options, 0, -1), 2);
    }
}
