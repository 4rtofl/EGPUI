//! EasyUI's Sidebar (<https://easyui.site/components/sidebar>).
//!
//! ## EasyUI との違い
//!
//! - 項目の `icon`（ReactNode）は [`IconName`] で受け、項目の文字の色で 18px に描く。
//! - `header`・`footer` は、畳まれているかを受け取って要素を返す関数で受ける（`useSidebar` の代わり）。EasyUI は、
//!   畳まれているとき `header` の 2 つ目からの子を CSS で隠すが、GPUI では子を選んで隠せないので、関数の側で出し分ける。
//! - `className` は [`Styled`] で受け、広い画面の `aside` に足す。
//! - `md:`（768px）は、ウィンドウの幅で分ける。
//! - 今の項目の背景・子の点（`layoutId`）と hover の背景は、項目の位置を毎フレーム測って動かす。hover の背景は、
//!   hover したときの位置ではなく、その項目の今の位置へ動く。
//! - 狭い画面の引き出しを左へドラッグして閉じる動き（framer-motion の `drag`）は、マウスの位置を追って写す（3px 動いて
//!   から追い、`dragElastic` 0.5 で半分だけ動き、離したときに 80px より左か 400px/s より速く左へ動いていれば閉じ、
//!   そうでなければ spring 200/40 で戻る）。開いている間に背景のスクロールを止める動き（`body` の `overflow: hidden`）と、
//!   `backdrop-blur-[2px]` は無い。引き出しはウィンドウの最後に描くので、Tab で引き出しの項目へ移る順も、ページの
//!   ほかの要素の後になる（EasyUI は `aside` のすぐ後）。
//! - ⌘B / Ctrl+B と Esc は、フォーカスの場所によらず受け取る（GPUI の `observe_keystrokes`）。
//! - `tabular-nums`・`aria-*` は無い。

use std::collections::HashSet;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ClickEvent, DispatchPhase, ElementId, Entity, FontWeight, Hsla, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Refineable, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, canvas, div, point, prelude::*, px, rgb,
};

use crate::focus::{self, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::nav_layout::{Hover, Measured, fixed, glide, key, key_n, measure, on_window_key, ring, use_measured};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::{
    NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800, NEUTRAL_900, NEUTRAL_950,
};
use crate::theme::ActiveTheme;
use crate::truncate::TruncatedText;

const SPRING: Spring = Spring::new(420., 36., 0.8);
const EXPANDED: f32 = 248.;
const COLLAPSED: f32 = 56.;
const FADE: Tween = Tween::ease_in_out(0.15);
const LIST: Tween = Tween::new(0.22, Easing::CubicBezier(0.32, 0.72, 0., 1.));
const CHEVRON: Tween = Tween::tailwind(0.2);
const TIP: Tween = Tween::ease_in_out(0.12);
/// framer-motion's spring back to the drag constraints, with `dragElastic` and no momentum.
const SNAP_BACK: Spring = Spring::new(200., 40., 1.);

/// A link under a [`SidebarItem`].
#[derive(Clone)]
pub struct SidebarChild {
    id: SharedString,
    label: SharedString,
    badge: Option<SharedString>,
}

impl SidebarChild {
    /// A link labelled `label`, told apart by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            badge: None,
        }
    }

    /// A count or tag after the label.
    pub fn badge(mut self, badge: impl ToString) -> Self {
        self.badge = Some(badge.to_string().into());
        self
    }
}

/// A link of a [`Sidebar`], or a group of links when it has children.
#[derive(Clone)]
pub struct SidebarItem {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    children: Vec<SidebarChild>,
}

