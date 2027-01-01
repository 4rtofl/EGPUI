// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Glass Navbar (<https://easyui.site/components/glass-navbar>).
//!
//! ## Differences from EasyUI
//!
//! - The bar's background is 90% opaque, and the shadow shows through from under it and darkens it a little. This is
//!   because GPUI's `BoxShadow` is drawn under the element too, while CSS's `box-shadow` is drawn only outside the
//!   element.
//! - Instead of links (`<a href>`, `brandHref`, `target="_blank"`), the `href` of the link that was pressed is passed
//!   to [`GlassNavbar::on_navigate`].
//! - `sticky` shifts the bar's position every frame so that it stops at the top of the scrolled element given to
//!   [`GlassNavbar::scroll`] (it does not stop at the bottom of its parent). To be drawn above the elements after it
//!   (`z-50`), the stuck header is drawn last in the window, cut to the bounds of the scrolled element. The order Tab
//!   moves in therefore also puts it after the page's other elements. When no scrolled element is given, it does not
//!   move.
//! - The `layoutId` that moves the backgrounds of the hovered item and the current one is done by measuring the items'
//!   positions every frame and moving each background's position and size with a spring.
//! - An item's `icon` (a ReactNode) takes an [`IconName`] and is painted in the item's text color.
//! - The motion of the narrow screen's menu to `height: auto` is done by measuring the height of the contents and
//!   moving the height. The scrolling of the background is not stopped while the menu is open (`overflow: hidden` on
//!   `body`).
//! - `md:` (768px) and `sm:` (640px) go by the width of the window. When the menu is opened at 640px or more and less
//!   than 768px, `cta` is not shown in the menu (in GPUI one element cannot be drawn in 2 places).
//! - There is no `backdrop-blur-md` or `aria-*`, and `className` is not offered.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, ScrollHandle, SharedString,
    Styled, Window, div, prelude::*, px, rgb,
};

use crate::focus::{self, focus_ring, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{animate_bounds, slot_probe, slot_probe_in, use_slots};
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::nav_layout::{key, key_n, on_top, on_window_key, sticky_offset};
use crate::pointer::Hover;
use crate::tailwind::TailwindText;
use crate::tailwind::{BREAKPOINT_MD, BREAKPOINT_SM, TailwindShadow};
use crate::text::TrackedText;
use crate::theme::ActiveTheme;

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A link of a [`GlassNavbar`].
#[derive(Clone)]
pub struct NavItem {
    id: Option<SharedString>,
    label: SharedString,
    href: SharedString,
    icon: Option<IconName>,
    badge: Option<SharedString>,
    active: bool,
    external: bool,
    on_click: Option<ClickHandler>,
}

impl NavItem {
    /// A link labelled `label` to `href`.
    pub fn new(label: impl Into<SharedString>, href: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            label: label.into(),
            href: href.into(),
            icon: None,
            badge: None,
            active: false,
            external: false,
            on_click: None,
        }
    }

    /// What tells the link apart from the others (its label by default).
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A small tag after the label.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Makes this the active link at first, when [`GlassNavbar::active_id`] is not given.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Marks the link as leading out of the site, with an icon after it.
    pub fn external(mut self, external: bool) -> Self {
        self.external = external;
        self
    }

    /// Runs `handler` when the link is clicked.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// The id, or the label when it has none.
    pub fn key(&self) -> SharedString {
        self.id.clone().unwrap_or_else(|| self.label.clone())
    }

    /// The label.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Where the link leads.
    pub fn href(&self) -> &SharedString {
        &self.href
    }
}

/// The look of a [`GlassNavbar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum GlassNavbarVariant {
    /// A rounded bar with a shadow, inset from the edges.
    #[default]
    Floating,
    /// A bar across the whole width, with a line under it.
    FullWidth,
}

/// EasyUI's links when none are given.
pub fn default_items() -> Vec<NavItem> {
    vec![
        NavItem::new("Overview", "#overview"),
        NavItem::new("Components", "#components").badge("16+"),
        NavItem::new("Showcase", "#showcase"),
        NavItem::new("Docs", "#docs"),
    ]
}

type NavigateHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type SelectHandler = Rc<dyn Fn(&NavItem, &mut Window, &mut App) + 'static>;

