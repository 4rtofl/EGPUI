// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Before After Slider (<https://easyui.site/components/before-after-slider>).
//!
//! ## Differences from EasyUI
//!
//! - `before` and `after` are [`BeforeAfterImage`]s. An image's `imageClassName` is the CSS filters EasyUI's example
//!   uses it for: [`BeforeAfterImage::brightness`], [`BeforeAfterImage::contrast`] and
//!   [`BeforeAfterImage::saturate`], applied in the order Tailwind's classes apply them. GPUI has no `filter`, so the
//!   loaded picture's pixels are filtered once, on a background thread, and the image shows when they are ready.
//! - The labels' `backdrop-blur-md` is not drawn: their half-transparent black is laid over the sharp image.
//! - EasyUI's `ring-1` around the image is not visible on easyui.site, as the inline `box-shadow` replaces it, and is
//!   not drawn here either.
//! - `alt` is kept, and nothing reads it out; the slider's `aria-*` and its hidden instructions are not set.
//! - `prefers-reduced-motion` is not followed: GPUI has no such setting. `className` is not offered.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, ClickEvent, ElementId, Entity, FontWeight, Hsla, ImageId, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, Point, RenderImage, RenderOnce, SharedString, Styled, Task, Window, div, prelude::*, px,
    relative,
};

use crate::card_canvas::{cover_picture, hex, hexa, key, load_picture};
use crate::focus::{is_focus_visible, keyed_focus, outline};
use crate::layout::Measured;
use crate::motion::{self, Easing, Spring, Tween};
use crate::path_icon::PathIcon;
use crate::photo;
use crate::pointer;
use crate::pressable::scaled;
use crate::tailwind::{NEUTRAL_100, NEUTRAL_900, TailwindShadow, TailwindText};
use crate::theme::{ActiveTheme, shadow};

/// The axis a [`BeforeAfterSlider`] compares along, and its divider is dragged along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BeforeAfterSliderOrientation {
    /// The before image on the left, the after image on the right.
    #[default]
    Horizontal,
    /// The before image on top, the after image at the bottom.
    Vertical,
}

/// The CSS filters of an image, each 1 when it changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Filters {
    brightness: f32,
    contrast: f32,
    saturate: f32,
}

impl Filters {
    const NONE: Self = Self {
        brightness: 1.,
        contrast: 1.,
        saturate: 1.,
    };

    /// `[red, green, blue]` through `brightness()`, `contrast()` and `saturate()` in turn: the order Tailwind's
    /// `filter` lists them in, whatever the order of the classes. Each clamps to 0 to 1, as the browser's 8-bit
    /// channels do.
    fn apply(&self, rgb: [f32; 3]) -> [f32; 3] {
        let [r, g, b] = rgb.map(|channel| {
            let bright = (channel * self.brightness).clamp(0., 1.);
            ((bright - 0.5) * self.contrast + 0.5).clamp(0., 1.)
        });
        let s = self.saturate;
        let gray = 0.213 * r + 0.715 * g + 0.072 * b;
        [r, g, b].map(|channel| (gray + (channel - gray) * s).clamp(0., 1.))
    }

    /// The BGRA `pixels` through [`Filters::apply`], their alpha kept.
    fn apply_to(&self, pixels: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(pixels.len());
        for pixel in pixels.as_chunks::<4>().0 {
            let channel = |at: usize| f32::from(pixel[at]) / 255.;
            let [r, g, b] = self.apply([channel(2), channel(1), channel(0)]);
            out.extend([b, g, r].map(|channel| (channel * 255.).round() as u8));
            out.push(pixel[3]);
        }
        out
    }
}

/// One side of a [`BeforeAfterSlider`]. Use images of the same size on both sides for a true comparison.
#[derive(Clone, Debug)]
pub struct BeforeAfterImage {
    src: SharedString,
    alt: SharedString,
    label: Option<SharedString>,
    filters: Filters,
}

impl BeforeAfterImage {
    /// The image at `src`, a web address (the app needs an HTTP client) or a path of the app's assets; `alt` says
    /// what it shows.
    pub fn new(src: impl Into<SharedString>, alt: impl Into<SharedString>) -> Self {
        Self {
            src: src.into(),
            alt: alt.into(),
            label: None,
            filters: Filters::NONE,
        }
    }

