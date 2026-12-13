//! EasyUI's Split Button (<https://easyui.site/components/split-button>).
//!
//! ## EasyUI との違い
//!
//! - フォーカスとキー操作（menu の上下・Home・End・Enter・Space・Escape・Tab）のために、`Entity`（[`Render`]）です。
//!   `cx.new(|cx| SplitButton::new("Deploy", cx).options(…))` で作ります
//! - menu の項目のアイコン（EasyUI の `icon` は ReactNode）は、[`IconName`] で受けます
//! - menu の `scale`（0.96 倍から、右上を中心に）は、menu の地・枠・影に掛け、項目の大きさは変えていません。上下の
//!   動き（`y`）は `relative()` の `top` を動かしています
//! - 押したときの 0.98 倍（`active:scale`）は、それぞれのボタンの地に掛け、中身の大きさは変えていません
//! - ボタンの影（`shadow-*`）は、EasyUI でもボタンを包む `overflow-hidden` に切られてほとんど見えないので、描いて
//!   いません
//! - `prefers-reduced-motion` はありません

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, ElementId, FocusHandle, Focusable, FontWeight, Hsla, IntoElement,
    KeyDownEvent, ParentElement, Pixels, Render, SharedString, Styled, Window, canvas, deferred, div, prelude::*, px,
    radians, relative, rgb, rgba,
};

use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::pressable::{self, child_id, css_transition};
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, Theme, shadow};

/// The size of a [`SplitButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SplitButtonSize {
    /// Extra-small text.
    Sm,
    /// Small text.
    #[default]
    Md,
    /// Base text.
    Lg,
}

/// The look of a [`SplitButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SplitButtonVariant {
    /// The light call to action (dark on a light theme).
    #[default]
    Primary,
    /// The raised control.
    Secondary,
    /// Red.
    Danger,
    /// Blue.
    Info,
}

type SelectHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// An action in a [`SplitButton`]'s menu.
#[derive(Clone)]
pub struct SplitButtonOption {
    value: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    on_select: Option<SelectHandler>,
}

impl SplitButtonOption {
    /// An action named `value`, shown as `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            on_select: None,
        }
    }

    /// The name of the action.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Dims the action and stops it from being chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` when the action is chosen.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// Where the menu opens: below the button, or above it when there is no room below.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    Bottom,
    Top,
}

/// A primary action fused with a chevron that opens a menu of other actions.
///
/// ```no_run
/// use egpui::{SplitButton, SplitButtonOption};
/// # fn view(cx: &mut gpui::App) -> gpui::Entity<SplitButton> {
/// use gpui::AppContext as _;
/// cx.new(|cx| {
///     SplitButton::new("Deploy", cx).options([
///         SplitButtonOption::new("preview", "Deploy Preview"),
///         SplitButtonOption::new("staging", "Deploy Staging"),
///     ])
/// })
/// # }
/// ```
pub struct SplitButton {
    focus_handle: FocusHandle,
    label: SharedString,
    options: Vec<SplitButtonOption>,
    size: SplitButtonSize,
    variant: SplitButtonVariant,
    disabled: bool,
    on_click: Option<ClickHandler>,
    open: bool,
    placement: Placement,
    active_index: usize,
    /// Where the chevron and the menu were last drawn: to place the menu and to tell a click outside.
    chevron: Bounds<Pixels>,
    menu: Bounds<Pixels>,
}

