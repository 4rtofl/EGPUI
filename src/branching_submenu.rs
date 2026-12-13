//! EasyUI's Branching Submenu (<https://easyui.site/components/branching-submenu>).
//!
//! ## EasyUI との違い
//!
//! - フォーカスとキー操作（↓・↑・→・Enter・Escape）のために、`Entity`（[`Render`]）です。
//!   `cx.new(BranchingSubmenu::new)` で作ります
//! - 選んだ項目の下地（framer-motion の `layoutId` で項目から項目へ動く）は、左の列の上に 1 枚置き、項目の位置と高さを
//!   測って `top` と `height` を springMorph で動かしています
//! - 右の枠の大きさの変化（`layout`）は、中身の高さを測って、枠の高さを springGentle で動かしています。外枠の位置の
//!   変化（`layout="position"`）はありません
//! - 右の中身が入れ替わるときの 0.98 倍（`scale`）は、文字の大きさを変えずに、opacity と上下の動きだけにしています
//! - `label`（読み上げ用の名前）は画面に出ないので、ありません
//! - `prefers-reduced-motion` はありません

use gpui::{
    App, Bounds, Context, ElementId, FocusHandle, Focusable, FontWeight, Hsla, IntoElement, KeyDownEvent,
    ParentElement, Pixels, Render, SharedString, Styled, Window, canvas, div, prelude::*, px, rgb, rgba,
};

use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Transition, Tween};
use crate::pressable::{self, child_id, css_transition};
use crate::tailwind::TailwindText;
use crate::tailwind::WHITE;
use crate::theme::{ActiveTheme, shadow};

/// An entry in a [`BranchingSubmenuItem`]'s submenu.
#[derive(Clone)]
pub struct BranchingSubmenuChild {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
}

impl BranchingSubmenuChild {
    /// An entry named `id`, shown as `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
        }
    }

    /// A smaller line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// An entry in a [`BranchingSubmenu`]'s left column, with the entries it opens on the right.
#[derive(Clone)]
pub struct BranchingSubmenuItem {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    children: Vec<BranchingSubmenuChild>,
}