impl SidebarItem {
    /// A link labelled `label`, told apart by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            children: Vec::new(),
        }
    }

    /// The icon before the label, the only thing shown when the sidebar is collapsed.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A count or tag after the label.
    pub fn badge(mut self, badge: impl ToString) -> Self {
        self.badge = Some(badge.to_string().into());
        self
    }

    /// The links it opens to, instead of being a link itself.
    pub fn children(mut self, children: impl IntoIterator<Item = SidebarChild>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

/// A group of [`SidebarItem`]s, with a title above them.
#[derive(Clone)]
pub struct SidebarSection {
    title: Option<SharedString>,
    items: Vec<SidebarItem>,
}

impl SidebarSection {
    /// A group of `items` without a title.
    pub fn new(items: impl IntoIterator<Item = SidebarItem>) -> Self {
        Self {
            title: None,
            items: items.into_iter().collect(),
        }
    }

    /// The title above the items (a line when the sidebar is collapsed).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App) + 'static>;
type Slot = Box<dyn FnOnce(bool) -> AnyElement + 'static>;
type Action = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type Setter = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A side navigation that collapses to its icons (⌘B), and becomes a drawer below 768px.
///
/// ```no_run
/// use egpui::{IconName, Sidebar, SidebarItem, SidebarSection};
/// # fn view() -> impl gpui::IntoElement {
/// Sidebar::new("sidebar")
///     .sections([SidebarSection::new([
///         SidebarItem::new("home", "Home").icon(IconName::LayoutGrid),
///         SidebarItem::new("inbox", "Inbox").icon(IconName::Mail).badge(4),
///     ])])
///     .active_id("home")
///     .on_active_change(|id, _, _| println!("open {id}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    sections: Vec<SidebarSection>,
    active_id: SharedString,
    on_active_change: Option<Handler<SharedString>>,
    header: Option<Slot>,
    footer: Option<Slot>,
    collapsed: Option<bool>,
    default_collapsed: bool,
    on_collapsed_change: Option<Handler<bool>>,
    mobile_open: Option<bool>,
    on_mobile_open_change: Option<Handler<bool>>,
    style: StyleRefinement,
}

impl Sidebar {
    /// An empty sidebar. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            sections: Vec::new(),
            active_id: SharedString::default(),
            on_active_change: None,
            header: None,
            footer: None,
            collapsed: None,
            default_collapsed: false,
            on_collapsed_change: None,
            mobile_open: None,
            on_mobile_open_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The groups of links.
    pub fn sections(mut self, sections: impl IntoIterator<Item = SidebarSection>) -> Self {
        self.sections = sections.into_iter().collect();
        self
    }

    /// The id of the current link.
    pub fn active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.active_id = id.into();
        self
    }

    /// Runs `handler` with the id of the link that was clicked.
    pub fn on_active_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// The element at the top, made from whether the sidebar is collapsed (EasyUI hides all but its first child
    /// then).
    pub fn header<E: IntoElement>(mut self, header: impl FnOnce(bool) -> E + 'static) -> Self {
        self.header = Some(Box::new(move |collapsed| header(collapsed).into_any_element()));
        self
    }

    /// The element at the bottom, above the collapse button, made from whether the sidebar is collapsed.
    pub fn footer<E: IntoElement>(mut self, footer: impl FnOnce(bool) -> E + 'static) -> Self {
        self.footer = Some(Box::new(move |collapsed| footer(collapsed).into_any_element()));
        self
    }

    /// Whether the sidebar is collapsed to its icons, when the parent keeps it.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = Some(collapsed);
        self
    }

    /// Whether the sidebar starts collapsed, when the parent does not keep it.
    pub fn default_collapsed(mut self, collapsed: bool) -> Self {
        self.default_collapsed = collapsed;
        self
    }

    /// Runs `handler` with whether the sidebar is to be collapsed.
    pub fn on_collapsed_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_collapsed_change = Some(Rc::new(handler));
        self
    }

    /// Whether the drawer of narrow windows is open, when the parent keeps it.
    pub fn mobile_open(mut self, open: bool) -> Self {
        self.mobile_open = Some(open);
        self
    }

    /// Runs `handler` with whether the drawer is to be open.
    pub fn on_mobile_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_mobile_open_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Sidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The colors of the sidebar, from Tailwind's neutral scale (and its `dark:` variants).
