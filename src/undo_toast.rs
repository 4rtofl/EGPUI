//! EasyUI's Undo Toast (<https://easyui.site/components/undo-toast>): a toast at an edge of the window with an Undo
//! button and a bar counting down to its closing; the pointer over it stops the count.
//!
//! # EasyUI との違い
//!
//! - The toast's `scale` (0.96 when it enters, 0.94 when it leaves) is not drawn: GPUI cannot scale a `div` and its
//!   text. It still fades and moves 16px in and 10px out on `springSnappy`.
//! - When the text changes after Undo, the toast takes its new size at once: GPUI has no `layout` animation.
//! - `role="status"` and `aria-live` are not set: EGPUI fills no accessibility tree.

use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Refineable, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px, relative, rgb, rgba,
};

use crate::focus::{is_focus_visible, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring};
use crate::overlay::{Countdown, EdgeAlign, Ring, child_id, edge_layer, focus_rings};
use crate::tailwind::TailwindText;
use crate::tailwind::{AMBER_400, BREAKPOINT_SM, EMERALD_400, ROSE_400, SKY_400};
use crate::theme::{ActiveTheme, Theme, shadow};
use crate::truncate::TruncatedText;

/// The tone of an [`UndoToast`]: the icon at its left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum UndoToastVariant {
    /// A trash can.
    #[default]
    Default,
    /// A green check.
    Success,
    /// An amber triangle.
    Warning,
    /// A rose circle.
    Error,
    /// A sky-blue "i".
    Info,
}

/// Where in the window an [`UndoToast`] shows, 20px from the edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum UndoToastPosition {
    /// At the top left.
    TopLeft,
    /// At the middle of the top.
    TopCenter,
    /// At the top right.
    TopRight,
    /// At the bottom left.
    BottomLeft,
    /// At the middle of the bottom.
    #[default]
    BottomCenter,
    /// At the bottom right.
    BottomRight,
}

impl UndoToastPosition {
    fn top(self) -> bool {
        matches!(
            self,
            UndoToastPosition::TopLeft | UndoToastPosition::TopCenter | UndoToastPosition::TopRight
        )
    }

