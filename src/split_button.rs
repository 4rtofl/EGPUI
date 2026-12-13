//! EasyUI's Split Button (<https://easyui.site/components/split-button>).
//!
//! ## EasyUI との違い
//!
//! - フォーカスとキー操作（menu の上下・Home・End・Enter・Space・Escape・Tab）のために、`Entity`（[`Render`]）です。
//!   `cx.new(|cx| SplitButton::new("Deploy", cx).options(…))` で作ります
//! - menu で Tab を押すと、EasyUI では menu が閉じる途中の最初の項目にフォーカスが移り、menu が消えるとフォーカスが
//!   外れます（次の Tab は Split Button の次の要素へ移ります）。ここでは、すぐに Split Button の次の要素へ移します。
//!   menu の項目は Tab で止まりません（GPUI は menu を最後に描くので、項目が Tab の並びの最後に入るからです）
//! - menu の項目のアイコン（EasyUI の `icon` は ReactNode）は、[`IconName`] で受けます
//! - menu の `scale`（0.96 倍から、右上を中心に）は、menu の地・枠・影に掛け、項目の大きさは変えていません。上下の
//!   動き（`y`）は `relative()` の `top` を動かしています
//! - 押したときの 0.98 倍（`active:scale`）は、それぞれのボタンの地とフォーカスの輪に掛け、中身の大きさは変えていません
//! - ボタンの影（`shadow-*`）は、EasyUI でもボタンを包む `overflow-hidden` に切られてほとんど見えないので、描いて
//!   いません
//! - `prefers-reduced-motion` はありません

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, ElementId, FocusHandle, Focusable, FontWeight, Hsla, IntoElement,
    KeyDownEvent, ParentElement, Pixels, Render, SharedString, Styled, Window, canvas, deferred, div, prelude::*, px,
    radians, relative, rgb, rgba,
};

use crate::focus;
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::pressable::{self, ACTIVE_KEYS, CLICK_KEYS, child_id};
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
    /// The primary action's and the chevron's `<button>`s, tab stops unless disabled, and the menu
    /// (`tabIndex={-1}`), which takes the focus when it opens.
    primary_focus: FocusHandle,
    chevron_focus: FocusHandle,
    menu_focus: FocusHandle,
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
            primary_focus: cx.focus_handle(),
            chevron_focus: cx.focus_handle(),
            menu_focus: cx.focus_handle(),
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

    /// Moves the focus to `handle`: from a key, it shows its `:focus-visible` outline, as in a browser.
    fn focus(handle: &FocusHandle, from_key: bool, window: &mut Window, cx: &mut App) {
        if from_key {
            focus::focus_from_key(handle, window, cx);
        } else {
            window.focus(handle);
        }
    }

    fn toggle(&mut self, from_key: bool, window: &mut Window, cx: &mut Context<Self>) {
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
            Self::focus(&self.menu_focus, from_key, window, cx);
        }
        cx.notify();
    }

    /// EasyUI's `closeMenu`: the focus goes back to the chevron.
    fn close(&mut self, from_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        Self::focus(&self.chevron_focus, from_key, window, cx);
        cx.notify();
    }

    fn select(&mut self, index: usize, from_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(option) = self.options.get(index) else {
            return;
        };
        if option.disabled {
            return;
        }
        if let Some(on_select) = option.on_select.clone() {
            on_select(window, cx);
        }
        self.close(from_key, window, cx);
    }

    /// Tab on the open menu closes it and goes on from the chevron (see the module's notes); Shift+Tab goes back to
    /// the chevron, the element before the menu.
    fn tab_out(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        if event.keystroke.modifiers.shift {
            focus::focus_from_key(&self.chevron_focus, window, cx);
            cx.stop_propagation();
        } else {
            window.focus(&self.chevron_focus);
            focus::tab(event, window, cx);
        }
        cx.notify();
    }

    /// EasyUI's `handleMenuKeyDown`, on the focused menu.
    fn menu_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open || event.keystroke.modifiers.control || event.keystroke.modifiers.alt {
            return;
        }
        let enabled = self.enabled_indices();
        let key = event.keystroke.key.as_str();
        if enabled.is_empty() {
            match key {
                "escape" => self.close(true, window, cx),
                // `preventDefault`: the focus stays on the menu, which then leaves.
                "tab" => {
                    self.open = false;
                    cx.notify();
                }
                _ => return,
            }
            cx.stop_propagation();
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
                self.select(self.active_index, true, window, cx);
                cx.stop_propagation();
                return;
            }
            "escape" => {
                self.close(true, window, cx);
                cx.stop_propagation();
                return;
            }
            "tab" => {
                self.tab_out(event, window, cx);
                return;
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Focusable for SplitButton {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.primary_focus.clone()
    }
}