struct Colors {
    bg: Hsla,
    border: Hsla,
    primary: Hsla,
    muted: Hsla,
    hover_bg: Hsla,
    active_bg: Hsla,
    title: Hsla,
    faint: Hsla,
    badge: Hsla,
    /// `focus-visible:ring-neutral-400/50 dark:focus-visible:ring-neutral-600/60`
    ring: Hsla,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// `outline-none focus-visible:ring-2 focus-visible:ring-neutral-400/50 dark:focus-visible:ring-neutral-600/60` on
/// a button, with `index.css`'s outline, which `outline-none` keeps.
fn focus_outline(
    element: gpui::Stateful<gpui::Div>,
    visible: bool,
    radius: Pixels,
    colors: &Colors,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let indicator = cx.theme().indicator_active;
    element.when(visible, |element| {
        element
            .child(ring(radius, 2., colors.ring))
            .child(focus::focus_visible(radius, indicator))
    })
}

impl Colors {
    fn new(dark: bool) -> Self {
        let pick = |light: u32, dark_color: u32| hsla(if dark { dark_color } else { light });
        Self {
            bg: pick(0xffffff, NEUTRAL_950),
            border: pick(NEUTRAL_200, NEUTRAL_800),
            primary: pick(NEUTRAL_900, 0xffffff),
            muted: pick(NEUTRAL_500, NEUTRAL_400),
            hover_bg: pick(NEUTRAL_100, NEUTRAL_900),
            active_bg: if dark {
                hsla(NEUTRAL_800)
            } else {
                hsla(NEUTRAL_200).alpha(0.7)
            },
            title: pick(NEUTRAL_400, NEUTRAL_500),
            faint: hsla(NEUTRAL_400),
            badge: pick(NEUTRAL_600, NEUTRAL_300),
            ring: if dark {
                hsla(NEUTRAL_600).alpha(0.6)
            } else {
                hsla(NEUTRAL_400).alpha(0.5)
            },
        }
    }
}

struct Drag {
    origin: Pixels,
    dx: f32,
    active: bool,
    samples: Vec<(Instant, f32)>,
}

impl Drag {
    /// framer-motion's velocity of a pan: from the first point at least 0.1s before the last one.
    fn velocity(&self) -> f32 {
        let Some(&(last_at, last_x)) = self.samples.last() else {
            return 0.;
        };
        let from = self
            .samples
            .iter()
            .rev()
            .find(|(at, _)| last_at.duration_since(*at).as_secs_f32() > 0.1)
            .or(self.samples.first());
        match from {
            Some(&(at, x)) if at != last_at => (last_x - x) / last_at.duration_since(at).as_secs_f32(),
            _ => 0.,
        }
    }
}

/// How far the drawer moves for a pointer moved by `dx`: `dragConstraints` 0 with `dragElastic` 0.5 to the left.
fn elastic(dx: f32) -> f32 {
    dx.min(0.) * 0.5
}

struct State {
    collapsed: bool,
    mobile_open: bool,
    was_open: bool,
    drag: Option<Drag>,
    released: Option<(f32, Instant)>,
    exit_offset: f32,
}

impl RenderOnce for Sidebar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let colors = Rc::new(Colors::new(cx.theme().is_dark()));
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            collapsed: self.default_collapsed,
            mobile_open: false,
            was_open: false,
            drag: None,
            released: None,
            exit_offset: 0.,
        });
        let (collapsed, mobile_open) = {
            let state = state.read(cx);
            (
                self.collapsed.unwrap_or(state.collapsed),
                self.mobile_open.unwrap_or(state.mobile_open),
            )
        };
        let set_collapsed: Setter = {
            let (state, controlled, on_change) = (
                state.clone(),
                self.collapsed.is_some(),
                self.on_collapsed_change.clone(),
            );
            Rc::new(move |value, window, cx| {
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.collapsed = value;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(&value, window, cx);
                }
            })
        };
        let set_mobile_open: Setter = {
            let (state, controlled, on_change) = (
                state.clone(),
                self.mobile_open.is_some(),
                self.on_mobile_open_change.clone(),
            );
            Rc::new(move |value, window, cx| {
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.mobile_open = value;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(&value, window, cx);
                }
            })
        };
        let md = window.viewport_size().width >= px(768.);

        on_window_key(window, cx, key(&id, "keys"), {
            let (set_collapsed, set_mobile_open) = (set_collapsed.clone(), set_mobile_open.clone());
            move |keystroke, window, cx| {
                let wide = window.viewport_size().width >= px(768.);
                let modifiers = &keystroke.modifiers;
                if (modifiers.platform || modifiers.control) && keystroke.key.eq_ignore_ascii_case("b") {
                    if wide {
                        set_collapsed(!collapsed, window, cx);
                    } else {
                        set_mobile_open(!mobile_open, window, cx);
                    }
                } else if keystroke.key == "escape" && mobile_open && !wide {
                    set_mobile_open(false, window, cx);
                }
            }
        });

        let content = Content {
            sections: Rc::new(std::mem::take(&mut self.sections)),
            active_id: self.active_id.clone(),
            on_active_change: self.on_active_change.clone(),
            colors: colors.clone(),
        };

        // The drawer of narrow windows, and its backdrop.
        let shown = mobile_open && !md;
        let drawer = motion::presence(window, cx, key(&id, "drawer"), mobile_open, SPRING);
        let backdrop = motion::presence(window, cx, key(&id, "backdrop"), mobile_open, Tween::FRAMER_DEFAULT);
        let drawer = (!md && (drawer.is_some() || backdrop.is_some())).then(|| {
            let now = Instant::now();
            let offset = state.update(cx, |state, _| {
                if shown && !state.was_open {
                    state.exit_offset = 0.;
                }
                state.was_open = shown;
                if let Some(drag) = &state.drag {
                    return if drag.active { elastic(drag.dx) } else { 0. };
                }
                if let Some((from, released)) = state.released {
                    let t = now.duration_since(released).as_secs_f32();
                    if t < SNAP_BACK.duration().as_secs_f32() {
                        return SNAP_BACK.at(from, 0., 0., t).0;
                    }
                    state.released = None;
                }
                state.exit_offset
            });
            if state.read(cx).released.is_some() {
                window.request_animation_frame();
            }
            let viewport = window.viewport_size();
            let width = px(272.).min(viewport.width * 0.85);
            let x = -f32::from(width) * (1. - drawer.unwrap_or(0.)) + offset;
            let close = set_mobile_open.clone();
            let navigate: Action = {
                let close = set_mobile_open.clone();
                Rc::new(move |window, cx| close(false, window, cx))
            };
            let dragging = state.read(cx).drag.is_some();
            let drag_listeners = dragging.then(|| {
                let (state, close) = (state.clone(), set_mobile_open.clone());
                canvas(
                    |_, _, _| {},
                    move |_, _, window, _| {
                        let moved = state.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase != DispatchPhase::Bubble {
                                return;
                            }
                            moved.update(cx, |state, cx| {
                                if let Some(drag) = &mut state.drag {
                                    let now = Instant::now();
                                    drag.dx = f32::from(event.position.x - drag.origin);
                                    drag.active |= drag.dx.abs() >= 3.;
                                    drag.samples.push((now, drag.dx));
                                    drag.samples
                                        .retain(|(at, _)| now.duration_since(*at).as_secs_f32() < 0.25);
                                    cx.notify();
                                }
                            });
                        });
                        let (released, close) = (state.clone(), close.clone());
                        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble {
                                return;
                            }
                            let closing = released.update(cx, |state, cx| {
                                let drag = state.drag.take()?;
                                cx.notify();
                                if !drag.active {
                                    return Some(false);
                                }
                                let offset = elastic(drag.dx);
                                if drag.dx < -80. || drag.velocity() < -400. {
                                    state.exit_offset = offset;
                                    Some(true)
                                } else {
                                    state.released = Some((offset, Instant::now()));
                                    Some(false)
                                }
                            });
                            if closing == Some(true) {
                                close(false, window, cx);
                            }
                        });
                    },
                )
                .absolute()
                .size_0()
            });
            let panel = panel(
                &key(&id, "drawer-panel"),
                &content,
                PanelProps {
                    header: self.header.take(),
                    footer: self.footer.take(),
                    collapsed: false,
                    on_toggle: None,
                    on_navigate: Some(navigate),
                },
                window,
                cx,
            );
            let start_drag = state.clone();
            fixed(
                point(px(0.), px(0.)),
                div()
                    .relative()
                    .w(viewport.width)
                    .h(viewport.height)
                    .child(
                        div()
                            .id(key(&id, "backdrop"))
                            .absolute()
                            .inset_0()
                            .bg(hsla(NEUTRAL_950).alpha(0.4))
                            .opacity(backdrop.unwrap_or(0.).clamp(0., 1.))
                            .occlude()
                            .on_click(move |_, window, cx| close(false, window, cx)),
                    )
                    .child(
                        div()
                            .id(key(&id, "drawer"))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(px(x))
                            .w(width)
                            .overflow_hidden()
                            .border_r_1()
                            .border_color(colors.border)
                            .bg(colors.bg)
                            .shadow(vec![crate::theme::shadow(
                                0.,
                                25.,
                                50.,
                                -12.,
                                gpui::black().alpha(0.25),
                            )])
                            .occlude()
                            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                                start_drag.update(cx, |state, cx| {
                                    state.drag = Some(Drag {
                                        origin: event.position.x,
                                        dx: 0.,
                                        active: false,
                                        samples: vec![(Instant::now(), 0.)],
                                    });
                                    state.released = None;
                                    cx.notify();
                                });
                            })
                            .child(panel)
                            .children(drag_listeners),
                    ),
            )
        });

        if !md {
            return div().children(drawer).into_any_element();
        }

        let width = motion::animate(
            window,
            cx,
            key(&id, "width"),
            if collapsed { COLLAPSED } else { EXPANDED },
            SPRING,
        );
        let on_toggle: Action = Rc::new(move |window, cx| set_collapsed(!collapsed, window, cx));
        let panel = panel(
            &key(&id, "panel"),
            &content,
            PanelProps {
                header: self.header.take(),
                footer: self.footer.take(),
                collapsed,
                on_toggle: Some(on_toggle),
                on_navigate: None,
            },
            window,
            cx,
        );
        let mut aside = div()
            .h_full()
            .w(px(width))
            .flex_none()
            .overflow_hidden()
            .border_r_1()
            .border_color(colors.border)
            .bg(colors.bg)
            .child(panel);
        aside.style().refine(&self.style);
        aside.into_any_element()
    }
}