    fn align(self) -> EdgeAlign {
        match self {
            UndoToastPosition::TopLeft | UndoToastPosition::BottomLeft => EdgeAlign::Start,
            UndoToastPosition::TopCenter | UndoToastPosition::BottomCenter => EdgeAlign::Center,
            UndoToastPosition::TopRight | UndoToastPosition::BottomRight => EdgeAlign::End,
        }
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

// After Undo, the restored message shows this long before the toast closes.
const RESTORED_FOR: Duration = Duration::from_millis(1400);

/// A toast with an Undo button that closes by itself. See the [module](self).
///
/// ```no_run
/// use egpui::UndoToast;
/// # fn view(open: bool) -> impl gpui::IntoElement {
/// UndoToast::new("archived")
///     .open(open)
///     .title("Project archived")
///     .on_undo(|_, _| { /* restore the project */ })
///     .on_dismiss(|_, _| { /* set open to false */ })
/// # }
/// ```
#[derive(IntoElement)]
pub struct UndoToast {
    id: ElementId,
    open: bool,
    title: SharedString,
    description: SharedString,
    undo_label: SharedString,
    restored_message: SharedString,
    duration: Duration,
    variant: UndoToastVariant,
    position: UndoToastPosition,
    on_undo: Option<Handler>,
    on_dismiss: Option<Handler>,
    show_progress: bool,
    icon: Option<AnyElement>,
    style: StyleRefinement,
}

impl UndoToast {
    /// An open toast with EasyUI's texts. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: true,
            title: "Project archived".into(),
            description: "Changes will be permanent in a few seconds".into(),
            undo_label: "Undo".into(),
            restored_message: "Restored successfully".into(),
            duration: Duration::from_millis(5000),
            variant: UndoToastVariant::default(),
            position: UndoToastPosition::default(),
            on_undo: None,
            on_dismiss: None,
            show_progress: true,
            icon: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the toast is shown (`true` by default). Turning it on again shows it anew.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The message ("Project archived").
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The smaller text under the title; an empty one shows none.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// The label of the Undo button ("Undo").
    pub fn undo_label(mut self, label: impl Into<SharedString>) -> Self {
        self.undo_label = label.into();
        self
    }

    /// The message shown after Undo ("Restored successfully").
    pub fn restored_message(mut self, message: impl Into<SharedString>) -> Self {
        self.restored_message = message.into();
        self
    }

    /// How long the toast stays before it closes (5 seconds); zero keeps it until closed.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// The tone of the icon.
    pub fn variant(mut self, variant: UndoToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Where in the window the toast shows.
    pub fn position(mut self, position: UndoToastPosition) -> Self {
        self.position = position;
        self
    }

    /// Runs `handler` when Undo is clicked.
    pub fn on_undo(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_undo = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when the toast closes: its time ran out, it was closed, or 1.4 seconds after Undo.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Whether the countdown bar is drawn along the bottom (`true` by default).
    pub fn show_progress(mut self, show: bool) -> Self {
        self.show_progress = show;
        self
    }

    /// An icon in place of the variant's.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

impl Styled for UndoToast {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct ToastState {
    open: bool,
    visible: bool,
    countdown: Countdown,
    restored_at: Option<Instant>,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn variant_icon(variant: UndoToastVariant, theme: &Theme) -> Icon {
    let (name, color) = match variant {
        UndoToastVariant::Success => (IconName::Check, hex(EMERALD_400)),
        UndoToastVariant::Warning => (IconName::TriangleAlert, hex(AMBER_400)),
        UndoToastVariant::Error => (IconName::CircleAlert, hex(ROSE_400)),
        UndoToastVariant::Info => (IconName::Info, hex(SKY_400)),
        UndoToastVariant::Default => (IconName::Trash2, theme.text_secondary),
    };
    Icon::new(name).color(color)
}

impl RenderOnce for UndoToast {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let duration = self.duration;
        let state = window.use_keyed_state(child_id(&id, "state"), cx, |_, _| ToastState {
            open: self.open,
            visible: self.open,
            countdown: Countdown::new(duration),
            restored_at: None,
        });

        // `open` turning on shows the toast anew; turning off hides it.
        state.update(cx, |state, _| {
            if state.open != self.open {
                state.open = self.open;
                state.visible = self.open;
                if self.open {
                    state.restored_at = None;
                    state.countdown = Countdown::new(duration);
                }
            }
        });

        let on_dismiss = self.on_dismiss.clone();
        let dismiss: Handler = {
            let state = state.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.visible = false;
                    cx.notify();
                });
                if let Some(on_dismiss) = &on_dismiss {
                    on_dismiss(window, cx);
                }
            })
        };

        let (visible, restored_at, left, paused) = {
            let state = state.read(cx);
            (
                state.visible,
                state.restored_at,
                state.countdown.left(),
                state.countdown.paused(),
            )
        };
        let restored = restored_at.is_some();
        let timed_out = match restored_at {
            Some(at) => at.elapsed() >= RESTORED_FOR,
            None => !duration.is_zero() && left.is_zero(),
        };
        if visible && timed_out {
            // The parent hears of it after this frame, not while it is drawn.
            let dismiss = dismiss.clone();
            window.defer(cx, move |window, cx| dismiss(window, cx));
        } else if visible && (restored || (!duration.is_zero() && !paused)) {
            window.request_animation_frame();
        }

        let top = self.position.top();
        let Some(presence) = motion::presence(window, cx, child_id(&id, "presence"), visible, Spring::SNAPPY) else {
            return div().absolute().into_any_element();
        };
        let travel = if visible { 16. } else { 10. };
        let y = (1. - presence) * if top { -travel } else { travel };

        let theme = cx.theme().clone();
        let sm = window.viewport_size().width >= BREAKPOINT_SM;
        let progress = if duration.is_zero() {
            1.
        } else {
            left.as_secs_f32() / duration.as_secs_f32()
        };

        let icon: AnyElement = if restored {
            let scale = motion::animate_from(window, cx, child_id(&id, "restored"), 0., 1., Spring::SNAPPY);
            Icon::new(IconName::Check)
                .color(hex(EMERALD_400))
                .scale(scale)
                .into_any_element()
        } else if let Some(icon) = self.icon {
            icon
        } else {
            variant_icon(self.variant, &theme).into_any_element()
        };

        let undo = (!restored).then(|| {
            let state = state.clone();
            let on_undo = self.on_undo.clone();
            let focus = keyed_focus(window, cx, child_id(&id, "undo-focus"), true);
            let focus_visible = is_focus_visible(&focus, window, cx);
            div()
                .id(child_id(&id, "undo"))
                .track_focus(&focus)
                .flex()
                .items_center()
                .gap_1()
                .px_2p5()
                .py_1()
                .rounded(theme.rounded_md())
                .bg(theme.surface_raised)
                .border_1()
                .border_color(theme.border)
                .hover(|style| style.bg(theme.surface).border_color(theme.border_hover))
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_primary)
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    let first = state.update(cx, |state, cx| {
                        if state.restored_at.is_some() {
                            return false;
                        }
                        state.restored_at = Some(Instant::now());
                        cx.notify();
                        true
                    });
                    if first && let Some(on_undo) = &on_undo {
                        on_undo(window, cx);
                    }
                })
                .child(Icon::new(IconName::Undo2).size(px(12.)).color(theme.text_secondary))
                .child(self.undo_label)
                // `focus-ring`
                .children(focus_rings(
                    focus_visible,
                    theme.rounded_md(),
                    1.,
                    &[Ring::focus_ring(&theme)],
                ))
        });

