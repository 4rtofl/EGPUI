//! EasyUI's macOS Folder Cards (<https://easyui.site/components/mac-os-folder-cards>).
//!
//! ## Differences from EasyUI
//!
//! - The folder icon (its body, tab, the three cards peeking from its pocket and the front flap) is a `canvas`
//!   drawing. The cards are turned with their `rotate` and scaled with their `scale`; their text stays upright at
//!   its turned place, as GPUI cannot turn text. The flap's `rotateX` is seen through the body's `perspective` of
//!   700px. The folder's `scale` (hover, `whileTap`, and its entering and leaving) scales the drawing about its
//!   center.
//! - The peeking cards' small shadows (`shadow-sm`, `shadow-md`) are drawn unturned.
//! - The opened grid fades and slides in and out as EasyUI's does, without its `scale` from 0.98.

use gpui::{
    AnyElement, App, BoxShadow, ElementId, FontWeight, Hsla, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::*, px, relative,
};

use crate::card_canvas::{
    self, Align, Camera, Face, P2, Scene3, Text, Transform3, fill, fill_even_odd, flag, hex, key, paint_icon,
    paint_text, rounded_rect, text_width, truncate,
};
use crate::focus::{focus_ring, is_focus_visible};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Transition, Tween};
use crate::tailwind::TailwindText;
use crate::theme::{ActiveTheme, Theme};

/// One card in a [`MacOSFolderCards`] folder.
pub struct MacOSFolderCardItem {
    id: SharedString,
    title: SharedString,
    description: SharedString,
    meta: Option<SharedString>,
    icon: Option<AnyElement>,
}

impl MacOSFolderCardItem {
    /// A card with a title and a description.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: description.into(),
            meta: None,
            icon: None,
        }
    }

    /// The small text at the card's top-right; without it, the card's number (`01`, `02`…).
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// The icon at the card's top-left; without it, Lucide's `Layers`.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

/// A white macOS folder with cards peeking from its pocket: hovering lifts them and tilts the flap; clicking opens
/// the folder into a grid of its cards.
///
/// ```no_run
/// use egpui::{MacOSFolderCardItem, MacOSFolderCards};
/// # fn view() -> impl gpui::IntoElement {
/// MacOSFolderCards::new("folder")
///     .folder_title("Components")
///     .items([MacOSFolderCardItem::new("sync", "Registry Sync", "Catalog reacts to source changes.").meta("01")])
/// # }
/// ```
#[derive(IntoElement)]
pub struct MacOSFolderCards {
    id: ElementId,
    folder_title: SharedString,
    folder_category: SharedString,
    items: Vec<MacOSFolderCardItem>,
    default_open: bool,
    is_peeked: Option<bool>,
}