/// What both the sidebar and the drawer draw.
struct Content {
    sections: Rc<Vec<SidebarSection>>,
    active_id: SharedString,
    on_active_change: Option<Handler<SharedString>>,
    colors: Rc<Colors>,
}

struct PanelProps {
    header: Option<Slot>,
    footer: Option<Slot>,
    collapsed: bool,
    on_toggle: Option<Action>,
    on_navigate: Option<Action>,
}

#[derive(Clone)]
struct Tip {
    label: SharedString,
    x: Pixels,
    y: Pixels,
}

struct PanelState {
    /// The item that had the focus in the last frame, for `onFocus`.
    focused: Option<usize>,
    hovered: Option<usize>,
    hovering: bool,
    tip: Option<Tip>,
    last_tip: Option<Tip>,
    open: HashSet<SharedString>,
}

impl PanelState {
    fn set_tip(&mut self, tip: Option<Tip>) {
        if tip.is_some() {
            self.last_tip = tip.clone();
        }
        self.tip = tip;
    }
}

// Slots: the items by their index among all items, their children after `CHILDREN`, the lists of children after
// `LISTS`, the scrolled content and the collapse button.
const CHILDREN: usize = 1 << 20;
const LISTS: usize = 2 << 20;
const CONTENT: usize = usize::MAX;
const TOGGLE: usize = usize::MAX - 1;