/// Tailwind's `ease-out` and `duration-200` of both buttons' `transition-[background-color,border-color,box-shadow,
/// transform]` (which `cn` keeps over their `transition-colors`): the hover's colors and `active:scale-[0.98]`.
const BUTTON_TRANSITION: Tween = Tween::new(0.2, Easing::CubicBezier(0., 0., 0.2, 1.));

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
            Tween::ease_in_out(0.12).into()
        };
        let presence = motion::presence(window, cx, child_id(&id, "menu"), self.open, menu_transition);

        let half = |which: Half, window: &mut Window, cx: &mut Context<Self>| -> AnyElement {
            let key = child_id(&id, if which == Half::Primary { "primary" } else { "toggle" });
            let focus = match which {
                Half::Primary => self.primary_focus.clone(),
                Half::Chevron => self.chevron_focus.clone(),
            }
            .tab_stop(enabled);
            let pointer = pressable::pointer(window, cx, &key);
            let now = *pointer.read(cx);
            let active_key = pressable::key_press(window, cx, &key, "active-key", &focus);
            let click_key = pressable::key_press(window, cx, &key, "click-key", &focus);
            let active = now.pressed || *active_key.read(cx);
            let scale = motion::animate(
                window,
                cx,
                child_id(&key, "scale"),
                if active && enabled { 0.98 } else { 1. },
                BUTTON_TRANSITION,
            );
            let hover = motion::animate(
                window,
                cx,
                child_id(&key, "hover"),
                if now.hovered && enabled { 1. } else { 0. },
                BUTTON_TRANSITION,
            );
            // `.focus-ring`: its color does not move, as `outline-color` is not in the transition. The buttons'
            // group clips it (`overflow-hidden`): only the side next to the other button shows.
            let outline = (enabled && focus::is_focus_visible(&focus, window, cx))
                .then(|| pressable::scaled(scale).child(focus::focus_ring(px(0.), theme.accent_ring)));
            let pick = |(rest, hovered): (Hsla, Hsla)| motion::mix_css(rest, hovered, hover);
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
                button = pressable::track_key_press(button, &active_key, ACTIVE_KEYS);
                button = pressable::track_key_press(button, &click_key, CLICK_KEYS);
                button = button.cursor_pointer().track_focus(&focus);
            }
            let button = button.children(outline);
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
                                // A key that went down on the menu (which moved the focus here) does not click.
                                if event.is_keyboard() && !*click_key.read(cx) {
                                    return;
                                }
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
                        button.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                            // A key that went down on the menu (which moved the focus here) does not click.
                            if event.is_keyboard() && !*click_key.read(cx) {
                                return;
                            }
                            this.toggle(event.is_keyboard(), window, cx)
                        }))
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
                        .top_0()
                        .left_0()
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

        // The menu matches `:where([tabindex]):focus-visible` after a key opened it.
        let menu_outline = focus::is_focus_visible(&self.menu_focus, window, cx);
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
                            .on_click(cx.listener(move |this, _, window, cx| this.select(index, false, window, cx)))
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
                .id(child_id(&id, "menu-box"))
                .track_focus(&self.menu_focus)
                .on_key_down(cx.listener(Self::menu_key_down))
                .absolute()
                .right_0()
                .map(|menu| match self.placement {
                    Placement::Bottom => menu.top(relative(1.)).mt(px(8. + shift)),
                    Placement::Top => menu.bottom(relative(1.)).mb(px(8. - shift)),
                })
                .min_w(px(160.))
                // `p-1` and the 1px border, which the ground below draws out of the flow.
                .p(px(5.))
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
                        ])
                        .when(menu_outline, |ground| {
                            ground.child(
                                pressable::border_box(1.)
                                    .child(focus::focus_visible(theme.rounded_xl(), theme.indicator_active)),
                            )
                        }),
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
                    .top_0()
                    .left_0()
                    .size_full(),
                );
            deferred(placed).with_priority(1)
        });

        div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_none()
            .on_mouse_down_out(cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                if this.open && !this.menu.contains(&event.position) {
                    this.open = false;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .overflow_hidden()
                    .when(!enabled, |group| group.opacity(0.3))
                    .child(primary)
                    .child(divider)
                    .child(chevron),
            )
            .children(menu)
    }
}