impl MacOSFolderCards {
    /// EasyUI's folder of four cards, closed. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        let white = |name| Icon::new(name).color(hex(0xffffff));
        Self {
            id: id.into(),
            folder_title: "Components".into(),
            folder_category: "Pipeline".into(),
            items: vec![
                MacOSFolderCardItem::new(
                    "sync",
                    "Registry Sync",
                    "Catalog files react to component source changes.",
                )
                .meta("01")
                .icon(white(IconName::Layers)),
                MacOSFolderCardItem::new("audit", "SEO Audit", "Generated metadata is verified before release.")
                    .meta("02")
                    .icon(white(IconName::Sparkles)),
                MacOSFolderCardItem::new(
                    "ship",
                    "Component Ship",
                    "Consumers install source-owned UI through shadcn.",
                )
                .meta("03")
                .icon(white(IconName::Terminal)),
                MacOSFolderCardItem::new(
                    "engine",
                    "Motion Engine",
                    "Physics-calibrated spring tokens with zero jitter.",
                )
                .meta("04")
                .icon(white(IconName::Cpu)),
            ],
            default_open: false,
            is_peeked: None,
        }
    }

    /// The label under the folder and the title of the opened grid (`folderTitle`).
    pub fn folder_title(mut self, title: impl Into<SharedString>) -> Self {
        self.folder_title = title.into();
        self
    }

    /// The folder's category (`folderCategory`). EasyUI keeps it without drawing it, and so does this.
    pub fn folder_category(mut self, category: impl Into<SharedString>) -> Self {
        self.folder_category = category.into();
        self
    }

    /// The cards (`items`).
    pub fn items(mut self, items: impl IntoIterator<Item = MacOSFolderCardItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Whether the folder starts opened (`defaultOpen`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Lifts the cards as if hovered (`true`) or keeps them down (`false`), instead of following the pointer
    /// (`isPeeked`).
    pub fn is_peeked(mut self, peeked: bool) -> Self {
        self.is_peeked = Some(peeked);
        self
    }
}

/// `{ type: 'spring', stiffness: 350, damping: 25 }`
const PEEK: Spring = Spring::new(350., 25., 1.);
/// `{ type: 'spring', stiffness: 350, damping: 24 }`
const FLAP: Spring = Spring::new(350., 24., 1.);

const FOLDER_W: f32 = 192.;
const FOLDER_H: f32 = 144.;

/// What one peeking card does: at rest and hovered, `(y, rotate, scale)`.
struct Peek {
    inset: f32,
    rest: (f32, f32, f32),
    hover: (f32, f32, f32),
}

const PEEKS: [Peek; 3] = [
    Peek {
        inset: 8.,
        rest: (0., 2., 0.92),
        hover: (-24., 6., 0.94),
    },
    Peek {
        inset: 4.,
        rest: (0., -1.5, 0.96),
        hover: (-18., -4., 0.97),
    },
    Peek {
        inset: 0.,
        rest: (0., 0., 1.),
        hover: (-10., 0., 1.),
    },
];

/// The folder's moving parts this frame.
#[derive(Clone, Copy)]
struct FolderPose {
    scale: f32,
    y: f32,
    peeks: [(f32, f32, f32); 3],
    flap_x: f32,
    flap_y: f32,
}

impl RenderOnce for MacOSFolderCards {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let default_open = self.default_open;
        let open_state = window.use_keyed_state(key(&id, "open"), cx, |_, _| default_open);
        let open = *open_state.read(cx);
        // AnimatePresence mode="wait": the shown view leaves before the other enters.
        let shown_state = window.use_keyed_state(key(&id, "shown"), cx, |_, _| default_open);
        let mut shown = *shown_state.read(cx);
        let leaving = shown != open;
        let view_key = |shown: bool| key(&id, if shown { "open-view" } else { "folder-view" });
        let mut presence = motion::animate_from(
            window,
            cx,
            view_key(shown),
            0.,
            if leaving { 0. } else { 1. },
            Spring::GENTLE,
        );
        if leaving && presence == 0. {
            shown = open;
            shown_state.update(cx, |state, _| *state = open);
            presence = motion::animate_from(window, cx, view_key(shown), 0., 1., Spring::GENTLE);
        }
        let entering = shown == open;

        let toggle = {
            let open_state = open_state.clone();
            move |cx: &mut App| {
                open_state.update(cx, |open, cx| {
                    *open = !*open;
                    cx.notify();
                })
            }
        };

        // The view that left took the focused folder or Close button with it. A browser goes on from where it was
        // on Tab; GPUI would go back to the window's first tab stop, unless the handle is still drawn there.
        let left = window
            .use_keyed_state(key(&id, if shown { "focus" } else { "close-focus" }), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let placeholder = left
            .is_focused(window)
            .then(|| div().size_0().track_focus(&left.tab_stop(false)));

        let view = if shown {
            self.render_grid(presence, entering, toggle, window, cx)
        } else {
            self.render_folder(presence, entering, toggle, &theme, window, cx)
        };

        div()
            .id(id)
            .relative()
            .w_full()
            .max_w(px(768.))
            .mx_auto()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .min_h(px(220.))
            .children(placeholder)
            .child(view)
    }
}

impl MacOSFolderCards {
    fn render_folder(
        self,
        presence: f32,
        _entering: bool,
        toggle: impl Fn(&mut App) + Clone + 'static,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id = self.id.clone();
        let (hovered, hover) = flag(window, cx, key(&id, "hover"));
        let (pressed, press) = flag(window, cx, key(&id, "press"));
        let peeked = self.is_peeked.unwrap_or(hovered);
        // `tabIndex={0}` and `role="button"`, with the `.focus-ring` outline.
        let focus = window
            .use_keyed_state(key(&id, "focus"), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let ring = is_focus_visible(&focus, window, cx);

        let scale = motion::animate(
            window,
            cx,
            key(&id, "body-scale"),
            if pressed {
                0.96
            } else if peeked {
                1.06
            } else {
                1.
            },
            Spring::SNAPPY,
        );
        let y = motion::animate(
            window,
            cx,
            key(&id, "body-y"),
            if peeked { -5. } else { 0. },
            Spring::SNAPPY,
        );
        let mut peeks = [(0., 0., 1.); 3];
        for (i, peek) in PEEKS.iter().enumerate() {
            let target = if peeked { peek.hover } else { peek.rest };
            peeks[i] = (
                motion::animate(window, cx, card_canvas::indexed_key(&id, "peek-y", i), target.0, PEEK),
                motion::animate(window, cx, card_canvas::indexed_key(&id, "peek-r", i), target.1, PEEK),
                motion::animate(window, cx, card_canvas::indexed_key(&id, "peek-s", i), target.2, PEEK),
            );
        }
        let flap_x = motion::animate(window, cx, key(&id, "flap-x"), if peeked { -16. } else { 0. }, FLAP);
        let flap_y = motion::animate(window, cx, key(&id, "flap-y"), if peeked { 2. } else { 0. }, FLAP);
        let label_light = motion::animate(
            window,
            cx,
            key(&id, "label"),
            if hovered { 1. } else { 0. },
            Tween::TAILWIND,
        );

        // `initial={{ opacity: 0, scale: 0.95 }}` and the same on exit.
        let view_scale = motion::lerp(0.95, 1., presence);
        let pose = FolderPose {
            scale: scale * view_scale,
            y,
            peeks,
            flap_x,
            flap_y,
        };
        let first_title = self.items.first().map(|item| item.title.clone()).unwrap_or_default();
        let count = self.items.len();
        let paint_theme = theme.clone();

        let on_key = toggle.clone();
        let release = press.clone();
        let leave = press.clone();
        div()
            .id(key(&id, "folder"))
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .p_2()
            .rounded(px(24.))
            .cursor_pointer()
            .opacity(presence)
            .on_hover(move |hovered, _, cx| {
                hover.set(*hovered, cx);
                if !hovered {
                    leave.set(false, cx);
                }
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| press.set(true, cx))
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release.set(false, cx))
            // Enter and Space open it on key down (`handleKeyDown`), so the click GPUI sends on their key up is left
            // alone.
            .on_click(move |event, _, cx| {
                if !event.is_keyboard() {
                    toggle(cx)
                }
            })
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") && !event.keystroke.modifiers.modified() {
                    on_key(cx);
                    cx.stop_propagation();
                }
            })
            .when(ring, |folder| folder.child(focus_ring(px(24.), theme.accent_ring)))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        paint_folder(
                            window,
                            cx,
                            (f32::from(bounds.origin.x), f32::from(bounds.origin.y)),
                            pose,
                            &first_title,
                            &paint_theme,
                        )
                    },
                )
                .w(px(FOLDER_W))
                .h(px(FOLDER_H)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_size(px(14. * view_scale))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(motion::mix_css(theme.text_primary, hex(0xffffff), label_light))
                    .child(self.folder_title.clone())
                    .child(
                        div()
                            .text_size(px(12. * view_scale))
                            .text_color(theme.text_subtle)
                            .font_family(theme.font_mono.clone())
                            .child(format!("({count})")),
                    ),
            )
            .into_any_element()
    }

    fn render_grid(
        self,
        presence: f32,
        entering: bool,
        toggle: impl Fn(&mut App) + Clone + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        // `initial={{ opacity: 0, y: 10 }}`, `exit={{ opacity: 0, y: 8 }}`.
        let y = (1. - presence) * if entering { 10. } else { 8. };
        let (close_hovered, close_hover) = flag(window, cx, key(&id, "close-hover"));
        let close_light = motion::animate(
            window,
            cx,
            key(&id, "close-light"),
            if close_hovered { 1. } else { 0. },
            Tween::TAILWIND,
        );
        let count = self.items.len();
        // A `<button>` with the `.focus-ring` outline.
        let focus = window
            .use_keyed_state(key(&id, "close-focus"), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let ring = is_focus_visible(&focus, window, cx);

        let close = div()
            .id(key(&id, "close"))
            .track_focus(&focus)
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .px(px(10.))
            .py_1()
            .rounded(theme.rounded_lg())
            .border_1()
            .border_color(theme.border.opacity(close_light))
            .bg(theme.surface.opacity(close_light))
            .cursor_pointer()
            .tw_text_xs()
            .font_family(theme.font_mono.clone())
            .text_color(motion::mix_css(theme.text_subtle, theme.text_primary, close_light))
            .on_hover(move |hovered, _, cx| close_hover.set(*hovered, cx))
            .on_click(move |_, _, cx| toggle(cx))
            .child(Icon::new(IconName::X).size(px(14.)).color(hex(0xffffff)))
            .child("Close")
            .when(ring, |close| {
                close.child(focus_ring(theme.rounded_lg(), theme.accent_ring))
            });

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .px_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .tw_text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary)
                            .child(self.folder_title.clone()),
                    )
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(theme.text_subtle)
                            .font_family(theme.font_mono.clone())
                            .child(format!("• {count} items")),
                    ),
            )
            .child(close);

        let mut cards = Vec::with_capacity(self.items.len());
        for (index, item) in self.items.into_iter().enumerate() {
            cards.push(grid_card(&id, index, item, &theme, window, cx));
        }

        div()
            .w_full()
            .relative()
            .top(px(y))
            .opacity(presence)
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(div().w_full().grid().grid_cols(2).gap(px(14.)).children(cards))
            .into_any_element()
    }
}