/// The tooltip to the right of the element measured in `slot`, as EasyUI places it.
fn tip_at(measured: &Entity<Measured>, slot: usize, label: SharedString, cx: &App) -> Option<Tip> {
    let bounds = measured.read(cx).get(slot)?;
    Some(Tip {
        label,
        x: bounds.right() + px(10.),
        y: bounds.top() + bounds.size.height / 2.,
    })
}

fn panel(id: &ElementId, content: &Content, props: PanelProps, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = cx.theme().clone();
    let colors = content.colors.clone();
    let collapsed = props.collapsed;
    let active_id = content.active_id.clone();
    let state = window.use_keyed_state(key(id, "state"), cx, |_, _| PanelState {
        focused: None,
        hovered: None,
        hovering: false,
        tip: None,
        last_tip: None,
        open: content
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .filter(|item| item.children.iter().any(|child| child.id == active_id))
            .map(|item| item.id.clone())
            .collect(),
    });
    let measured = use_measured(window, cx, key(id, "bounds"));
    let (hovered, hovering, tip, last_tip) = {
        let state = state.read(cx);
        (state.hovered, state.hovering, state.tip.clone(), state.last_tip.clone())
    };

    let hover_box = hovered
        .and_then(|slot| measured.read(cx).relative(slot, CONTENT))
        .map(|target| {
            let y = motion::animate(window, cx, key(id, "hover-y"), f32::from(target.origin.y), SPRING);
            let height = motion::animate(window, cx, key(id, "hover-h"), f32::from(target.size.height), SPRING);
            let opacity = motion::animate(window, cx, key(id, "hover-o"), if hovering { 1. } else { 0. }, FADE);
            div()
                .absolute()
                .left_2()
                .right_2()
                .top(px(y))
                .h(px(height))
                .rounded(theme.rounded_lg())
                .bg(colors.hover_bg)
                .opacity(opacity.clamp(0., 1.))
        });

    let mut list = div()
        .relative()
        .p_2()
        .flex()
        .flex_col()
        .gap_1()
        .child(measure(&measured, CONTENT))
        .children(hover_box);
    let (mut slot, mut child_slot) = (0, CHILDREN);
    for (section_index, section) in content.sections.iter().enumerate() {
        let mut group = div().flex().flex_col().gap_0p5();
        if let Some(title) = &section.title {
            group = group.child(if collapsed {
                // `my-2`, its margins collapsing with the sections' `space-y-1` and the items' `space-y-0.5`.
                div()
                    .mx_2p5()
                    .mt(px(if section_index == 0 { 8. } else { 4. }))
                    .mb(px(6.))
                    .h_px()
                    .bg(colors.border)
            } else {
                div()
                    .truncate()
                    .px_2p5()
                    .pb_1()
                    .pt_4()
                    .tw_text_xs()
                    .text_color(colors.title)
                    .child(TruncatedText::new(title.clone()))
            });
        }
        for item in &section.items {
            group = group.child(render_item(
                id, content, &props, &state, &measured, item, slot, child_slot, window, cx,
            ));
            slot += 1;
            child_slot += item.children.len();
        }
        list = list.child(group);
    }

    let nav = div()
        .id(key(id, "nav"))
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .on_hover({
            let state = state.clone();
            move |hovered, _, cx| {
                if !hovered {
                    state.update(cx, |state, cx| {
                        state.hovering = false;
                        state.set_tip(None);
                        cx.notify();
                    });
                }
            }
        })
        .child(list);

    let header = props.header.map(|header| {
        div()
            .flex()
            .h(px(56.))
            .flex_none()
            .items_center()
            .overflow_hidden()
            .map(|row| {
                if collapsed {
                    row.w(px(56.)).justify_center()
                } else {
                    row.px_4()
                }
            })
            .child(header(collapsed))
    });

    let toggle = props.on_toggle.clone().map(|on_toggle| {
        let hover = Hover::colors(window, cx, key(id, "toggle-hover"));
        let label = motion::animate(
            window,
            cx,
            key(id, "toggle-label"),
            if collapsed { 0. } else { 1. },
            FADE,
        );
        let color = hover.mix(colors.muted, colors.primary);
        let on_hover = hover.listener();
        let (state, measured) = (state.clone(), measured.clone());
        let focus = keyed_focus(window, cx, key(id, "toggle-focus"), true);
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let toggle = div()
            .id(key(id, "toggle"))
            .track_focus(&focus)
            .relative()
            .flex()
            .h_9()
            .w_full()
            .items_center()
            .gap_3()
            .rounded(theme.rounded_lg())
            .px_2p5()
            .tw_text_sm()
            .text_color(color)
            .bg(hover.mix(colors.hover_bg.alpha(0.), colors.hover_bg))
            .child(measure(&measured, TOGGLE))
            .on_hover(move |hovered, window, cx| {
                on_hover(hovered, window, cx);
                let tip = (*hovered && collapsed)
                    .then(|| tip_at(&measured, TOGGLE, "Expand".into(), cx))
                    .flatten();
                state.update(cx, |state, cx| {
                    state.set_tip(tip);
                    cx.notify();
                });
            })
            .on_click(move |_, window, cx| on_toggle(window, cx))
            .child(
                div()
                    .size_5()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(IconName::PanelLeft).size(px(18.)).color(color)),
            )
            .child(
                div()
                    .flex_1()
                    .whitespace_nowrap()
                    .opacity(label.clamp(0., 1.))
                    .child("Collapse"),
            )
            .when(!collapsed, |toggle| {
                toggle.child(
                    div()
                        .rounded(theme.rounded())
                        .border_1()
                        .border_color(colors.border)
                        .px_1()
                        .font_family(theme.font_sans.clone())
                        .text_size(px(10.))
                        .text_color(colors.faint)
                        .child("⌘B"),
                )
            });
        focus_outline(toggle, focus_visible, theme.rounded_lg(), &colors, cx)
    });
    let footer = props.footer.map(|footer| footer(collapsed));
    let footer = (footer.is_some() || toggle.is_some()).then(|| {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .border_t_1()
            .border_color(colors.border)
            .p_2()
            .children(footer)
            .children(toggle)
    });

    let tip_shown = collapsed && tip.is_some();
    let tip = motion::presence(window, cx, key(id, "tip"), tip_shown, TIP).and_then(|shown| {
        let tip = last_tip?;
        let (bg, text) = if theme.is_dark() {
            (hsla(0xffffff), hsla(NEUTRAL_900))
        } else {
            (hsla(NEUTRAL_900), hsla(0xffffff))
        };
        // `-translate-y-1/2` of the 24px tall tooltip.
        Some(fixed(
            point(tip.x, tip.y - px(12.)),
            div()
                .ml(px(if tip_shown { motion::lerp(-4., 0., shown) } else { 0. }))
                .opacity(shown.clamp(0., 1.))
                .whitespace_nowrap()
                .rounded(theme.rounded_md())
                .bg(bg)
                .px_2()
                .py_1()
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(text)
                .tw_shadow_lg()
                .child(tip.label),
        ))
    });

    div()
        .flex()
        .flex_col()
        .h_full()
        .children(header)
        .child(nav)
        .children(footer)
        .children(tip)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_item(
    id: &ElementId,
    content: &Content,
    props: &PanelProps,
    state: &Entity<PanelState>,
    measured: &Entity<Measured>,
    item: &SidebarItem,
    slot: usize,
    first_child_slot: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let colors = &content.colors;
    let collapsed = props.collapsed;
    let active_id = &content.active_id;
    let has_children = !item.children.is_empty();
    let is_open = has_children && state.read(cx).open.contains(&item.id) && !collapsed;
    let child_active = item.children.iter().any(|child| &child.id == active_id);
    let is_active = !has_children && active_id == &item.id;

    let hover = Hover::colors(window, cx, key_n(id, "item-hover", slot));
    let activeness = motion::animate(
        window,
        cx,
        key_n(id, "item-active", slot),
        if is_active || child_active { 1. } else { 0. },
        Tween::TAILWIND,
    );
    let color = motion::mix_css(hover.mix(colors.muted, colors.primary), colors.primary, activeness);
    // A `<button>`: a tab stop. `onFocus` moves the hover background and the tooltip to it, as `onMouseEnter` does.
    let focus = keyed_focus(window, cx, key_n(id, "item-focus", slot), true);
    let focus_visible = focus::is_focus_visible(&focus, window, cx);
    let focused = focus.is_focused(window);
    let was_focused = state.read(cx).focused == Some(slot);
    if focused != was_focused {
        let tip = (focused && collapsed)
            .then(|| tip_at(measured, slot, item.label.clone(), cx))
            .flatten();
        state.update(cx, |state, cx| {
            if focused {
                state.focused = Some(slot);
                state.hovered = Some(slot);
                state.hovering = true;
                state.set_tip(tip);
            } else {
                state.focused = None;
            }
            cx.notify();
        });
    }

    let pill = is_active.then(|| {
        let offset = glide(window, cx, &key(id, "active"), slot, measured, SPRING);
        div()
            .absolute()
            .left(offset.x)
            .top(offset.y)
            .size_full()
            .rounded(theme.rounded_lg())
            .bg(colors.active_bg)
    });
    let label = motion::animate(
        window,
        cx,
        key_n(id, "label", slot),
        if collapsed { 0. } else { 1. },
        FADE,
    );
    let badge = item.badge.clone().filter(|_| !collapsed).map(|badge| {
        let shown = motion::animate_from(window, cx, key_n(id, "badge", slot), 0., 1., Tween::FRAMER_DEFAULT);
        div()
            .relative()
            .rounded(theme.rounded_md())
            .bg(colors.active_bg)
            .px_1p5()
            .text_size(px(11.))
            .text_color(colors.badge)
            .opacity(shown.clamp(0., 1.))
            .child(badge)
    });
    let chevron = (!collapsed && has_children).then(|| {
        let angle = motion::animate(
            window,
            cx,
            key_n(id, "chevron", slot),
            if is_open { 90. } else { 0. },
            CHEVRON,
        );
        div().relative().flex_none().child(
            Icon::new(IconName::ChevronRight)
                .size(px(14.))
                .color(colors.faint)
                .rotate(gpui::Radians(angle.to_radians())),
        )
    });

    let on_hover = hover.listener();
    let button = div()
        .id(key_n(id, "item", slot))
        .track_focus(&focus)
        .relative()
        .flex()
        .h_9()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme.rounded_lg())
        .px_2p5()
        .tw_text_sm()
        .text_color(color)
        .child(measure(measured, slot))
        .children(pill)
        .child(
            div()
                .relative()
                .size_5()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .children(item.icon.map(|icon| Icon::new(icon).size(px(18.)).color(color))),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .truncate()
                .opacity(label.clamp(0., 1.))
                .child(TruncatedText::new(item.label.clone())),
        )
        .children(badge)
        .children(chevron)
        .on_hover({
            let (state, measured, label) = (state.clone(), measured.clone(), item.label.clone());
            move |hovered, window, cx| {
                on_hover(hovered, window, cx);
                if *hovered {
                    let tip = collapsed.then(|| tip_at(&measured, slot, label.clone(), cx)).flatten();
                    state.update(cx, |state, cx| {
                        state.hovered = Some(slot);
                        state.hovering = true;
                        state.set_tip(tip);
                        cx.notify();
                    });
                }
            }
        })
        .on_click({
            let (state, item_id) = (state.clone(), item.id.clone());
            let on_active_change = content.on_active_change.clone();
            let (on_toggle, on_navigate) = (props.on_toggle.clone(), props.on_navigate.clone());
            move |_: &ClickEvent, window, cx| {
                if !has_children {
                    if let Some(on_active_change) = &on_active_change {
                        on_active_change(&item_id, window, cx);
                    }
                    if let Some(on_navigate) = &on_navigate {
                        on_navigate(window, cx);
                    }
                } else if collapsed {
                    if let Some(on_toggle) = &on_toggle {
                        on_toggle(window, cx);
                    }
                    state.update(cx, |state, cx| {
                        state.open.insert(item_id.clone());
                        cx.notify();
                    });
                } else {
                    state.update(cx, |state, cx| {
                        if !state.open.remove(&item_id) {
                            state.open.insert(item_id.clone());
                        }
                        cx.notify();
                    });
                }
            }
        });

    // The children slide open to their height (`AnimatePresence initial={false}`).
    let list = has_children
        .then(|| {
            let shown = motion::animate(window, cx, key_n(id, "list", slot), if is_open { 1. } else { 0. }, LIST);
            (is_open || shown != 0.).then_some(shown)
        })
        .flatten()
        .map(|shown| {
            let mut children = div()
                .ml(px(19.))
                .flex()
                .flex_col()
                .gap_0p5()
                .border_l_1()
                .border_color(colors.border)
                .py_0p5()
                .pl_3();
            for (index, child) in item.children.iter().enumerate() {
                let child_slot = first_child_slot + index;
                let active = &child.id == active_id;
                let hover = Hover::colors(window, cx, key_n(id, "child-hover", child_slot));
                let activeness = motion::animate(
                    window,
                    cx,
                    key_n(id, "child-active", child_slot),
                    if active { 1. } else { 0. },
                    Tween::TAILWIND,
                );
                let color = motion::mix_css(hover.mix(colors.muted, colors.primary), colors.primary, activeness);
                let focus = keyed_focus(window, cx, key_n(id, "child-focus", child_slot), true);
                let focus_visible = focus::is_focus_visible(&focus, window, cx);
                let dot = active.then(|| {
                    let offset = glide(window, cx, &key(id, "dot"), child_slot, measured, SPRING);
                    div()
                        .absolute()
                        .left(px(-15.5) + offset.x)
                        .top(px(13.) + offset.y)
                        .size_1p5()
                        .rounded_full()
                        .bg(colors.primary)
                });
                let on_hover = hover.listener();
                let state = state.clone();
                let (on_active_change, on_navigate) = (content.on_active_change.clone(), props.on_navigate.clone());
                let child_id = child.id.clone();
                let button = div()
                    .id(key_n(id, "child", child_slot))
                    .track_focus(&focus)
                    .relative()
                    .flex()
                    .h_8()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .rounded(theme.rounded_md())
                    .px_2()
                    .text_size(px(13.))
                    .text_color(color)
                    .child(measure(measured, child_slot))
                    .children(dot)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(TruncatedText::new(child.label.clone())),
                    )
                    .children(
                        child
                            .badge
                            .clone()
                            .map(|badge| div().text_size(px(11.)).text_color(colors.faint).child(badge)),
                    )
                    .on_hover(move |hovered, window, cx| {
                        on_hover(hovered, window, cx);
                        if *hovered {
                            state.update(cx, |state, cx| {
                                state.hovering = false;
                                state.set_tip(None);
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |_, window, cx| {
                        if let Some(on_active_change) = &on_active_change {
                            on_active_change(&child_id, window, cx);
                        }
                        if let Some(on_navigate) = &on_navigate {
                            on_navigate(window, cx);
                        }
                    });
                children = children.child(focus_outline(button, focus_visible, theme.rounded_md(), colors, cx));
            }
            let height = measured
                .read(cx)
                .get(LISTS + slot)
                .map_or(0., |list| f32::from(list.size.height));
            div()
                .overflow_hidden()
                .opacity(shown.clamp(0., 1.))
                .when(shown < 1., |list| list.h(px(height * shown.max(0.))))
                .child(
                    // `mt-0.5` as padding, so that the measured height has it.
                    div()
                        .relative()
                        .flex_none()
                        .pt_0p5()
                        .child(measure(measured, LISTS + slot))
                        .child(children),
                )
        });

    div()
        .child(focus_outline(button, focus_visible, theme.rounded_lg(), colors, cx))
        .children(list)
}

/// The button that opens the drawer of a [`Sidebar`]; only shown below 768px.
#[derive(IntoElement)]
pub struct SidebarTrigger {
    id: ElementId,
    on_click: Option<Handler<ClickEvent>>,
    style: StyleRefinement,
}

impl SidebarTrigger {
    /// The button. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Runs `handler` when the button is clicked (to open the drawer).
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for SidebarTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SidebarTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if window.viewport_size().width >= px(768.) {
            return div().hidden().into_any_element();
        }
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let hover = Hover::colors(window, cx, key(&self.id, "hover"));
        let (muted, primary, hover_bg) = if dark {
            (hsla(NEUTRAL_400), hsla(0xffffff), hsla(NEUTRAL_800))
        } else {
            (hsla(NEUTRAL_500), hsla(NEUTRAL_900), hsla(NEUTRAL_100))
        };
        let color = hover.mix(muted, primary);
        let on_click = self.on_click.clone();
        // A `<button>` with no focus class: `index.css`'s outline.
        let focus = keyed_focus(window, cx, key(&self.id, "focus"), true);
        let focus_visible = focus::is_focus_visible(&focus, window, cx);
        let mut button = div()
            .id(self.id.clone())
            .track_focus(&focus)
            .relative()
            .flex()
            .size_9()
            .items_center()
            .justify_center()
            .rounded(theme.rounded_lg())
            .bg(hover.mix(hover_bg.alpha(0.), hover_bg))
            .on_hover(hover.listener())
            .on_click(move |event, window, cx| {
                if let Some(on_click) = &on_click {
                    on_click(event, window, cx);
                }
            })
            .child(Icon::new(IconName::PanelLeft).size(px(18.)).color(color));
        button.style().refine(&self.style);
        let radius = button
            .style()
            .corner_radii
            .top_left
            .and_then(|radius| match radius {
                gpui::AbsoluteLength::Pixels(radius) => Some(radius),
                gpui::AbsoluteLength::Rems(_) => None,
            })
            .unwrap_or(theme.rounded_lg());
        button
            .when(focus_visible, |button| {
                button.child(focus::focus_visible(radius, theme.indicator_active))
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn velocity_spans_the_last_tenth_of_a_second() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let drag = Drag {
            origin: px(0.),
            dx: -60.,
            active: true,
            samples: vec![(at(0), 0.), (at(50), -10.), (at(160), -40.), (at(200), -60.)],
        };
        // From the point at 50ms, the last one more than 0.1s before the end: -50px in 0.15s.
        assert!((drag.velocity() + 50. / 0.15).abs() < 0.01);
        assert_eq!(elastic(-60.), -30.);
        assert_eq!(elastic(40.), 0.);
    }
}
