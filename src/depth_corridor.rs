// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Depth Corridor (<https://easyui.site/components/depth-corridor>).
//!
//! ## Differences from EasyUI
//!
//! - The 3D scene is projected by hand: a card's `z` (with `perspective`) and `scale` shrink its offset from the
//!   middle and its size by `perspective / (perspective - z)`, and the card is drawn with a rem size as much
//!   smaller, so that all of it (sized in rems) shrinks, with its radius and shadow. Its 1px border keeps its
//!   width.
//! - `rotateY` is not drawn: GPUI cannot draw a card turned in depth. The cards still move with the pointer.
//! - `filter: blur()` of the cards behind is not drawn; they are dimmed by their opacity alone.
//! - `backdrop-blur-md` of the controls is drawn as their 90% opaque ground.
//! - The title's `tracking-tight` is drawn by `text::TrackedText`, which paints each glyph after the spacing of the
//!   characters before it: GPUI has no letter-spacing.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, FontWeight, Hsla, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent,
    ParentElement, Pixels, RenderOnce, SharedString, Styled, Window, div, prelude::*, px, rems, rgb,
};

use crate::focus::{focus_visible, is_focus_visible, keyed_focus, outline_with_border};
use crate::icon::{Icon, IconName};
use crate::layout;
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::pointer::Pointer;
use crate::showcase::{RemScaled, child_id};
use crate::tailwind::TailwindText;
use crate::text::TrackedText;
use crate::theme::{ActiveTheme, Theme, shadow};

/// A card of the corridor.
pub struct DepthLayer {
    id: SharedString,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    content: AnyElement,
    blur_amount: Option<f32>,
}

impl DepthLayer {
    /// A card known by `id`, showing `content`.
    pub fn new(id: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            title: None,
            subtitle: None,
            content: content.into_any_element(),
            blur_amount: None,
        }
    }

    /// The card's title, with its number beside it.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// EasyUI's `blurAmount`, which it does not use.
    pub fn blur_amount(mut self, blur_amount: f32) -> Self {
        self.blur_amount = Some(blur_amount);
        self
    }
}

type LayerHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Cards stacked into the depth: the focused one in front, the others receding behind it to each side.
///
/// ```no_run
/// use egpui::{DepthCorridor, DepthLayer};
/// # fn view() -> impl gpui::IntoElement {
/// DepthCorridor::new("corridor").layers([
///     DepthLayer::new("1", "First").title("Edge"),
///     DepthLayer::new("2", "Second").title("Workers"),
/// ])
/// # }
/// ```
#[derive(IntoElement)]
pub struct DepthCorridor {
    id: ElementId,
    layers: Vec<DepthLayer>,
    active_layer_index: Option<usize>,
    on_layer_change: Option<LayerHandler>,
    perspective_depth: f32,
    enable_parallax: bool,
}

impl DepthCorridor {
    /// An empty corridor. `id` keeps the focused card and the motion between frames.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            layers: Vec::new(),
            active_layer_index: None,
            on_layer_change: None,
            perspective_depth: 1000.,
            enable_parallax: true,
        }
    }

    /// The cards, from the front to the back.
    pub fn layers(mut self, layers: impl IntoIterator<Item = DepthLayer>) -> Self {
        self.layers = layers.into_iter().collect();
        self
    }

    /// The focused card, when the parent keeps it; otherwise the corridor keeps its own.
    pub fn active_layer_index(mut self, index: usize) -> Self {
        self.active_layer_index = Some(index);
        self
    }

    /// Runs `handler` with the card to focus, instead of the corridor keeping it.
    pub fn on_layer_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_layer_change = Some(Rc::new(handler));
        self
    }

    /// CSS's `perspective` of the scene, in pixels (1000 by default).
    pub fn perspective_depth(mut self, perspective_depth: f32) -> Self {
        self.perspective_depth = perspective_depth;
        self
    }

    /// Moves the cards a little with the pointer (on by default).
    pub fn enable_parallax(mut self, enable_parallax: bool) -> Self {
        self.enable_parallax = enable_parallax;
        self
    }
}

/// Where a card `offset` places from the focused one rests: its `x`, `y` and `z` in pixels, its scale and its
/// opacity, before the pointer's parallax.
pub fn layer_pose(offset: i32) -> (f32, f32, f32, f32, f32) {
    let distance = offset.unsigned_abs() as f32;
    let z = -distance * 120.;
    let y = offset as f32 * 20.;
    let x = offset as f32 * 45.;
    let scale = (1. - distance * 0.12).max(0.65);
    let opacity = if offset == 0 {
        1.
    } else {
        (0.75 - distance * 0.25).max(0.2)
    };
    (x, y, z, scale, opacity)
}