    /// The label in its corner: "Before" or "After" when not given.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// CSS's `brightness()` of the image: 0.9 for Tailwind's `brightness-90`.
    pub fn brightness(mut self, amount: f32) -> Self {
        self.filters.brightness = amount;
        self
    }

    /// CSS's `contrast()` of the image: 0.95 for Tailwind's `contrast-95`.
    pub fn contrast(mut self, amount: f32) -> Self {
        self.filters.contrast = amount;
        self
    }

    /// CSS's `saturate()` of the image: 0.5 for Tailwind's `saturate-50`.
    pub fn saturate(mut self, amount: f32) -> Self {
        self.filters.saturate = amount;
        self
    }

    /// What the image shows.
    pub fn alt(&self) -> &SharedString {
        &self.alt
    }
}

type ChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App) + 'static>;

/// Two images laid over each other and split by a line that is dragged, or moved with the keys, across them.
///
/// ```no_run
/// use egpui::{BeforeAfterImage, BeforeAfterSlider};
/// # fn view() -> impl gpui::IntoElement {
/// BeforeAfterSlider::new(
///     "loft",
///     BeforeAfterImage::new("https://example.com/before.jpg", "The loft before"),
///     BeforeAfterImage::new("https://example.com/after.jpg", "The loft after"),
/// )
/// .initial_position(30.)
/// # }
/// ```
#[derive(IntoElement)]
pub struct BeforeAfterSlider {
    id: ElementId,
    before: BeforeAfterImage,
    after: BeforeAfterImage,
    orientation: BeforeAfterSliderOrientation,
    initial_position: f32,
    show_labels: bool,
    show_percentage: bool,
    aspect_ratio: Option<f32>,
    on_change: Option<ChangeHandler>,
}

impl BeforeAfterSlider {
    /// `before` on the left of `after`, split in the middle. `id` tells it apart from the other elements of its
    /// parent.
    pub fn new(id: impl Into<ElementId>, before: BeforeAfterImage, after: BeforeAfterImage) -> Self {
        Self {
            id: id.into(),
            before,
            after,
            orientation: BeforeAfterSliderOrientation::Horizontal,
            initial_position: 50.,
            show_labels: true,
            show_percentage: true,
            aspect_ratio: None,
            on_change: None,
        }
    }

    /// The axis of the comparison (`orientation`).
    pub fn orientation(mut self, orientation: BeforeAfterSliderOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Where the divider starts and a double click puts it back, from 0 to 100 (`initialPosition`). The divider moves
    /// there when this changes.
    pub fn initial_position(mut self, position: f32) -> Self {
        self.initial_position = position;
        self
    }

    /// Whether the labels are shown in the corners (`showLabels`).
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Whether the percentage is shown by the handle while it is hovered, dragged or focused (`showPercentage`).
    pub fn show_percentage(mut self, show: bool) -> Self {
        self.show_percentage = show;
        self
    }

    /// The width divided by the height: 16/10 when not given, or 4/5 for a vertical comparison (`aspectRatio`).
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.aspect_ratio = Some(ratio);
        self
    }

    /// Runs `handler` with the divider's position, from 0 to 100, each time the user moves it (`onChange`).
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// How far the middle of the handle stays from the ends of the image.
const INSET: f32 = 22.;
/// The handle's width and height.
const HANDLE: f32 = 32.;
/// `cubic-bezier(0.23, 1, 0.32, 1)`, of the divider and of the percentage.
const EASE_OUT: Easing = Easing::CubicBezier(0.23, 1., 0.32, 1.);

/// EasyUI's `clampPosition`.
fn clamp_position(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0., 100.) } else { 50. }
}

/// Where the middle of the handle is for the divider at `position`, along an image `length` long: CSS's
/// `clamp(22px, position%, calc(100% - 22px))` as its share of the length and its px.
fn handle_offset(position: f32, length: f32) -> (f32, f32) {
    let at = position / 100. * length;
    // CSS's `clamp()` takes the lower bound where the two cross.
    if at < INSET || length < 2. * INSET {
        (0., INSET)
    } else if at > length - INSET {
        (1., -INSET)
    } else {
        (position / 100., 0.)
    }
}

/// The position `key` moves the divider to from `position`, by EasyUI's `handleKeyDown`.
fn key_position(key: &str, shift: bool, vertical: bool, position: f32) -> Option<f32> {
    let step = if shift { 10. } else { 1. };
    Some(match (key, vertical) {
        ("up" | "left", true) | ("left" | "down", false) => position - step,
        ("down" | "right", true) | ("right" | "up", false) => position + step,
        ("pageup", _) => position + 10.,
        ("pagedown", _) => position - 10.,
        ("home", _) => 0.,
        ("end", _) => 100.,
        _ => return None,
    })
}