impl SplitButton {
    /// A primary, medium button whose primary action is labeled `label`, with no options yet.
    pub fn new(label: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            label: label.into(),
            options: Vec::new(),
            size: SplitButtonSize::default(),
            variant: SplitButtonVariant::default(),
            disabled: false,
            on_click: None,
            open: false,
            placement: Placement::Bottom,
            active_index: 0,
            chevron: Bounds::default(),
            menu: Bounds::default(),
        }
    }

    /// The actions in the menu.
    pub fn options(mut self, options: impl IntoIterator<Item = SplitButtonOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// The size of the button.
    pub fn size(mut self, size: SplitButtonSize) -> Self {
        self.size = size;
        self
    }

    /// The look of the button.
    pub fn variant(mut self, variant: SplitButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Dims the button and stops both halves from being clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs `handler` when the primary action is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Whether the menu is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn enabled_indices(&self) -> Vec<usize> {
        (0..self.options.len())
            .filter(|&index| !self.options[index].disabled)
            .collect()
    }

    fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
        } else {
            self.open = true;
            // EasyUI's estimate of the menu's height: 36px an option and 16px of padding.
            let height = px(self.options.len() as f32 * 36. + 16.);
            let below = window.viewport_size().height - self.chevron.bottom();
            let above = self.chevron.top();
            self.placement = if below < height && above > height {
                Placement::Top
            } else {
                Placement::Bottom
            };
            self.active_index = self.enabled_indices().first().copied().unwrap_or(0);
            window.focus(&self.focus_handle);
        }
        cx.notify();
    }

    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(option) = self.options.get(index) else {
            return;
        };
        if option.disabled {
            return;
        }
        if let Some(on_select) = option.on_select.clone() {
            on_select(window, cx);
        }
        self.open = false;
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        let enabled = self.enabled_indices();
        let key = event.keystroke.key.as_str();
        if enabled.is_empty() {
            if key == "escape" || key == "tab" {
                self.open = false;
                cx.notify();
            }
            return;
        }
        let position = enabled.iter().position(|&index| index == self.active_index);
        match key {
            "down" => {
                let next = position.map_or(0, |position| (position + 1) % enabled.len());
                self.active_index = enabled[next];
            }
            "up" => {
                let previous = position.map_or(enabled.len() - 1, |position| {
                    (position + enabled.len() - 1) % enabled.len()
                });
                self.active_index = enabled[previous];
            }
            "home" => self.active_index = enabled[0],
            "end" => self.active_index = enabled[enabled.len() - 1],
            "enter" | "space" => {
                self.select(self.active_index, window, cx);
                return;
            }
            "escape" | "tab" => self.open = false,
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Focusable for SplitButton {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// EasyUI's own snappy spring for this component (not the shared `springSnappy`).
const SPRING_SNAPPY: Spring = Spring::new(400., 25., 0.5);

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors of a variant at rest and hovered: ground, border, text.
struct Colors {
    bg: (Hsla, Hsla),
    border: Option<(Hsla, Hsla)>,
    text: Hsla,
}

impl Colors {
    fn of(variant: SplitButtonVariant, theme: &Theme) -> Self {
        let dark = theme.is_dark();
        match variant {
            SplitButtonVariant::Primary if dark => Colors {
                bg: (hsla(0xf5f5f5), hsla(WHITE)),
                border: None,
                text: hsla(0x050505),
            },
            SplitButtonVariant::Primary => Colors {
                bg: (theme.bg, hsla(0x000000)),
                border: None,
                text: theme.text_primary,
            },
            SplitButtonVariant::Secondary if dark => Colors {
                bg: (theme.surface_raised, theme.surface_hover),
                border: Some((theme.border, theme.border_hover)),
                text: theme.text_primary,
            },
            SplitButtonVariant::Secondary => Colors {
                bg: (hsla(0xf4f4f9), hsla(0xececf2)),
                border: Some((hsla(0xe3e3e8), hsla(0xd2d2d8))),
                text: hsla(0x151515),
            },
            SplitButtonVariant::Danger => Colors {
                bg: if dark {
                    (hsla(0xdc2626).opacity(0.9), hsla(0xef4444))
                } else {
                    (hsla(0xdc2626), hsla(0xe23f3f))
                },
                border: None,
                text: hsla(WHITE),
            },
            SplitButtonVariant::Info => Colors {
                bg: if dark {
                    (hsla(0x3b82f6).opacity(0.9), hsla(0x60a5fa))
                } else {
                    (hsla(0x3b82f6), hsla(0x529bf8))
                },
                border: None,
                text: hsla(WHITE),
            },
        }
    }
}

/// Which half of the button: the primary action or the chevron.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Half {
    Primary,
    Chevron,
}

impl Render for SplitButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id: ElementId = ("split-button", cx.entity_id()).into();
        let theme = cx.theme().clone();
        let colors = Colors::of(self.variant, &theme);
        let size = self.size;
        let radius = px(if size == SplitButtonSize::Lg { 10. } else { 8. });
        let enabled = !self.disabled;

        let rotation = motion::animate(
            window,
            cx,
            child_id(&id, "chevron"),
            if self.open { 180. } else { 0. },
            SPRING_SNAPPY,
        );
        let menu_transition = if self.open {
            motion::Transition::from(SPRING_SNAPPY)
        } else {
            Tween::new(0.12, Easing::EASE_IN_OUT).into()
        };
        let presence = motion::presence(window, cx, child_id(&id, "menu"), self.open, menu_transition);

        let half = |which: Half, window: &mut Window, cx: &mut Context<Self>| -> AnyElement {
            let key = child_id(&id, if which == Half::Primary { "primary" } else { "toggle" });
            let pointer = pressable::pointer(window, cx, &key);
            let now = *pointer.read(cx);
            let scale = motion::animate(
                window,
                cx,
                child_id(&key, "scale"),
                if now.pressed && enabled { 0.98 } else { 1. },
                Tween::new(0.2, Easing::EASE_OUT),
            );
            let hover = motion::animate(
                window,
                cx,
                child_id(&key, "hover"),
                if now.hovered && enabled { 1. } else { 0. },
                css_transition(0.2),
            );
            let pick = |(rest, hovered): (Hsla, Hsla)| motion::mix(rest, hovered, hover);
            let edge = if colors.border.is_some() { 1. } else { 0. };
            let (padding_x, padding_y) = match (which, size) {
                (Half::Primary, SplitButtonSize::Sm) => (14., 6.),
                (Half::Primary, SplitButtonSize::Md) => (20., 10.),
                (Half::Primary, SplitButtonSize::Lg) => (28., 14.),
                (Half::Chevron, SplitButtonSize::Sm) => (8., 6.),
                (Half::Chevron, SplitButtonSize::Md) => (10., 10.),
                (Half::Chevron, SplitButtonSize::Lg) => (12., 14.),
            };
            let ground = pressable::scaled(scale)
                .bg(pick(colors.bg))
                .when_some(colors.border, |ground, border| {
                    ground.border_1().border_color(pick(border))
                })
                .map(|ground| match which {
                    Half::Primary => ground.rounded_l(radius),
                    Half::Chevron => ground.rounded_r(radius),
                });
            let mut button = div()
                .id(key)
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .px(px(padding_x + edge))
                .py(px(padding_y + edge))
                .text_color(colors.text)
                .child(ground);
            button = pressable::track_pointer(button, &pointer);
            if enabled {
                button = button.cursor_pointer();
            }
            match which {
                Half::Primary => {
                    let on_click = self.on_click.clone();
                    let mut content = div().relative().flex().items_center().font_weight(FontWeight::MEDIUM);
                    content = match size {
                        SplitButtonSize::Sm => content.gap_1p5().tw_text_xs(),
                        SplitButtonSize::Md => content.gap_2().tw_text_sm(),
                        SplitButtonSize::Lg => content.gap_2p5().tw_text_base(),
                    };
                    button
                        .when(enabled, |button| {
                            button.on_click(move |event, window, cx| {
                                if let Some(on_click) = &on_click {
                                    on_click(event, window, cx);
                                }
                            })
                        })
                        .child(content.child(self.label.clone()))
                        .into_any_element()
                }
                Half::Chevron => button
                    .when(enabled, |button| {
                        button.on_click(cx.listener(|this, _, window, cx| this.toggle(window, cx)))
                    })
                    .child(
                        div().relative().child(
                            Icon::new(IconName::ChevronDown)
                                .color(colors.text)
                                .rotate(radians(rotation.to_radians())),
                        ),
                    )
                    .child({
                        let this = cx.entity().downgrade();
                        canvas(
                            move |bounds, _, cx| {
                                this.update(cx, |this, _| this.chevron = bounds).ok();
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full()
                    })
                    .into_any_element(),
            }
        };

        let primary = half(Half::Primary, window, cx);
        let chevron = half(Half::Chevron, window, cx);
        let divider = div()
            .my_1p5()
            .w(px(1.))
            .flex_none()
            .bg(if self.variant == SplitButtonVariant::Primary {
                hsla(0x000000).opacity(0.1)
            } else {
                theme.border
            });

        let menu = presence.map(|progress| {
            let entering = self.open;
            let scale = motion::lerp(if entering { 0.96 } else { 0.97 }, 1., progress);
            let shift = if entering {
                motion::lerp(if self.placement == Placement::Bottom { -4. } else { 4. }, 0., progress)
            } else {
                0.
            };
            let menu_text_xs = size == SplitButtonSize::Sm;
            let items = self.options.iter().enumerate().map(|(index, option)| {
                let active = index == self.active_index && !option.disabled;
                let disabled = option.disabled;
                let text = if disabled {
                    theme.text_muted
                } else if active {
                    theme.text_primary
                } else {
                    theme.text_secondary
                };
                div()
                    .id(ElementId::NamedChild(
                        Box::new(child_id(&id, "option")),
                        index.to_string().into(),
                    ))
                    .flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .rounded(theme.rounded_lg())
                    .px_3()
                    .py_2()
                    .font_weight(FontWeight::MEDIUM)
                    .map(|item| {
                        if menu_text_xs {
                            item.tw_text_xs()
                        } else {
                            item.tw_text_sm()
                        }
                    })
                    .text_color(text)
                    .when(active, |item| item.bg(theme.surface_hover))
                    .when(!disabled, |item| {
                        item.cursor_pointer()
                            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                if *hovered && this.active_index != index {
                                    this.active_index = index;
                                    cx.notify();
                                }
                            }))
                            .on_click(cx.listener(move |this, _, window, cx| this.select(index, window, cx)))
                    })
                    .children(option.icon.map(|icon| Icon::new(icon).size(px(14.)).color(text)))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(option.label.clone()),
                    )
            });
            let this = cx.entity().downgrade();
            let placed = div()
                .absolute()
                .right_0()
                .map(|menu| match self.placement {
                    Placement::Bottom => menu.top(relative(1.)).mt(px(8. + shift)),
                    Placement::Top => menu.bottom(relative(1.)).mb(px(8. - shift)),
                })
                .min_w(px(160.))
                .p_1()
                .opacity(progress.clamp(0., 1.))
                .child(
                    // `origin-top-right`: the ground grows from the menu's top right corner.
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .left(relative(1. - scale))
                        .bottom(relative(1. - scale))
                        .rounded(theme.rounded_xl())
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.surface_raised)
                        .shadow(vec![
                            shadow(0., 12., 30., -10., rgba(0x000000cc).into()),
                            shadow(0., 0., 0., 1., rgba(0xffffff0f).into()),
                        ]),
                )
                .child(div().relative().flex().flex_col().children(items))
                .child(
                    canvas(
                        move |bounds, _, cx| {
                            this.update(cx, |this, _| this.menu = bounds).ok();
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                );
            deferred(placed).with_priority(1)
        });

        div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_none()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down_out(cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                if this.open && !this.menu.contains(&event.position) {
                    this.open = false;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .when(!enabled, |group| group.opacity(0.3))
                    .child(primary)
                    .child(divider)
                    .child(chevron),
            )
            .children(menu)
    }
}