struct CorridorState {
    index: usize,
    /// The pointer's offset from the middle, up to 7.5px each way.
    parallax: (f32, f32),
    bounds: Bounds<Pixels>,
}

type SetIndex = Rc<dyn Fn(isize, &mut Window, &mut App)>;

impl RenderOnce for DepthCorridor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| CorridorState {
            index: 0,
            parallax: (0., 0.),
            bounds: Bounds::default(),
        });
        let (internal, parallax) = {
            let state = state.read(cx);
            (state.index, state.parallax)
        };
        // `tabIndex={0}`: the corridor takes the focus, and its arrow keys, from a click or Tab.
        let focus = keyed_focus(window, cx, child_id(&self.id, "focus"), true);
        let active = self.active_layer_index.unwrap_or(internal);
        let count = self.layers.len();
        let parallax = if self.enable_parallax { parallax } else { (0., 0.) };

        let set_index: SetIndex = {
            let state = state.clone();
            let on_change = self.on_layer_change.clone();
            Rc::new(move |index, window, cx| {
                let clamped = index.clamp(0, count.saturating_sub(1) as isize) as usize;
                if let Some(on_change) = &on_change {
                    on_change(clamped, window, cx);
                } else {
                    state.update(cx, |state, cx| {
                        state.index = clamped;
                        cx.notify();
                    });
                }
            })
        };

        let rem = window.rem_size();
        let perspective = self.perspective_depth;
        // `preserve-3d` draws the nearer cards over the farther ones; among cards as near, the later one is on top.
        let mut visible: Vec<(usize, i32, DepthLayer)> = self
            .layers
            .into_iter()
            .enumerate()
            .map(|(index, layer)| (index, index as i32 - active as i32, layer))
            .filter(|(_, offset, _)| offset.abs() <= 3)
            .collect();
        // The cards are `<button>`s, which Tab reaches in their order; they are drawn farthest first, so each one's
        // focus is kept by an empty element, placed in their order before them.
        let select = |index: usize| {
            let set_index = set_index.clone();
            move |window: &mut Window, cx: &mut App| set_index(index as isize, window, cx)
        };
        let card_focus = |window: &mut Window, cx: &mut App, layer: &DepthLayer| {
            keyed_focus(
                window,
                cx,
                child_id(&child_id(&self.id, layer.id.clone()), "focus"),
                true,
            )
        };
        let focus_stops: Vec<AnyElement> = visible
            .iter()
            .map(|(index, _, layer)| {
                let select = select(*index);
                div()
                    .id(child_id(&child_id(&self.id, layer.id.clone()), "focus-stop"))
                    .absolute()
                    .size_0()
                    .track_focus(&card_focus(window, cx, layer))
                    .on_click(move |_, window, cx| select(window, cx))
                    .into_any_element()
            })
            .collect();
        visible.sort_by_key(|(index, offset, _)| (std::cmp::Reverse(offset.abs()), *index));
        let pointers: Vec<Pointer> = visible
            .iter()
            .map(|(_, _, layer)| {
                let key = child_id(&self.id, layer.id.clone());
                Pointer::new(window, cx, child_id(&key, "pointer"))
            })
            .collect();
        // Only the topmost card under the pointer is hovered, as in a browser.
        let topmost_hovered = pointers.iter().rposition(|pointer| pointer.hovered);

        let mut cards = Vec::with_capacity(visible.len());
        for (place, ((index, offset, layer), pointer)) in visible.into_iter().zip(pointers).enumerate() {
            let key = child_id(&self.id, layer.id.clone());
            let (x, y, z, scale, opacity) = layer_pose(offset);
            let follow = 1. - offset.abs() as f32 * 0.2;
            let spring = Spring::SMOOTH;
            let x = motion::animate(window, cx, child_id(&key, "x"), x + parallax.0 * follow, spring);
            let y = motion::animate(window, cx, child_id(&key, "y"), y + parallax.1 * follow, spring);
            let z = motion::animate(window, cx, child_id(&key, "z"), z, spring);
            let scale = motion::animate(window, cx, child_id(&key, "scale"), scale, spring);
            let opacity = motion::animate(window, cx, child_id(&key, "opacity"), opacity, spring);
            let is_current = offset == 0;
            let focused = motion::animate(
                window,
                cx,
                child_id(&key, "current"),
                if is_current { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let card_focus = card_focus(window, cx, &layer);
            let card_focus_shown = is_focus_visible(&card_focus, window, cx);
            let hovered = motion::animate(
                window,
                cx,
                child_id(&key, "hovered"),
                if topmost_hovered == Some(place) && !is_current {
                    1.
                } else {
                    0.
                },
                Tween::TAILWIND,
            );

            // The perspective divides the offset from the middle and the size alike.
            let projection = perspective / (perspective - z);
            let size = scale * projection;
            let select = select(index);
            let card = layer_card(&theme, key, layer, index, size, focused, hovered, opacity)
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.focus(&card_focus, cx);
                    window.prevent_default();
                })
                .on_click(move |_, window, cx| select(window, cx))
                // The page's `:focus-visible` outline, shrunk with the card.
                .when(card_focus_shown, |card| {
                    card.child(outline_with_border(
                        theme.rounded_2xl() * size,
                        1.,
                        2. * size,
                        2. * size,
                        theme.indicator_active,
                    ))
                });
            let card = RemScaled {
                rem: rem * size,
                child: pointer.track(card).into_any_element(),
            };
            cards.push(
                div().absolute().inset_0().flex().items_center().justify_center().child(
                    div()
                        .relative()
                        .left(px(x * projection))
                        .top(px(y * projection))
                        .child(card),
                ),
            );
        }

        let keys = set_index.clone();
        // `focus-visible:outline-none focus-visible:ring-2 ring-[var(--indicator-active)] focus:ring-2
        // focus:ring-white/20`
        let ring = if is_focus_visible(&focus, window, cx) {
            Some(theme.indicator_active)
        } else if focus.is_focused(window) {
            Some(gpui::white().opacity(0.2))
        } else {
            None
        };
        let (track, leave, measure) = (state.clone(), state.clone(), state.clone());
        let enable_parallax = self.enable_parallax;
        div()
            .id(self.id.clone())
            .track_focus(&focus)
            .relative()
            .w_full()
            .h_96()
            .rounded(theme.rounded_2xl())
            .bg(theme.bg)
            .border_1()
            .border_color(theme.border)
            .overflow_hidden()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .when_some(ring, |corridor, ring| {
                corridor.shadow(vec![shadow(0., 0., 0., 2., ring)])
            })
            .on_key_down(
                move |event: &KeyDownEvent, window, cx| match event.keystroke.key.as_str() {
                    _ if crate::focus::modified_move(&event.keystroke) => {}
                    "right" | "down" => {
                        keys(active as isize + 1, window, cx);
                        cx.stop_propagation();
                    }
                    "left" | "up" => {
                        keys(active as isize - 1, window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                if !enable_parallax {
                    return;
                }
                track.update(cx, |state, cx| {
                    let Bounds { origin, size } = state.bounds;
                    if size.width <= px(0.) || size.height <= px(0.) {
                        return;
                    }
                    let x = (event.position.x - origin.x) / size.width - 0.5;
                    let y = (event.position.y - origin.y) / size.height - 0.5;
                    state.parallax = (x * 15., y * 15.);
                    cx.notify();
                })
            })
            .on_hover(move |hovered, _, cx| {
                if !*hovered {
                    leave.update(cx, |state, cx| {
                        state.parallax = (0., 0.);
                        cx.notify();
                    });
                }
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .max_w(px(512.))
                    .h_56()
                    .children(focus_stops)
                    .children(cards),
            )
            .child(controls(window, cx, &self.id, active, count, set_index, &theme))
            .child(layout::on_bounds(move |bounds, _, cx| {
                measure.update(cx, |state, _| state.bounds = bounds)
            }))
    }
}

/// A card, drawn at `size` of its own: its ground and border fade to the focused card's as `focused` goes to 1,
/// and its border to the hovered one as `hovered` does.
#[allow(clippy::too_many_arguments)]
fn layer_card(
    theme: &Theme,
    key: ElementId,
    layer: DepthLayer,
    index: usize,
    size: f32,
    focused: f32,
    hovered: f32,
    opacity: f32,
) -> gpui::Stateful<gpui::Div> {
    let bg = motion::mix_css(theme.surface.opacity(0.9), theme.surface_raised, focused);
    let border = motion::mix_css(
        motion::mix_css(theme.border.opacity(0.6), theme.border_hover, hovered),
        theme.border,
        focused,
    );
    let shadows = if focused > 0.5 {
        vec![shadow(0., 20. * size, 50. * size, 0., gpui::black().opacity(0.6))]
    } else {
        vec![
            shadow(0., 4. * size, 6. * size, -size, gpui::black().opacity(0.1)),
            shadow(0., 2. * size, 4. * size, -2. * size, gpui::black().opacity(0.1)),
        ]
    };
    div()
        .id(key)
        .relative()
        .w_80()
        .p_5()
        .rounded(theme.rounded_2xl() * size)
        .border_1()
        .border_color(border)
        .bg(bg)
        .shadow(shadows)
        .opacity(opacity.clamp(0., 1.))
        .cursor_pointer()
        // The card is a `<button>`, which browsers center the text in.
        .text_center()
        .when_some(layer.title, |card, title| {
            card.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb_2()
                    .child(
                        div()
                            .tw_text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary)
                            .child(TrackedText::new(title, -0.025)),
                    )
                    .child(
                        div()
                            .text_size(rems(9. / 16.))
                            .font_family(theme.font_mono.clone())
                            .text_color(theme.text_subtle)
                            .child(format!("0{}", index + 1)),
                    ),
            )
        })
        .when_some(layer.subtitle, |card, subtitle| {
            card.child(
                div()
                    .text_size(rems(11. / 16.))
                    .text_color(theme.text_secondary)
                    .mb_3()
                    .child(subtitle),
            )
        })
        .child(div().tw_text_xs().text_color(theme.text_primary).child(layer.content))
}