struct SliderState {
    position: f32,
    /// The `initial_position` the position was last set from.
    initial: f32,
    dragging: bool,
    hovered: bool,
}

/// Changes `state` with `change`, and draws the slider again.
fn update(state: &Entity<SliderState>, cx: &mut App, change: impl FnOnce(&mut SliderState)) {
    state.update(cx, |state, cx| {
        change(state);
        cx.notify();
    });
}

/// EasyUI's `commitPosition`.
fn commit(
    state: &Entity<SliderState>,
    on_change: &Option<ChangeHandler>,
    position: f32,
    window: &mut Window,
    cx: &mut App,
) {
    let position = clamp_position(position);
    if position == state.read(cx).position {
        return;
    }
    update(state, cx, |state| state.position = position);
    if let Some(on_change) = on_change {
        on_change(&position, window, cx);
    }
}

/// A picture with filters applied, and the work that is making it.
struct Filtered {
    of: (ImageId, Filters),
    picture: Option<Arc<RenderImage>>,
    _work: Task<()>,
}

/// `picture` through `filters`, once a background thread has made it: made once and kept under `key`.
fn filtered(
    window: &mut Window,
    cx: &mut App,
    key: ElementId,
    picture: Arc<RenderImage>,
    filters: Filters,
) -> Option<Arc<RenderImage>> {
    let kept = window.use_keyed_state(key, cx, |_, _| None::<Filtered>);
    if filters == Filters::NONE {
        return Some(picture);
    }
    let of = (picture.id, filters);
    if let Some(kept) = kept.read(cx)
        && kept.of == of
    {
        return kept.picture.clone();
    }
    let made = cx.background_executor().spawn(async move {
        let size = picture.size(0);
        let pixels = filters.apply_to(picture.as_bytes(0)?);
        photo::picture(u32::from(size.width), u32::from(size.height), pixels)
    });
    let state = kept.downgrade();
    let work = cx.spawn(async move |cx| {
        let made = made.await;
        state
            .update(cx, |kept, cx| {
                if let Some(kept) = kept {
                    kept.picture = made;
                    cx.notify();
                }
            })
            .ok();
    });
    let before = kept.update(cx, |kept, _| {
        kept.replace(Filtered {
            of,
            picture: None,
            _work: work,
        })
    });
    if let Some(picture) = before.and_then(|before| before.picture) {
        window.drop_image(picture).ok();
    }
    None
}