fn grid_card(
    id: &ElementId,
    index: usize,
    item: MacOSFolderCardItem,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let item_key = |name: &'static str| card_canvas::indexed_key(id, name, index);
    let (hovered, hover) = flag(window, cx, item_key("card-hover"));
    let enter = Transition::from(PEEK_ENTER).delay(index as f32 * 0.03);
    let opacity = motion::animate_from(window, cx, item_key("card-opacity"), 0., 1., enter);
    let enter_y = motion::animate_from(window, cx, item_key("card-y"), 10., 0., enter);
    let lift = motion::animate(
        window,
        cx,
        item_key("card-lift"),
        if hovered { -2. } else { 0. },
        Spring::FRAMER_TRANSFORM,
    );
    let light = motion::animate(
        window,
        cx,
        item_key("card-light"),
        if hovered { 1. } else { 0. },
        Tween::TAILWIND,
    );
    let meta = item.meta.unwrap_or_else(|| format!("0{}", index + 1).into());
    let icon = item
        .icon
        .unwrap_or_else(|| Icon::new(IconName::Layers).color(hex(0xffffff)).into_any_element());

    div()
        .id(ElementId::NamedChild(Box::new(id.clone()), item.id.clone()))
        .relative()
        .top(px(enter_y + lift))
        .opacity(opacity)
        .rounded(theme.rounded_2xl())
        .border_1()
        .border_color(motion::mix_css(theme.border, theme.border_hover, light))
        .bg(motion::mix_css(theme.surface, theme.surface_raised, light))
        .p_5()
        .cursor_pointer()
        .on_hover(move |hovered, _, cx| hover.set(*hovered, cx))
        .child(
            div()
                .mb_3()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .size(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme.rounded_lg())
                        .bg(theme.surface_raised)
                        .border_1()
                        .border_color(theme.border)
                        .child(icon),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .font_family(theme.font_mono.clone())
                        .text_color(motion::mix_css(theme.text_subtle, theme.text_secondary, light))
                        .child(meta),
                ),
        )
        .child(
            div()
                .tw_text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(motion::mix_css(theme.text_primary, hex(0xffffff), light))
                .child(item.title),
        )
        .child(
            div()
                .mt_1()
                .tw_text_xs()
                .line_height(relative(1.625))
                .text_color(motion::mix_css(theme.text_secondary, hex(ZINC_300), light))
                .child(item.description),
        )
        .into_any_element()
}