        let close_group = "undo-toast-close";
        let close_focus = keyed_focus(window, cx, child_id(&id, "close-focus"), true);
        let close = div()
            .id(child_id(&id, "close"))
            .track_focus(&close_focus)
            .group(close_group)
            .p_1()
            .rounded(theme.rounded_md())
            .cursor_pointer()
            .hover(|style| style.bg(theme.surface_raised))
            .on_click({
                let dismiss = dismiss.clone();
                move |_, window, cx| dismiss(window, cx)
            })
            .child(
                Icon::new(IconName::X)
                    .size(px(14.))
                    .color(theme.text_subtle)
                    .group_hover_color(close_group, theme.text_primary),
            )
            // `focus-ring`
            .children(focus_rings(
                is_focus_visible(&close_focus, window, cx),
                theme.rounded_md(),
                0.,
                &[Ring::focus_ring(&theme)],
            ));

        let text = div()
            .flex_1()
            .min_w_0()
            .pr_1()
            .child(
                div()
                    .tw_text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .truncate()
                    .child(TruncatedText::new(if restored {
                        self.restored_message
                    } else {
                        self.title
                    })),
            )
            .children((!restored && !self.description.is_empty()).then(|| {
                div()
                    .mt_0p5()
                    .text_size(px(11.))
                    .line_height(relative(1.5))
                    .text_color(theme.text_secondary)
                    .truncate()
                    .child(TruncatedText::new(self.description))
            }));

        let row = div()
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .size_8()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme.rounded_lg())
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .child(icon),
            )
            .child(text)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1p5()
                    .children(undo)
                    .child(close),
            );

        let bar = (self.show_progress && !restored).then(|| {
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(2.))
                .bg(theme.bg)
                .child(div().h_full().w(relative(progress)).bg(hex(0xfafafa)))
        });

        let mut toast = div()
            .id(child_id(&id, "toast"))
            .relative()
            .top(px(y))
            .opacity(presence.clamp(0., 1.))
            .overflow_hidden()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .text_color(theme.text_primary)
            .shadow(vec![shadow(0., 12., 32., 0., rgba(0x00000099).into())])
            .map(|toast| {
                if sm {
                    toast.p_4().min_w(px(340.))
                } else {
                    toast.p(px(14.)).min_w(px(280.))
                }
            })
            .max_w(px(448.))
            .font_family(theme.font_sans.clone())
            .on_hover(move |hovered, _, cx| {
                state.update(cx, |state, cx| {
                    state.countdown.set_paused(*hovered);
                    cx.notify();
                })
            })
            .child(row)
            .children(bar);
        toast.style().refine(&self.style);

        div()
            .absolute()
            .child(edge_layer(window, top, self.position.align(), toast))
            .into_any_element()
    }
}