/// The arrows and the dots under the cards.
fn controls(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    active: usize,
    count: usize,
    set_index: SetIndex,
    theme: &Theme,
) -> impl IntoElement {
    let arrow = |window: &mut Window, cx: &mut App, name: &'static str, icon: IconName, to: isize, disabled: bool| {
        let key = child_id(id, name);
        let pointer = Pointer::new(window, cx, child_id(&key, "pointer"));
        // Out of the tab order while `disabled`.
        let focus = keyed_focus(window, cx, child_id(&key, "focus"), true);
        let focus_shown = !disabled && is_focus_visible(&focus, window, cx);
        let color: Hsla = if pointer.hovered && !disabled {
            gpui::white()
        } else {
            theme.text_subtle
        };
        let set_index = set_index.clone();
        let button = div()
            .id(key)
            .relative()
            .p_1()
            .rounded_full()
            .child(Icon::new(icon).size(px(16.)).color(color))
            .map(|button| {
                if disabled {
                    button.opacity(0.3).cursor_not_allowed()
                } else {
                    button
                        .cursor_pointer()
                        .track_focus(&focus)
                        .on_click(move |_, window, cx| set_index(to, window, cx))
                }
            })
            // The page's `:focus-visible` outline.
            .when(focus_shown, |button| {
                button.child(focus_visible(px(12.), theme.indicator_active))
            });
        pointer.track(button)
    };
    let previous = arrow(
        window,
        cx,
        "previous",
        IconName::ChevronLeft,
        active as isize - 1,
        active == 0,
    );
    let next = arrow(
        window,
        cx,
        "next",
        IconName::ChevronRight,
        active as isize + 1,
        active + 1 >= count,
    );
    let dots: Vec<AnyElement> = (0..count)
        .map(|index| {
            let key = child_id(id, format!("dot-{index}"));
            let is_active = index == active;
            let width = motion::animate(
                window,
                cx,
                child_id(&key, "width"),
                if is_active { 16. } else { 6. },
                Tween::TAILWIND,
            );
            let lit = motion::animate(
                window,
                cx,
                child_id(&key, "lit"),
                if is_active { 1. } else { 0. },
                Tween::TAILWIND,
            );
            let set_index = set_index.clone();
            let hover: Hsla = rgb(0x4a4a4a).into();
            let focus = keyed_focus(window, cx, child_id(&key, "focus"), true);
            let focus_shown = is_focus_visible(&focus, window, cx);
            div()
                .id(key)
                .relative()
                .h(px(6.))
                .w(px(width))
                .rounded_full()
                .cursor_pointer()
                .bg(motion::mix_css(theme.surface_hover, rgb(0xfafafa), lit))
                .when(!is_active, |dot| dot.hover(move |style| style.bg(hover)))
                .track_focus(&focus)
                .on_click(move |_, window, cx| set_index(index as isize, window, cx))
                // The page's `:focus-visible` outline.
                .when(focus_shown, |dot| {
                    dot.child(focus_visible(px(3.), theme.indicator_active))
                })
                .into_any_element()
        })
        .collect();

    div()
        .absolute()
        .bottom_4()
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .bg(theme.surface.opacity(0.9))
                .px_3()
                .py_1p5()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .child(previous)
                .child(div().flex().items_center().gap_1p5().children(dots))
                .child(next),
        )
}

#[cfg(test)]
mod tests {
    use super::layer_pose;

    #[test]
    fn layers_recede_and_fade_with_their_distance() {
        assert_eq!(layer_pose(0), (0., 0., 0., 1., 1.));
        let (x, y, z, scale, opacity) = layer_pose(-2);
        assert_eq!((x, y, z), (-90., -40., -240.));
        assert!((scale - 0.76).abs() < 1e-6 && (opacity - 0.25).abs() < 1e-6);
        // The scale stops at 0.65 and the opacity at 0.2.
        assert_eq!(layer_pose(3).3, 0.65);
        assert_eq!(layer_pose(3).4, 0.2);
    }
}