impl BranchingSubmenuItem {
    /// An entry named `id`, shown as `label`, with an empty submenu.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            children: Vec::new(),
        }
    }

    /// A smaller line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The entries of its submenu.
    pub fn children(mut self, children: impl IntoIterator<Item = BranchingSubmenuChild>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

/// EasyUI's `defaultItems`.
fn default_items() -> Vec<BranchingSubmenuItem> {
    vec![
        BranchingSubmenuItem::new("build", "Build")
            .description("Component pipeline")
            .children([
                BranchingSubmenuChild::new("registry", "Registry sync").description("Generate shadcn entries"),
                BranchingSubmenuChild::new("types", "Type check").description("Validate exports"),
                BranchingSubmenuChild::new("audit", "SEO audit").description("Review metadata"),
            ]),
        BranchingSubmenuItem::new("review", "Review")
            .description("Quality gates")
            .children([
                BranchingSubmenuChild::new("motion", "Motion pass").description("Reduce noise"),
                BranchingSubmenuChild::new("a11y", "Accessibility").description("Keyboard and focus"),
            ]),
    ]
}

/// A two-column menu: the entry hovered or chosen on the left opens its submenu on the right.
///
/// ```no_run
/// use egpui::BranchingSubmenu;
/// # fn view(cx: &mut gpui::App) -> gpui::Entity<BranchingSubmenu> {
/// use gpui::AppContext as _;
/// cx.new(BranchingSubmenu::new)
/// # }
/// ```
pub struct BranchingSubmenu {
    focus_handle: FocusHandle,
    items: Vec<BranchingSubmenuItem>,
    active: usize,
    focus_index: usize,
    open: bool,
    /// The submenu on screen (it leaves before the next one enters), and how many submenus have entered.
    shown: Option<usize>,
    entered: usize,
    /// Where the left column and its entries, and the submenu's content, were last drawn.
    column: Bounds<Pixels>,
    entries: Vec<Option<Bounds<Pixels>>>,
    content: Option<Bounds<Pixels>>,
}

impl BranchingSubmenu {
    /// A menu of EasyUI's default entries (Build and Review), with the first one open.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let items = default_items();
        Self {
            focus_handle: cx.focus_handle(),
            entries: vec![None; items.len()],
            items,
            active: 0,
            focus_index: 0,
            open: true,
            shown: Some(0),
            entered: 0,
            column: Bounds::default(),
            content: None,
        }
    }

    /// The entries of the left column.
    pub fn items(mut self, items: impl IntoIterator<Item = BranchingSubmenuItem>) -> Self {
        self.items = items.into_iter().collect();
        self.entries = vec![None; self.items.len()];
        self.active = 0;
        self.focus_index = 0;
        self.shown = (!self.items.is_empty()).then_some(0);
        self
    }

    fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.active != index || !self.open {
            self.active = index;
            self.open = true;
            cx.notify();
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let count = self.items.len();
        if count == 0 {
            return;
        }
        match event.keystroke.key.as_str() {
            "escape" => self.open = false,
            "down" => {
                self.focus_index = (self.focus_index + 1) % count;
                self.active = self.focus_index;
            }
            "up" => {
                self.focus_index = (self.focus_index + count - 1) % count;
                self.active = self.focus_index;
            }
            "right" | "enter" => {
                self.active = self.focus_index;
                self.open = true;
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Focusable for BranchingSubmenu {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl Render for BranchingSubmenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id: ElementId = ("branching-submenu", cx.entity_id()).into();
        let theme = cx.theme().clone();
        let active = self.active.min(self.items.len().saturating_sub(1));

        // `AnimatePresence mode="wait"`: the submenu on screen leaves before the next one enters.
        let wanted = (self.open && !self.items.is_empty()).then_some(active);
        let presence_key =
            |entered: usize| ElementId::NamedChild(Box::new(child_id(&id, "submenu")), entered.to_string().into());
        let mut progress = match self.shown {
            Some(_) if self.shown == wanted => {
                if self.entered == 0 {
                    motion::animate(window, cx, presence_key(0), 1., Spring::GENTLE)
                } else {
                    motion::animate_from(window, cx, presence_key(self.entered), 0., 1., Spring::GENTLE)
                }
            }
            Some(_) => motion::animate(window, cx, presence_key(self.entered), 0., Spring::GENTLE),
            None => 0.,
        };
        if self.shown != wanted && (self.shown.is_none() || progress == 0.) {
            self.shown = wanted;
            if wanted.is_some() {
                self.entered += 1;
                progress = motion::animate_from(window, cx, presence_key(self.entered), 0., 1., Spring::GENTLE);
            }
        }
        let leaving = self.shown != wanted;

        // The pill under the chosen entry follows it from entry to entry.
        let pill = self.entries.get(active).copied().flatten().map(|entry| {
            let top = motion::animate(
                window,
                cx,
                child_id(&id, "pill-top"),
                f32::from(entry.top() - self.column.top()),
                Spring::MORPH,
            );
            let height = motion::animate(
                window,
                cx,
                child_id(&id, "pill-height"),
                f32::from(entry.size.height),
                Spring::MORPH,
            );
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(top))
                .h(px(height))
                .rounded(theme.rounded_xl())
                .bg(theme.bg)
                .border_1()
                .border_color(theme.border)
                .shadow_sm()
        });
        if pill.is_none() {
            window.request_animation_frame();
        }

        let entries = self.items.iter().enumerate().map(|(index, item)| {
            let selected = index == active;
            let key = ElementId::NamedChild(Box::new(child_id(&id, "entry")), item.id.clone());
            let shade = motion::animate(
                window,
                cx,
                child_id(&key, "selected"),
                if selected { 1. } else { 0. },
                css_transition(0.15),
            );
            let nudge = motion::animate(
                window,
                cx,
                child_id(&key, "nudge"),
                if selected { 2. } else { 0. },
                css_transition(0.2),
            );
            let this = cx.entity().downgrade();
            div()
                .id(key)
                .relative()
                .flex()
                .w_full()
                .items_center()
                .justify_between()
                .rounded(theme.rounded_xl())
                .px_3p5()
                .py_2p5()
                .cursor_pointer()
                .text_color(motion::mix(theme.text_secondary, theme.text_primary, shade))
                .when(selected, |entry| entry.font_weight(FontWeight::MEDIUM))
                .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                    if *over {
                        this.choose(index, cx);
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    window.focus(&this.focus_handle);
                    this.focus_index = index;
                    this.choose(index, cx);
                }))
                .child(
                    canvas(
                        move |bounds, _, cx| {
                            this.update(cx, |this, _| {
                                if let Some(entry) = this.entries.get_mut(index) {
                                    *entry = Some(bounds);
                                }
                            })
                            .ok();
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .child(
                    div()
                        .relative()
                        .child(
                            div()
                                .tw_text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .child(item.label.clone()),
                        )
                        .children(item.description.clone().map(|description| {
                            div()
                                .mt_0p5()
                                .text_size(px(10.))
                                .text_color(theme.text_subtle)
                                .child(description)
                        })),
                )
                .child(div().relative().left(px(nudge)).child(
                    Icon::new(IconName::ChevronRight).size(px(14.)).color(if selected {
                        hsla(WHITE)
                    } else {
                        theme.text_subtle
                    }),
                ))
        });
        let entries: Vec<_> = entries.collect();

        let this = cx.entity().downgrade();
        let column = div()
            .relative()
            .w(px(180.))
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                canvas(
                    move |bounds, _, cx| {
                        this.update(cx, |this, _| this.column = bounds).ok();
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .children(pill)
            .children(entries);

        let submenu = self.shown.and_then(|index| self.items.get(index)).map(|item| {
            let y = motion::lerp(if leaving { -6. } else { 6. }, 0., progress);
            let staggered = self.entered > 0;
            let children = item.children.iter().enumerate().map(|(index, child)| {
                let key = ElementId::NamedChild(
                    Box::new(ElementId::NamedChild(
                        Box::new(child_id(&id, "child")),
                        self.entered.to_string().into(),
                    )),
                    child.id.clone(),
                );
                let ease = Tween::new(0.22, Easing::CubicBezier(0.16, 1., 0.3, 1.));
                let enter = if staggered {
                    motion::animate_from(
                        window,
                        cx,
                        child_id(&key, "enter"),
                        0.,
                        1.,
                        Transition::from(ease).delay(index as f32 * 0.035),
                    )
                } else {
                    1.
                };
                let pointer = pressable::pointer(window, cx, &key);
                let hovered = pointer.read(cx).hovered;
                let hover = motion::animate(
                    window,
                    cx,
                    child_id(&key, "hover"),
                    if hovered { 1. } else { 0. },
                    css_transition(0.15),
                );
                let row = div()
                    .id(key)
                    .relative()
                    .left(px(motion::lerp(-6., 0., enter)))
                    .opacity(enter.clamp(0., 1.))
                    .flex()
                    .w_full()
                    .items_center()
                    .gap_3()
                    .rounded(theme.rounded_lg())
                    .border_1()
                    .border_color(motion::mix(gpui::transparent_black(), theme.border, hover))
                    .bg(motion::mix(theme.surface.opacity(0.), theme.surface, hover))
                    .px_3()
                    .py_2()
                    .cursor_pointer()
                    .child(div().h(px(1.)).w_3().flex_none().bg(motion::mix(
                        theme.surface_hover,
                        hsla(0x52525b),
                        hover,
                    )))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .tw_text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(motion::mix(theme.text_primary, hsla(WHITE), hover))
                                    .child(child.label.clone()),
                            )
                            .children(child.description.clone().map(|description| {
                                div()
                                    .text_size(px(10.))
                                    .text_color(motion::mix(theme.text_subtle, theme.text_secondary, hover))
                                    .child(description)
                            })),
                    );
                pressable::track_pointer(row, &pointer)
            });
            let children: Vec<_> = children.collect();
            let this = cx.entity().downgrade();
            div()
                .relative()
                .flex_none()
                .top(px(y))
                .opacity(progress.clamp(0., 1.))
                .flex()
                .flex_col()
                .child(
                    canvas(
                        move |bounds, _, cx| {
                            this.update(cx, |this, _| this.content = Some(bounds)).ok();
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .child(
                    div()
                        .mb_2p5()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .tw_text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(Icon::new(IconName::Layers).size(px(14.)).color(theme.text_subtle))
                        .child(item.label.clone()),
                )
                .child(div().flex().flex_col().gap_1().children(children))
        });
        if submenu.is_none() {
            self.content = None;
        }

        // The panel's height follows its content (`layout`), from what the content measured last frame.
        let content_height = self.content.map(|content| f32::from(content.size.height)).unwrap_or(0.);
        // Before the content is measured, the panel takes its own height, so the first measure does not animate.
        let height = (self.content.is_some() || self.shown.is_none()).then(|| {
            motion::animate(
                window,
                cx,
                child_id(&id, "panel-height"),
                content_height + 14. * 2. + 2.,
                Spring::GENTLE,
            )
        });
        let panel = div()
            .relative()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(hsla(0x171717))
            .bg(theme.bg)
            .p(px(14.))
            .flex()
            .flex_col()
            .when_some(height, |panel, height| panel.h(px(height)))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_8()
                    .h(px(1.))
                    .w_6()
                    .bg(theme.surface_hover),
            )
            .children(submenu);

        div()
            .id(id)
            .w_full()
            .max_w(px(576.))
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .p_3()
            .shadow(vec![shadow(0., 12., 32., 0., rgba(0x00000059).into())])
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::key_down))
            .child(div().flex().items_start().gap_3().child(column).child(panel))
    }
}