/// A translucent top bar: the brand, links with a background that follows the pointer, and an action; a menu
/// button on narrow windows.
///
/// ```no_run
/// use egpui::{GlassNavbar, NavItem};
/// # fn view(scroll: gpui::ScrollHandle) -> impl gpui::IntoElement {
/// GlassNavbar::new("nav")
///     .items([NavItem::new("Platform", "#platform"), NavItem::new("Docs", "#docs")])
///     .scroll(scroll)
///     .on_navigate(|href, _, _| println!("open {href}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct GlassNavbar {
    id: ElementId,
    brand: Option<AnyElement>,
    brand_href: SharedString,
    items: Vec<NavItem>,
    cta: Option<Option<AnyElement>>,
    active_id: Option<SharedString>,
    variant: GlassNavbarVariant,
    sticky: bool,
    scroll: Option<ScrollHandle>,
    glass: bool,
    on_item_select: Option<SelectHandler>,
    on_navigate: Option<NavigateHandler>,
}

impl GlassNavbar {
    /// EasyUI's bar with its default brand, links and action. `id` tells it apart from the other elements of its
    /// parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            brand: None,
            brand_href: "/".into(),
            items: default_items(),
            cta: None,
            active_id: None,
            variant: GlassNavbarVariant::default(),
            sticky: true,
            scroll: None,
            glass: true,
            on_item_select: None,
            on_navigate: None,
        }
    }

    /// The logo or name at the start (EasyUI's by default).
    pub fn brand(mut self, brand: impl IntoElement) -> Self {
        self.brand = Some(brand.into_any_element());
        self
    }

    /// Where the brand leads (`/` by default).
    pub fn brand_href(mut self, href: impl Into<SharedString>) -> Self {
        self.brand_href = href.into();
        self
    }

    /// The links.
    pub fn items(mut self, items: impl IntoIterator<Item = NavItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The action at the end ("Get Started" by default).
    pub fn cta(mut self, cta: impl IntoElement) -> Self {
        self.cta = Some(Some(cta.into_any_element()));
        self
    }

    /// No action at the end (React's `cta={null}`).
    pub fn without_cta(mut self) -> Self {
        self.cta = Some(None);
        self
    }

    /// The active link, by its id or label.
    pub fn active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.active_id = Some(id.into());
        self
    }

    /// The look of the bar.
    pub fn variant(mut self, variant: GlassNavbarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Whether the bar stops at the top of the element given to [`GlassNavbar::scroll`] as it scrolls (true by
    /// default).
    pub fn sticky(mut self, sticky: bool) -> Self {
        self.sticky = sticky;
        self
    }

    /// The scrolled element the bar is in, for [`GlassNavbar::sticky`].
    pub fn scroll(mut self, scroll: ScrollHandle) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// Whether the background is translucent (true by default).
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Runs `handler` with the link that was clicked.
    pub fn on_item_select(mut self, handler: impl Fn(&NavItem, &mut Window, &mut App) + 'static) -> Self {
        self.on_item_select = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the `href` of the link (or the brand) that was clicked.
    pub fn on_navigate(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_navigate = Some(Rc::new(handler));
        self
    }
}

struct State {
    menu_open: bool,
    hovered: Option<usize>,
    active: SharedString,
    controlled: Option<SharedString>,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

// Slots: the row of links, the mobile menu's content, and the bar's place for sticking; the links are measured in
// the slots of their indices.
const LINKS: usize = usize::MAX;
const MENU: usize = usize::MAX - 1;
const PLACE: usize = usize::MAX - 2;

impl RenderOnce for GlassNavbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id;
        let items = Rc::new(self.items);
        let initial = self
            .active_id
            .clone()
            .or_else(|| items.iter().find(|item| item.active).map(|item| item.label.clone()))
            .or_else(|| items.first().map(|item| item.label.clone()))
            .unwrap_or_default();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| State {
            menu_open: false,
            hovered: None,
            active: initial,
            controlled: None,
        });
        state.update(cx, |state, _| {
            if state.controlled != self.active_id {
                if let Some(active) = &self.active_id {
                    state.active = active.clone();
                }
                state.controlled = self.active_id.clone();
            }
        });
        let (menu_open, hovered, active) = {
            let state = state.read(cx);
            (state.menu_open, state.hovered, state.active.clone())
        };
        let measured = use_slots(window, cx, key(&id, "bounds"));
        let width = window.viewport_size().width;
        let (md, sm) = (width >= BREAKPOINT_MD, width >= BREAKPOINT_SM);
        let floating = self.variant == GlassNavbarVariant::Floating;

        let (on_navigate, on_item_select) = (self.on_navigate.clone(), self.on_item_select.clone());
        let select = {
            let state = state.clone();
            let on_navigate = on_navigate.clone();
            Rc::new(move |item: &NavItem, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.active = item.key();
                    state.menu_open = false;
                    cx.notify();
                });
                if let Some(on_click) = &item.on_click {
                    on_click(window, cx);
                }
                if let Some(on_item_select) = &on_item_select {
                    on_item_select(item, window, cx);
                }
                if let Some(on_navigate) = &on_navigate {
                    on_navigate(&item.href, window, cx);
                }
            })
        };

        let badge = |badge: SharedString| {
            div()
                .px_1p5()
                .py_0p5()
                .rounded(theme.rounded())
                .text_size(px(9.))
                .line_height(px(9.))
                .font_family(theme.font_mono.clone())
                .bg(theme.surface_raised)
                .border_1()
                .border_color(theme.border)
                .text_color(theme.text_secondary)
                .child(badge)
        };

        let mut cta = match self.cta {
            Some(cta) => cta,
            None => {
                let hover = Hover::colors(window, cx, key(&id, "cta"));
                let on_navigate = on_navigate.clone();
                // An `<a href>`: a tab stop, with `focus-ring`.
                let focus = keyed_focus(window, cx, key(&id, "cta-focus"), true);
                let focus_visible = focus::is_focus_visible(&focus, window, cx);
                Some(
                    div()
                        .id(key(&id, "cta-button"))
                        .track_focus(&focus)
                        .relative()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px(px(14.))
                        .py_1p5()
                        .rounded(theme.rounded_lg())
                        .bg(hover.mix(hsla(0xfafafa), hsla(0xffffff)))
                        .text_color(hsla(0x050505))
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .tw_shadow_xs()
                        .cursor_pointer()
                        .on_hover(hover.listener())
                        .on_click(move |event, window, cx| {
                            if crate::focus::clicked_by(event, gpui::KeyboardButton::Enter)
                                && let Some(on_navigate) = &on_navigate
                            {
                                on_navigate(&"#get-started".into(), window, cx);
                            }
                        })
                        .child("Get Started")
                        .child(Icon::new(IconName::ArrowRight).size(px(14.)).color(hsla(0x050505)))
                        .when(focus_visible, |cta| {
                            cta.child(focus_ring(theme.rounded_lg(), theme.accent_ring))
                        })
                        .into_any_element(),
                )
            }
        };

        let brand = self.brand.unwrap_or_else(|| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .size_7()
                        .rounded(theme.rounded_lg())
                        .bg(theme.surface_raised)
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .font_weight(FontWeight::BOLD)
                        .tw_text_xs()
                        .text_color(theme.text_primary)
                        .child("E"),
                )
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .tw_text_sm()
                        .text_color(theme.text_primary)
                        // `tracking-tight`
                        .child(TrackedText::new("EasyUI", -0.025)),
                )
                .into_any_element()
        });
        let brand_href = self.brand_href.clone();
        let brand_focus = keyed_focus(window, cx, key(&id, "brand-focus"), true);
        let brand_visible = focus::is_focus_visible(&brand_focus, window, cx);
        let brand = div()
            .id(key(&id, "brand"))
            .track_focus(&brand_focus)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .rounded(theme.rounded_lg())
            .cursor_pointer()
            .on_click({
                let on_navigate = on_navigate.clone();
                move |event, window, cx| {
                    if crate::focus::clicked_by(event, gpui::KeyboardButton::Enter)
                        && let Some(on_navigate) = &on_navigate
                    {
                        on_navigate(&brand_href, window, cx);
                    }
                }
            })
            .child(brand)
            .when(brand_visible, |brand| {
                brand.child(focus_ring(theme.rounded_lg(), theme.accent_ring))
            });

        let mut nav = div().flex().items_center().justify_between().gap_4().child(brand);

        if md {
            let mut links = div()
                .id(key(&id, "links"))
                .relative()
                .flex()
                .items_center()
                .gap_1()
                .child(slot_probe(&measured, LINKS))
                .on_hover({
                    let state = state.clone();
                    move |hovered, _, cx| {
                        if !hovered {
                            state.update(cx, |state, cx| {
                                state.hovered = None;
                                cx.notify();
                            })
                        }
                    }
                });
            let pill =
                |index: usize, name: &str, transition: Spring, border: bool, window: &mut Window, cx: &mut App| {
                    let target = measured.read(cx).relative(index, LINKS)?;
                    let bounds = animate_bounds(window, cx, &key(&id, name), target, transition);
                    Some(
                        div()
                            .absolute()
                            .left(bounds.origin.x)
                            .top(bounds.origin.y)
                            .w(bounds.size.width)
                            .h(bounds.size.height)
                            .rounded(theme.rounded_lg())
                            .bg(theme.surface_raised)
                            .when(border, |pill| pill.border_1().border_color(theme.border)),
                    )
                };
            let active_index = items.iter().position(|item| item.key() == active);
            let hover_pill = hovered.and_then(|index| pill(index, "hover-pill", Spring::SNAPPY, false, window, cx));
            let active_pill = active_index
                .filter(|_| hovered.is_none())
                .and_then(|index| pill(index, "active-pill", Spring::GENTLE, true, window, cx));
            links = links.children(hover_pill).children(active_pill);

            for (index, item) in items.iter().enumerate() {
                let current = item.key() == active;
                let hover = Hover::colors(window, cx, key_n(&id, "link", index));
                let activeness = motion::animate(
                    window,
                    cx,
                    key_n(&id, "link-active", index),
                    if current { 1. } else { 0. },
                    Tween::TAILWIND,
                );
                let color = motion::mix_css(
                    hover.mix(theme.text_subtle, theme.text_primary),
                    theme.text_primary,
                    activeness,
                );
                let focus = keyed_focus(window, cx, key_n(&id, "link-focus", index), true);
                let focus_visible = focus::is_focus_visible(&focus, window, cx);
                let on_hover = hover.listener();
                let (state, select, item_for_click) = (state.clone(), select.clone(), item.clone());
                links = links.child(
                    div()
                        .id(key_n(&id, "link-button", index))
                        .track_focus(&focus)
                        .relative()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_3()
                        .py_1p5()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .rounded(theme.rounded_lg())
                        .text_color(color)
                        .cursor_pointer()
                        .child(slot_probe(&measured, index))
                        .on_hover(move |hovered, window, cx| {
                            on_hover(hovered, window, cx);
                            if *hovered {
                                state.update(cx, |state, cx| {
                                    state.hovered = Some(index);
                                    cx.notify();
                                })
                            }
                        })
                        .on_click(move |event, window, cx| {
                            if crate::focus::clicked_by(event, gpui::KeyboardButton::Enter) {
                                select(&item_for_click, window, cx);
                            }
                        })
                        .children(item.icon.map(|icon| Icon::new(icon).size(px(14.)).color(color)))
                        .child(item.label.clone())
                        .children(item.badge.clone().map(badge))
                        .when(item.external, |link| {
                            link.child(Icon::new(IconName::ExternalLink).size(px(12.)).color(theme.text_subtle))
                        })
                        .when(focus_visible, |link| {
                            link.child(focus_ring(theme.rounded_lg(), theme.accent_ring))
                        }),
                );
            }
            nav = nav
                .child(links)
                .child(div().flex().flex_none().items_center().gap_3().children(cta.take()));
        } else {
            let hover = Hover::colors(window, cx, key(&id, "toggle"));
            let shown = motion::animate_from(
                window,
                cx,
                key(&id, if menu_open { "toggle-close" } else { "toggle-menu" }),
                0.,
                1.,
                Spring::SNAPPY,
            );
            let state_for_toggle = state.clone();
            let focus = keyed_focus(window, cx, key(&id, "toggle-focus"), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            nav = nav.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(sm, |row| row.children(cta.take()))
                    .child(
                        div()
                            .id(key(&id, "toggle-button"))
                            .track_focus(&focus)
                            .relative()
                            .p_2()
                            .rounded(theme.rounded_lg())
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(hover.mix(theme.border, theme.border_hover))
                            .cursor_pointer()
                            .on_hover(hover.listener())
                            .on_click(move |_, _, cx| {
                                state_for_toggle.update(cx, |state, cx| {
                                    state.menu_open = !state.menu_open;
                                    cx.notify();
                                })
                            })
                            .child(
                                div().opacity(shown.clamp(0., 1.)).child(
                                    Icon::new(if menu_open { IconName::X } else { IconName::Menu })
                                        .rotate(gpui::Radians(motion::lerp(-90., 0., shown).to_radians()))
                                        .color(hover.mix(theme.text_subtle, theme.text_primary)),
                                ),
                            )
                            .when(focus_visible, |toggle| {
                                // The toggle has a border: the ring goes outside it.
                                toggle.child(focus::outline_with_border(
                                    theme.rounded_lg(),
                                    1.,
                                    1.,
                                    1.,
                                    theme.accent_ring,
                                ))
                            }),
                    ),
            );
        }

        // The menu of narrow windows, sliding open to the height of its content.
        let menu = (!md)
            .then(|| motion::presence(window, cx, key(&id, "menu"), menu_open, Spring::GENTLE))
            .flatten()
            .map(|shown| {
                let height = measured
                    .read(cx)
                    .get(MENU)
                    .map_or(0., |menu| f32::from(menu.size.height));
                let mut entries = div().flex().flex_col().gap_1().pb_2();
                for (index, item) in items.iter().enumerate() {
                    let current = item.key() == active;
                    let hover = Hover::colors(window, cx, key_n(&id, "menu-link", index));
                    let color = if current {
                        theme.text_primary
                    } else {
                        hover.mix(theme.text_subtle, theme.text_primary)
                    };
                    let (select, item_for_click) = (select.clone(), item.clone());
                    let focus = keyed_focus(window, cx, key_n(&id, "menu-link-focus", index), true);
                    let focus_visible = focus::is_focus_visible(&focus, window, cx);
                    entries = entries.child(
                        div()
                            .id(key_n(&id, "menu-link-button", index))
                            .track_focus(&focus)
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_3()
                            .py_2()
                            .rounded(theme.rounded_lg())
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color)
                            .cursor_pointer()
                            .map(|link| {
                                if current {
                                    link.bg(theme.surface_raised).border_1().border_color(theme.border)
                                } else {
                                    link.bg(hover.mix(theme.surface_raised.alpha(0.), theme.surface_raised))
                                }
                            })
                            .on_hover(hover.listener())
                            .on_click(move |event, window, cx| {
                                if crate::focus::clicked_by(event, gpui::KeyboardButton::Enter) {
                                    select(&item_for_click, window, cx);
                                }
                            })
                            .when(focus_visible, |link| {
                                // The current link has a border: the ring goes outside it.
                                let border = if current { 1. } else { 0. };
                                link.child(focus::outline_with_border(
                                    theme.rounded_lg(),
                                    border,
                                    1.,
                                    1.,
                                    theme.accent_ring,
                                ))
                            })
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .children(item.icon.map(|icon| Icon::new(icon).color(color)))
                                    .child(item.label.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .children(item.badge.clone().map(badge))
                                    .when(item.external, |row| {
                                        row.child(
                                            Icon::new(IconName::ExternalLink).size(px(12.)).color(theme.text_subtle),
                                        )
                                    }),
                            ),
                    );
                }
                if let Some(cta) = cta.take() {
                    entries = entries.child(
                        div()
                            .pt_2()
                            .mt_2()
                            .border_t_1()
                            .border_color(theme.border)
                            .flex()
                            .flex_col()
                            .child(cta),
                    );
                }
                // `pt-3` and the top border stay when the height is 0, as in a border-box.
                div()
                    .overflow_hidden()
                    .pt_3()
                    .mt_3()
                    .border_t_1()
                    .border_color(theme.border)
                    .relative()
                    .top(px(motion::lerp(-8., 0., shown)))
                    .opacity(shown.clamp(0., 1.))
                    .h(px(13. + height * shown.max(0.)))
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .child(slot_probe(&measured, MENU))
                            .child(entries),
                    )
            });

        // Esc closes the menu, wherever the focus is.
        on_window_key(window, cx, key(&id, "keys"), {
            let state = state.clone();
            move |keystroke, _, cx| {
                if keystroke.key == "escape" {
                    state.update(cx, |state, cx| {
                        if state.menu_open {
                            state.menu_open = false;
                            cx.notify();
                        }
                    });
                }
            }
        });

        let bar = div()
            .relative()
            .mx_auto()
            .bg(if self.glass {
                theme.surface.alpha(0.9)
            } else {
                theme.surface
            })
            .map(|bar| {
                if floating {
                    bar.max_w(px(1024.))
                        .rounded(theme.rounded_2xl())
                        .border_1()
                        .border_color(theme.border)
                        .px_5()
                        .py_2p5()
                        .shadow(vec![crate::theme::shadow(0., 12., 32., 0., gpui::black().alpha(0.5))])
                } else {
                    bar.w_full().border_b_1().border_color(theme.border).px_8().py_3p5()
                }
            })
            .child(nav)
            .children(menu);
        let header = div()
            .w_full()
            .map(|header| if floating { header.pt_4().px_6() } else { header })
            .child(bar);

        match self.scroll.filter(|_| self.sticky) {
            Some(scroll) => {
                let shift = sticky_offset(measured.read(cx), PLACE, &scroll, 0.);
                div()
                    .relative()
                    .w_full()
                    .child(slot_probe_in(&measured, PLACE, &scroll))
                    .child(on_top(
                        scroll.bounds(),
                        div().relative().top(px(shift)).w_full().child(header),
                    ))
                    .into_any_element()
            }
            None => header.into_any_element(),
        }
    }
}
