//! EasyUI's OriginDropdown (<https://easyui.site/components/origin-dropdown>).
//!
//! ## EasyUI との違い
//!
//! - Escape で閉じる操作は、EasyUI では画面のどこにフォーカスがあっても効きます。ここでは trigger を押したときに
//!   部品にフォーカスを移し、部品にフォーカスがある間に効きます
//! - 項目の `icon`（EasyUI では ReactNode）は、[`IconName`] で受けます
//! - menu の `scale`（0.96 倍から）は、menu の地・枠・影に掛け、項目の大きさは変えていません。出てくる向きの動き
//!   （`x`・`y`）は余白を動かしています
//! - EasyUI の左右の `origin-right-top`・`origin-left-top` は Tailwind に無い名前で効かず、ブラウザでは中心から
//!   大きくなります。ここでも左右は中心からにしています

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, FontWeight, Hsla, IntoElement, MouseDownEvent, ParentElement,
    Pixels, RenderOnce, SharedString, Styled, Window, canvas, deferred, div, prelude::*, px, radians, relative, rgb,
};

use crate::icon::{Icon, IconName};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::pressable::{self, child_id};
use crate::tailwind::ROSE_400;
use crate::tailwind::TailwindText;
use crate::theme::ActiveTheme;

/// The side of the trigger an [`OriginDropdown`]'s menu opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DropdownSide {
    /// Above.
    Top,
    /// To the right.
    Right,
    /// Below.
    #[default]
    Bottom,
    /// To the left.
    Left,
}

impl DropdownSide {
    /// Where the menu starts from (EasyUI's `sideTransform`): toward the trigger.
    fn offset(self) -> (f32, f32) {
        match self {
            DropdownSide::Top => (0., 8.),
            DropdownSide::Bottom => (0., -8.),
            DropdownSide::Left => (8., 0.),
            DropdownSide::Right => (-8., 0.),
        }
    }
}

type SelectHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// An action in an [`OriginDropdown`]'s menu.
#[derive(Clone)]
pub struct OriginDropdownItem {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    destructive: bool,
    disabled: bool,
    on_select: Option<SelectHandler>,
}

impl OriginDropdownItem {
    /// An action named `id`, shown as `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            destructive: false,
            disabled: false,
            on_select: None,
        }
    }

    /// A smaller line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows the action in red.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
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

/// A dropdown whose menu grows out of the side of the trigger it opens on.
///
/// ```no_run
/// use egpui::{DropdownSide, OriginDropdown, OriginDropdownItem};
/// # fn view() -> impl gpui::IntoElement {
/// OriginDropdown::new("account")
///     .side(DropdownSide::Bottom)
///     .items([
///         OriginDropdownItem::new("p", "Profile").description("Manage account"),
///         OriginDropdownItem::new("o", "Sign out").destructive(true),
///     ])
/// # }
/// ```
#[derive(IntoElement)]
pub struct OriginDropdown {
    id: ElementId,
    trigger: Option<AnyElement>,
    items: Vec<OriginDropdownItem>,
    children: Vec<AnyElement>,
    side: DropdownSide,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenHandler>,
    placeholder: SharedString,
}