/// `{ type: 'spring', stiffness: 350, damping: 26 }`
const PEEK_ENTER: Spring = Spring::new(350., 26., 1.);
const ZINC_300: u32 = crate::tailwind::ZINC_300;

/// Paints the folder icon with its top-left corner at `at`.
fn paint_folder(
    window: &mut Window,
    cx: &mut App,
    at: P2,
    pose: FolderPose,
    first_title: &SharedString,
    theme: &Theme,
) {
    let center = (at.0 + FOLDER_W / 2., at.1 + FOLDER_H / 2.);
    // The body's `scale` (about its center) and `y`, applied to everything drawn in it.
    let map = |(x, y): P2| {
        (
            center.0 + (at.0 + x - center.0) * pose.scale,
            center.1 + (at.1 + y - center.1) * pose.scale + pose.y,
        )
    };
    let map_all = |points: Vec<P2>| points.into_iter().map(map).collect::<Vec<_>>();
    let s = pose.scale;

    // Back body: white, a 1px #E0E0E0 border, its shadow, and the tab.
    let body = map_all(rounded_rect(0., 0., FOLDER_W, FOLDER_H, [22.; 4]));
    let (bx, by) = map((0., 0.));
    window.paint_shadows(
        gpui::Bounds::new(point(px(bx), px(by)), gpui::size(px(FOLDER_W * s), px(FOLDER_H * s))),
        gpui::Corners::all(px(22. * s)),
        &[BoxShadow {
            color: gpui::hsla(0., 0., 0., 0.4),
            offset: point(px(0.), px(12. * s)),
            blur_radius: px(32. * s),
            spread_radius: px(0.),
        }],
    );
    fill(window, &body, hex(0xe0e0e0));
    fill(
        window,
        &map_all(rounded_rect(1., 1., FOLDER_W - 2., FOLDER_H - 2., [21.; 4])),
        hex(0xffffff),
    );
    let tab = map_all(rounded_rect(1., 1., 80., 28., [20., 19.6, 0., 0.]));
    fill(window, &tab, hex(0xe0e0e0));
    fill(
        window,
        &map_all(rounded_rect(1., 1., 79., 27., [20., 18.6, 0., 0.])),
        hex(0xf0f0f0),
    );

    // The cards in the pocket: 16px in from the sides, 12px up from the bottom, 72px high.
    let pocket = (16., FOLDER_H - 12. - 80.);
    let white = hex(0xffffff);
    let looks: [(u32, Hsla, f32); 3] = [
        (0x3a3a3a, theme.surface_raised, 0.7),
        (0x444444, theme.bg, 0.9),
        (0, hex(0x222222), 1.),
    ];
    for (i, peek) in PEEKS.iter().enumerate() {
        let (dy, rotate, scale) = pose.peeks[i];
        let (x, w, h) = (pocket.0 + peek.inset, 160. - peek.inset * 2., 72.);
        let card_center = (x + w / 2., pocket.1 + h / 2. + dy);
        let (sin, cos) = rotate.to_radians().sin_cos();
        let place = |(px_, py_): P2| {
            let (lx, ly) = ((px_ - w / 2.) * scale, (py_ - h / 2.) * scale);
            map((card_center.0 + lx * cos - ly * sin, card_center.1 + lx * sin + ly * cos))
        };
        let (border, ground, opacity) = looks[i];
        let border = if i == 2 { theme.border_hover } else { hex(border) };
        let outer: Vec<P2> = rounded_rect(0., 0., w, h, [19.6; 4]).into_iter().map(place).collect();
        let inner: Vec<P2> = rounded_rect(1., 1., w - 2., h - 2., [18.6; 4])
            .into_iter()
            .map(place)
            .collect();
        let (sx, sy) = map((x, pocket.1 + dy));
        let shadow = if i == 2 {
            vec![
                BoxShadow {
                    color: gpui::hsla(0., 0., 0., 0.1),
                    offset: point(px(0.), px(4. * s)),
                    blur_radius: px(6. * s),
                    spread_radius: px(-s),
                },
                BoxShadow {
                    color: gpui::hsla(0., 0., 0., 0.1),
                    offset: point(px(0.), px(2. * s)),
                    blur_radius: px(4. * s),
                    spread_radius: px(-2. * s),
                },
            ]
        } else {
            vec![BoxShadow {
                color: gpui::hsla(0., 0., 0., 0.1 * opacity),
                offset: point(px(0.), px(1. * s)),
                blur_radius: px(3. * s),
                spread_radius: px(0.),
            }]
        };
        window.paint_shadows(
            gpui::Bounds::new(point(px(sx), px(sy)), gpui::size(px(w * s * scale), px(h * s * scale))),
            gpui::Corners::all(px(19.6 * s * scale)),
            &shadow,
        );
        fill_even_odd(window, &[outer, inner.clone()], border.opacity(opacity));
        fill(window, &inner, ground.opacity(opacity));

        let middle_y = h / 2.;
        let size = |n: f32| n * s * scale;
        let rotation = rotate.to_radians();
        match i {
            1 => {
                let label = Text {
                    text: "02".into(),
                    family: theme.font_mono.clone(),
                    weight: FontWeight::NORMAL,
                    size: size(10.),
                    color: theme.text_subtle.opacity(opacity),
                    align: Align::Start,
                };
                paint_text(window, cx, &label, place((12., middle_y)));
                paint_icon(
                    window,
                    cx,
                    IconName::Sparkles,
                    place((w - 12. - 7., middle_y)),
                    size(14.),
                    rotation,
                    white.opacity(opacity),
                );
            }
            2 => {
                let number = Text {
                    text: "01".into(),
                    family: theme.font_mono.clone(),
                    weight: FontWeight::SEMIBOLD,
                    size: 10.,
                    color: theme.text_secondary,
                    align: Align::Start,
                };
                let title = truncate(
                    window,
                    Text {
                        text: first_title.clone(),
                        family: theme.font_sans.clone(),
                        weight: FontWeight::SEMIBOLD,
                        size: 12.,
                        color: white,
                        align: Align::Start,
                    },
                    85.,
                );
                // `justify-between` over 14px of padding on each side: the free room splits in two.
                let (number_w, title_w) = (text_width(window, &number), text_width(window, &title));
                let gap = ((w - 28.) - (number_w + title_w + 16.)) / 2.;
                let title_x = 14. + number_w + gap;
                paint_text(
                    window,
                    cx,
                    &Text {
                        size: size(10.),
                        ..number
                    },
                    place((14., middle_y)),
                );
                paint_text(
                    window,
                    cx,
                    &Text {
                        size: size(12.),
                        ..title
                    },
                    place((title_x, middle_y)),
                );
                paint_icon(
                    window,
                    cx,
                    IconName::Layers,
                    place((w - 14. - 8., middle_y)),
                    size(16.),
                    rotation,
                    white,
                );
            }
            _ => {}
        }
    }

    // The front flap: hinged on its bottom edge, tilted with `rotateX` through the body's `perspective: 700`.
    let camera = Camera {
        offset: (0., 0.),
        origin: (FOLDER_W / 2., FOLDER_H / 2.),
        distance: 700.,
    };
    let scene = Scene3::new(camera);
    let flap = Face::new(
        Transform3::IDENTITY
            .translate(FOLDER_W / 2., FOLDER_H + pose.flap_y, 0.)
            .rotate_x(pose.flap_x)
            .translate(-FOLDER_W / 2., -96., 0.),
        FOLDER_W,
        96.,
    )
    .radii([2., 2., 22., 22.]);
    let inner = Face {
        transform: flap.transform.translate(1., 1., 0.),
        w: FOLDER_W - 2.,
        h: 95.,
        radii: [1., 1., 21., 21.],
    };
    let outline = map_all(scene.outline(&flap));
    let inner = map_all(scene.outline(&inner));
    fill(window, &outline, hex(0xe5e5e5));
    fill(
        window,
        &inner,
        gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(hex(0xffffff), 0.),
            gpui::linear_color_stop(hex(0xf2f2f2), 1.),
        ),
    );
}