impl RenderOnce for BeforeAfterSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            before,
            after,
            orientation,
            initial_position,
            show_labels,
            show_percentage,
            aspect_ratio,
            on_change,
        } = self;
        let vertical = orientation == BeforeAfterSliderOrientation::Vertical;
        let theme = cx.theme().clone();
        let reset = clamp_position(initial_position);

        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| SliderState {
            position: reset,
            initial: reset,
            dragging: false,
            hovered: false,
        });
        if state.read(cx).initial != reset {
            state.update(cx, |state, _| {
                state.initial = reset;
                state.position = reset;
            });
        }
        let &SliderState {
            position,
            dragging,
            hovered,
            ..
        } = state.read(cx);
        let focus = keyed_focus(window, cx, key(&id, "focus"), true);
        let focused = focus.is_focused(window);
        let ring = is_focus_visible(&focus, window, cx);

        // The divider, the image under it and the handle move together: at once while dragging.
        let glide = Tween::new(if dragging { 0. } else { 0.3 }, EASE_OUT);
        let split = motion::animate(window, cx, key(&id, "split"), position / 100., glide);
        let stage = Measured::new(window, cx, key(&id, "stage"));
        let (share, offset) = match stage.bounds(cx).map(|bounds| bounds.size) {
            Some(size) => {
                let length = f32::from(if vertical { size.height } else { size.width });
                let (share, offset) = handle_offset(position, length);
                (
                    motion::animate(window, cx, key(&id, "handle-share"), share, glide),
                    motion::animate(window, cx, key(&id, "handle-offset"), offset, glide),
                )
            }
            None => (position / 100., 0.),
        };
        let scale = motion::animate(
            window,
            cx,
            key(&id, "handle-scale"),
            if dragging {
                1.08
            } else if hovered {
                1.04
            } else {
                1.
            },
            Spring::new(420., 32., 1.),
        );

        let mut image = |name: &'static str, image: &BeforeAfterImage| {
            let picture = load_picture(&image.src, window, cx)?.ok()?;
            let picture = filtered(window, cx, key(&id, name), picture, image.filters)?;
            Some(cover_picture(picture, [RADIUS; 4]))
        };
        let after_image = image("after-image", &after);
        let before_image = image("before-image", &before);
        // `clip-path: inset(…)`: the before image, laid out over the whole stage, in a box that ends at the divider.
        let size = stage.bounds_or_default(cx).size;
        let revealed = div()
            .absolute()
            .top_0()
            .left_0()
            .overflow_hidden()
            .map(|clip| {
                if vertical {
                    clip.w_full().h(relative(split))
                } else {
                    clip.h_full().w(relative(split))
                }
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(size.width)
                    .h(size.height)
                    .children(before_image),
            );

        // `shadow-[0_0_0_1px_rgba(0,0,0,0.12)]`: a line on each side, which GPUI's shadow would draw under it too.
        let divider = div()
            .absolute()
            .bg(gpui::white().opacity(0.9))
            .map(|line| {
                if vertical {
                    line.left_0().right_0().h(px(1.)).top(relative(split)).mt(px(-0.5))
                } else {
                    line.top_0().bottom_0().w(px(1.)).left(relative(split)).ml(px(-0.5))
                }
            })
            .child(outline(px(0.), 1., 0., gpui::black().opacity(0.12)));

        let label = |text: SharedString| {
            div()
                .absolute()
                .flex()
                .items_center()
                .rounded_full()
                .bg(gpui::black().opacity(0.45))
                .px_2p5()
                .py_1()
                .text_size(px(11.5))
                .line_height(relative(1.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(gpui::white().opacity(0.95))
                .child(text)
                .child(outline(px(99.), 1., 0., gpui::white().opacity(0.15)))
        };
        let labels = show_labels.then(|| {
            let before = before.label.clone().unwrap_or_else(|| "Before".into());
            let after = after.label.clone().unwrap_or_else(|| "After".into());
            [
                label(before).left_3().top_3(),
                if vertical {
                    label(after).bottom_3().left_3()
                } else {
                    label(after).right_3().top_3()
                },
            ]
        });

        let percentage = percentage(
            window,
            cx,
            &id,
            position,
            vertical,
            show_percentage && (hovered || dragging || focused),
            theme.is_dark(),
        );

        let side = px(HANDLE * scale);
        let knob = {
            let hover = state.clone();
            let (keys, on_change) = (state.clone(), on_change.clone());
            div()
                .id(key(&id, "handle"))
                .track_focus(&focus)
                .absolute()
                .top(-side / 2.)
                .left(-side / 2.)
                .size(side)
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(gpui::white())
                .shadow(vec![shadow(
                    0.,
                    2. * scale,
                    10. * scale,
                    0.,
                    gpui::black().opacity(0.22),
                )])
                .map(|knob| {
                    if dragging {
                        knob.cursor_grabbing()
                    } else {
                        knob.cursor_grab()
                    }
                })
                .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                // As in EasyUI, going from the handle onto the image hides the percentage.
                .on_hover(move |hovered, _, cx| update(&hover, cx, |state| state.hovered = *hovered))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
                        return;
                    }
                    let position = keys.read(cx).position;
                    if let Some(next) = key_position(&event.keystroke.key, modifiers.shift, vertical, position) {
                        cx.stop_propagation();
                        commit(&keys, &on_change, next, window, cx);
                    }
                })
                .child(chevrons(vertical, 14. * scale))
                .map(|knob| {
                    let round = side / 2.;
                    if ring {
                        // `ring-2 ring-white/90 ring-offset-2 ring-offset-black/25`: the offset lies over the ring.
                        knob.child(outline(round, 4. * scale, 0., gpui::white().opacity(0.9)))
                            .child(outline(round, 2. * scale, 0., gpui::black().opacity(0.25)))
                    } else {
                        knob.child(outline(round, scale, 0., gpui::black().opacity(0.1)))
                    }
                })
        };
        let handle = div()
            .absolute()
            .map(|handle| {
                if vertical {
                    handle.left(relative(0.5)).top(relative(share)).mt(px(offset))
                } else {
                    handle.top(relative(0.5)).left(relative(share)).ml(px(offset))
                }
            })
            .child(knob)
            .children(percentage);

        // `positionFromPointer`
        let from_pointer = {
            let stage = stage.clone();
            move |at: Point<Pixels>, cx: &App| {
                let bounds = stage.bounds_or_default(cx);
                let (along, length) = if vertical {
                    (at.y - bounds.top(), bounds.size.height)
                } else {
                    (at.x - bounds.left(), bounds.size.width)
                };
                f32::from(along) / f32::from(length) * 100.
            }
        };
        let following = dragging.then(|| {
            let (moved, released) = (state.clone(), state.clone());
            let (from_pointer, on_change) = (from_pointer.clone(), on_change.clone());
            pointer::follow(
                move |event, window, cx| {
                    let position = from_pointer(event.position, cx);
                    commit(&moved, &on_change, position, window, cx);
                },
                move |_, _, cx| update(&released, cx, |state| state.dragging = false),
            )
        });

        let (hover, pressed, clicked) = (state.clone(), state.clone(), state);
        let on_reset = on_change.clone();
        let mut frame = div()
            .id(id)
            .relative()
            .w_full()
            .rounded(px(RADIUS))
            .bg(hex(if theme.is_dark() { 0x0f0f10 } else { NEUTRAL_100 }))
            .shadow(vec![
                shadow(0., 1., 2., 0., gpui::black().opacity(0.04)),
                shadow(0., 18., 36., -28., gpui::black().opacity(0.2)),
            ])
            .map(|frame| {
                if vertical {
                    frame.cursor_ns_resize()
                } else {
                    frame.cursor_ew_resize()
                }
            })
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, _, cx| {
                update(&hover, cx, |state| {
                    if *hovered || !state.dragging {
                        state.hovered = *hovered;
                    }
                })
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                // `event.preventDefault()`: a press does not move the focus.
                window.prevent_default();
                update(&pressed, cx, |state| {
                    state.dragging = true;
                    state.hovered = true;
                });
                let position = from_pointer(event.position, cx);
                commit(&pressed, &on_change, position, window, cx);
            })
            .on_click(move |event: &ClickEvent, window, cx| {
                if !event.is_keyboard() && event.click_count() == 2 {
                    commit(&clicked, &on_reset, reset, window, cx);
                }
            })
            .child(stage.probe())
            .children(after_image)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .rounded(px(RADIUS))
                    .child(revealed)
                    .child(divider)
                    .children(labels.into_iter().flatten())
                    .child(handle),
            )
            .children(following);
        frame.style().aspect_ratio = Some(aspect_ratio.unwrap_or(if vertical { 4. / 5. } else { 16. / 10. }));
        frame
    }
}