impl OriginDropdown {
    /// A closed dropdown opening below a trigger labeled "Open menu".
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            items: Vec::new(),
            children: Vec::new(),
            side: DropdownSide::default(),
            open: None,
            default_open: false,
            on_open_change: None,
            placeholder: "Open menu".into(),
        }
    }

    /// What the trigger shows before its chevron, in place of the placeholder.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// The actions in the menu; children, if any, are shown in their place.
    pub fn items(mut self, items: impl IntoIterator<Item = OriginDropdownItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The side the menu opens on.
    pub fn side(mut self, side: DropdownSide) -> Self {
        self.side = side;
        self
    }

    /// Makes the parent hold whether the menu is open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the menu starts open, while the dropdown holds it itself.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Runs `handler` with whether the menu should be open, when it opens or closes.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// The trigger's text when no trigger is given.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl ParentElement for OriginDropdown {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Where the dropdown and its menu were last drawn, to tell a click outside both.
#[derive(Default)]
struct Drawn {
    root: Bounds<Pixels>,
    menu: Option<Bounds<Pixels>>,
}

type SetOpen = Rc<dyn Fn(bool, &mut Window, &mut App)>;

impl RenderOnce for OriginDropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let default_open = self.default_open;
        let internal = window.use_keyed_state(child_id(&id, "open"), cx, |_, _| default_open);
        let focus = window.use_keyed_state(child_id(&id, "focus"), cx, |_, cx| cx.focus_handle());
        let drawn = window.use_keyed_state(child_id(&id, "drawn"), cx, |_, _| Drawn::default());
        let open = self.open.unwrap_or(*internal.read(cx));
        let focus_handle = focus.read(cx).clone();

        let set_open: SetOpen = {
            let controlled = self.open.is_some();
            let internal = internal.clone();
            let on_open_change = self.on_open_change.clone();
            Rc::new(move |next, window, cx| {
                if !controlled {
                    internal.update(cx, |open, cx| {
                        *open = next;
                        cx.notify();
                    });
                }
                if let Some(on_open_change) = &on_open_change {
                    on_open_change(&next, window, cx);
                }
            })
        };

        let rotation = motion::animate(
            window,
            cx,
            child_id(&id, "chevron"),
            if open { 180. } else { 0. },
            Spring::SNAPPY,
        );
        let presence = motion::presence(window, cx, child_id(&id, "menu"), open, Spring::SNAPPY);

        let trigger_id = child_id(&id, "trigger");
        let pointer = pressable::pointer(window, cx, &trigger_id);
        let hovered = pointer.read(cx).hovered;
        let hover = motion::animate(
            window,
            cx,
            child_id(&trigger_id, "hover"),
            if hovered { 1. } else { 0. },
            Tween::tailwind(0.15),
        );
        let theme = cx.theme().clone();

        let trigger = div()
            .id(trigger_id)
            .flex()
            .items_center()
            .gap_2()
            .px_3p5()
            .h_9()
            .tw_text_xs()
            .font_weight(FontWeight::MEDIUM)
            .rounded(theme.rounded_lg())
            .border_1()
            .border_color(motion::mix(theme.border, theme.border_hover, hover))
            .bg(motion::mix(theme.surface, theme.surface_raised, hover))
            .text_color(theme.text_primary)
            .cursor_pointer()
            .child(match self.trigger {
                Some(trigger) => trigger,
                None => div().child(self.placeholder.clone()).into_any_element(),
            })
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(14.))
                    .color(theme.text_secondary)
                    .rotate(radians(rotation.to_radians())),
            );
        let trigger = pressable::track_pointer(trigger, &pointer).on_click({
            let set_open = set_open.clone();
            let focus_handle = focus_handle.clone();
            move |_, window, cx| {
                window.focus(&focus_handle);
                set_open(!open, window, cx);
            }
        });

        let side = self.side;
        let menu = presence.map(|progress| {
            let (x, y) = side.offset();
            let (scale, away) = if open {
                (motion::lerp(0.96, 1., progress), 1. - progress)
            } else {
                (motion::lerp(0.97, 1., progress), 0.4 * (1. - progress))
            };
            let content = if self.children.is_empty() {
                let items = self.items.into_iter().map(|item| {
                    let color: Hsla = if item.destructive {
                        rgb(ROSE_400).into()
                    } else {
                        theme.text_primary
                    };
                    let disabled = item.disabled;
                    let on_select = item.on_select.clone();
                    let set_open = set_open.clone();
                    div()
                        .id(ElementId::NamedChild(Box::new(child_id(&id, "item")), item.id.clone()))
                        .w_full()
                        .flex()
                        .items_start()
                        .gap_2p5()
                        .px_3()
                        .py_2()
                        .tw_text_xs()
                        .text_color(color)
                        .map(|row| {
                            if disabled {
                                row.opacity(0.3)
                            } else {
                                row.cursor_pointer().hover(|row| row.bg(theme.surface_raised)).on_click(
                                    move |_, window, cx| {
                                        if let Some(on_select) = &on_select {
                                            on_select(window, cx);
                                        }
                                        set_open(false, window, cx);
                                    },
                                )
                            }
                        })
                        .children(item.icon.map(|icon| {
                            div()
                                .mt_0p5()
                                .child(Icon::new(icon).size(px(14.)).color(theme.text_secondary))
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .line_height(relative(1.25))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(item.label),
                                )
                                .children(item.description.map(|description| {
                                    div()
                                        .text_size(px(10.))
                                        .mt_0p5()
                                        .text_color(theme.text_muted)
                                        .child(description)
                                })),
                        )
                });
                div().flex().flex_col().children(items).into_any_element()
            } else {
                div().children(self.children).into_any_element()
            };

            // The ground grows from EasyUI's `origin-*`: the corner by the trigger above and below, the center beside.
            let shrink = relative(1. - scale);
            let ground = match side {
                DropdownSide::Bottom => div().absolute().left_0().top_0().right(shrink).bottom(shrink),
                DropdownSide::Top => div().absolute().left_0().bottom_0().right(shrink).top(shrink),
                DropdownSide::Left | DropdownSide::Right => pressable::scaled(scale),
            };
            let drawn_menu = drawn.clone();
            let placed = div()
                .absolute()
                .min_w(px(200.))
                .py(px(7.))
                .px(px(1.))
                .opacity(progress.clamp(0., 1.))
                .map(|menu| match side {
                    DropdownSide::Top => menu.left(px(x * away)).bottom(relative(1.)).mb(px(8. - y * away)),
                    DropdownSide::Bottom => menu.left(px(x * away)).top(relative(1.)).mt(px(8. + y * away)),
                    DropdownSide::Left => menu.top(px(y * away)).right(relative(1.)).mr(px(8. - x * away)),
                    DropdownSide::Right => menu.top(px(y * away)).left(relative(1.)).ml(px(8. + x * away)),
                })
                .child(
                    ground
                        .rounded(theme.rounded_lg())
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.surface)
                        .shadow(theme.shadow_elevated.clone()),
                )
                .child(div().relative().child(content))
                .child(
                    canvas(
                        move |bounds, _, cx| drawn_menu.update(cx, |drawn, _| drawn.menu = Some(bounds)),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                );
            deferred(placed).with_priority(1)
        });

        // While open, a press anywhere outside the dropdown and its menu closes it (EasyUI's `mousedown` on
        // `document`).
        let watcher = {
            let drawn = drawn.clone();
            let set_open = set_open.clone();
            canvas(
                {
                    let drawn = drawn.clone();
                    move |bounds, _, cx| {
                        drawn.update(cx, |drawn, _| {
                            drawn.root = bounds;
                            drawn.menu = None;
                        })
                    }
                },
                move |_, _, window, _| {
                    if !open {
                        return;
                    }
                    let drawn = drawn.clone();
                    let set_open = set_open.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase != DispatchPhase::Capture {
                            return;
                        }
                        let inside = {
                            let drawn = drawn.read(cx);
                            drawn.root.contains(&event.position)
                                || drawn.menu.is_some_and(|menu| menu.contains(&event.position))
                        };
                        if !inside {
                            set_open(false, window, cx);
                        }
                    });
                },
            )
            .absolute()
            .size_full()
        };

        div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .track_focus(&focus_handle)
            .on_key_down({
                let set_open = set_open.clone();
                move |event, window, cx| {
                    if open && event.keystroke.key == "escape" {
                        set_open(false, window, cx);
                    }
                }
            })
            .child(watcher)
            .child(trigger)
            .children(menu)
    }
}