/// `rounded-[20px]`
const RADIUS: f32 = 20.;

/// EasyUI's `ChevronPair`, `size` px high.
fn chevrons(vertical: bool, size: f32) -> impl IntoElement {
    let paths: &[&str] = if vertical {
        &["M17 9L12 4L7 9", "M17 15L12 20L7 15"]
    } else {
        &["m9 7-5 5 5 5", "m15 7 5 5-5 5"]
    };
    PathIcon::stroked(paths, 2., px(size), hex(NEUTRAL_900))
}

/// The percentage by the handle while `shown`, placed from the middle of the handle: above it, or on its right for a
/// vertical comparison.
fn percentage(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    position: f32,
    vertical: bool,
    shown: bool,
    dark: bool,
) -> Option<impl IntoElement + use<>> {
    let tween = Tween::new(0.16, EASE_OUT);
    let opacity = motion::presence(window, cx, key(id, "percentage"), shown, tween)?;
    // `exit` only fades: the scale stays where it is.
    let scale = motion::animate_from(window, cx, key(id, "percentage-scale"), 0.94, 1., tween);
    let (ground, ink, ring): (Hsla, Hsla, Hsla) = if dark {
        (hex(0x121213), hex(NEUTRAL_100), hexa(0xffffff, 0.1))
    } else {
        (gpui::white(), hex(NEUTRAL_900), hexa(0x000000, 0.08))
    };
    let text: SharedString = format!("{}%", position.round()).into();
    let line = |element: gpui::Div, scale: f32| {
        element
            .text_size(px(11.5 * scale))
            .line_height(relative(1.5))
            .font_weight(FontWeight::MEDIUM)
            .tw_tabular_nums()
            .whitespace_nowrap()
    };
    // The box at its full size, which the scaled one is drawn about the middle of.
    let pill = line(div(), 1.)
        .relative()
        .flex_none()
        .px_2()
        .py_0p5()
        .text_color(gpui::transparent_black())
        .child(text.clone())
        .child(
            line(scaled(scale), scale)
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(ground)
                .tw_shadow_sm()
                .text_color(ink)
                .child(text)
                .child(outline(px(99.), scale, 0., ring)),
        );
    // Wide enough for "100%", to put the pill against one of its sides or in its middle.
    let room = 120.;
    let reach = HANDLE / 2. + 10.;
    let place = div().absolute().flex().w(px(room)).opacity(opacity);
    Some(if vertical {
        place
            .left(px(reach))
            .top(px(-room / 2.))
            .h(px(room))
            .items_center()
            .child(pill)
    } else {
        let place = place.bottom(px(reach)).child(pill);
        if position < 16. {
            place.left(px(-HANDLE / 2.))
        } else if position > 84. {
            place.right(px(-HANDLE / 2.)).justify_end()
        } else {
            place.left(px(-room / 2.)).justify_center()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // A wrong order or matrix only shifts the colors a little, which a picture does not show.
    #[test]
    fn filters_follow_css() {
        let filters = Filters {
            brightness: 0.9,
            contrast: 0.95,
            saturate: 0.5,
        };
        // White: 0.9, then 0.88; gray keeps its value through `saturate`.
        for channel in filters.apply([1., 1., 1.]) {
            assert!((channel - 0.88).abs() < 1e-5, "{channel}");
        }
        // Red after the first two is (0.88, 0.025, 0.025): a gray of 0.207115, halfway to which each channel goes.
        let [r, g, b] = filters.apply([1., 0., 0.]);
        assert!((r - 0.543_557).abs() < 1e-4, "{r}");
        assert!((g - 0.116_057).abs() < 1e-4 && (b - g).abs() < 1e-6, "{g} {b}");
        // The bytes are blue first, and the alpha is kept.
        let pixels = filters.apply_to(&[0, 0, 255, 128]);
        assert_eq!(pixels, [30, 30, 139, 128]);
    }

    #[test]
    fn the_handle_stays_inside_the_image() {
        assert_eq!(handle_offset(50., 544.), (0.5, 0.));
        assert_eq!(handle_offset(0., 544.), (0., 22.));
        assert_eq!(handle_offset(100., 544.), (1., -22.));
        assert_eq!(handle_offset(4., 544.), (0., 22.));
        assert_eq!(handle_offset(5., 544.), (0.05, 0.));
        // Too short for both insets, the lower one wins, as in CSS.
        assert_eq!(handle_offset(100., 30.), (0., 22.));
    }

    #[test]
    fn keys_follow_the_axis() {
        assert_eq!(key_position("up", false, false, 50.), Some(51.));
        assert_eq!(key_position("up", false, true, 50.), Some(49.));
        assert_eq!(key_position("down", true, true, 50.), Some(60.));
        assert_eq!(key_position("pageup", true, true, 50.), Some(60.));
        assert_eq!(key_position("enter", false, true, 50.), None);
    }
    // The gallery's scripted clicks are all single ones.
    #[gpui::test]
    fn a_double_click_puts_the_divider_back(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;

        use gpui::{Modifiers, MouseDownEvent, MouseUpEvent, point};

        let seen: Rc<RefCell<Vec<f32>>> = Rc::default();
        let (_, cx) = cx.add_window_view({
            let seen = seen.clone();
            move |_, _| crate::focus::Holder {
                draw: Rc::new(move || {
                    let seen = seen.clone();
                    let image = || BeforeAfterImage::new("", "");
                    let slider = BeforeAfterSlider::new("slider", image(), image())
                        .initial_position(40.)
                        .on_change(move |position, _, _| seen.borrow_mut().push(*position));
                    div().w(px(400.)).child(slider).into_any_element()
                }),
                keys: Default::default(),
            }
        });
        // The image is measured in the first frame.
        for _ in 0..3 {
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
        let position = point(px(300.), px(50.));
        for click_count in 1..=2 {
            cx.simulate_event(MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count,
                first_mouse: false,
            });
            cx.simulate_event(MouseUpEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count,
            });
        }
        assert_eq!(*seen.borrow(), [75., 40.]);
    }
}
