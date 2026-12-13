//! EasyUI's Stacked Cards (<https://easyui.site/components/stacked-cards>).
//!
//! ## Differences from EasyUI
//!
//! - `position: sticky` is done by the column itself: while it is drawn, it moves each card down to stay
//!   `4.5rem + 16px × index` below the top of the scrolled area it is in (or of the window), and no lower than the
//!   column's end, as a sticky box stays in its containing block.
//! - The cards' `scale` (from `useScroll` and `useTransform`, about their top center) draws the card at that size:
//!   its width, its text, its spacing and its corners scaled, centered on the place of the full-size card. The scroll
//!   progress it follows is the last frame's.
//! - An image that does not load (the gallery's GPUI app has no HTTP client, so a web address never does) shows a
//!   dark two-color gradient instead. The image's `hover:scale-105` is not drawn: GPUI clips to rectangles, and a
//!   scaled image would show outside the card's round corners.
//! - `tracking-tight` is not drawn. The breakpoints (`sm`, `md`, `lg`) follow the window's width, as CSS's follow the
//!   viewport's.

use gpui::{
    AnyElement, App, Bounds, BoxShadow, ClickEvent, ElementId, Entity, FontWeight, GlobalElementId, Hsla, ImageSource,
    InspectorElementId, IntoElement, KeyboardButton, LayoutId, MouseButton, ObjectFit, ParentElement, Pixels,
    Refineable, RenderOnce, SharedString, Style, Styled, StyledImage, Window, canvas, div, img, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative,
};

use crate::card_canvas::{P2, flag, hex, hexa, key, place, stroke_round};
use crate::focus::{is_focus_visible, outline};
use crate::motion::{self, Tween};
use crate::tailwind::{TailwindText, ZINC_200, ZINC_300, ZINC_400, ZINC_600, ZINC_800, ZINC_900, ZINC_950};
use crate::theme::ActiveTheme;

/// One card in [`StackedCards`] (`StackedCard`).
#[derive(Clone, Debug)]
pub struct StackedCard {
    id: SharedString,
    title: SharedString,
    description: SharedString,
    image: SharedString,
    image_alt: Option<SharedString>,
    href: Option<SharedString>,
    cta_label: Option<SharedString>,
}

impl StackedCard {
    /// A card with its id, its title, its text and its image (a web address, or a path of the app's assets).
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        image: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: description.into(),
            image: image.into(),
            image_alt: None,
            href: None,
            cta_label: None,
        }
    }

    /// What the image shows (`imageAlt`). EasyUI gives it to screen readers; GPUI has none, so it is kept unused.
    pub fn image_alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.image_alt = Some(alt.into());
        self
    }

    /// The page the card's link opens (`href`). The link shows only with a label too.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// The link's label (`ctaLabel`). The link shows only with an `href` too.
    pub fn cta_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cta_label = Some(label.into());
        self
    }
}

fn default_cards() -> Vec<StackedCard> {
    vec![
        StackedCard::new(
            "1",
            "Annual letter 2025",
            "We survived another year of meetings, deadlines, bugs, and pretending everything was part of the plan.",
            "https://images.unsplash.com/photo-1497366811353-6870744d04b2?auto=format&fit=crop&w=1600&q=85",
        )
        .image_alt("Modern office interior")
        .cta_label("Read the damage"),
        StackedCard::new(
            "2",
            "Building for the future",
            "A deep dive into how we build things nobody asked for, then spend three weeks fixing them.",
            "https://images.unsplash.com/photo-1556761175-b413da4baf72?auto=format&fit=crop&w=1200&q=85",
        )
        .image_alt("Team collaborating in an office")
        .cta_label("See the chaos"),
        StackedCard::new(
            "3",
            "Inside the journey",
            "One person's inspiring journey from 'this should be easy' to 47 browser tabs.",
            "https://images.unsplash.com/photo-1500530855697-b586d89ba3ee?auto=format&fit=crop&w=1200&q=85",
        )
        .image_alt("Person exploring a landscape")
        .cta_label("Join the adventure"),
        StackedCard::new(
            "4",
            "The internet economy",
            "Servers go brrrr. Investors go hmm. Developers go 'works on my machine'.",
            "https://images.unsplash.com/photo-1558494949-ef010cbdcc31?auto=format&fit=crop&w=1200&q=85",
        )
        .image_alt("Technology infrastructure")
        .cta_label("Make it make sense"),
    ]
}

/// A column of large cards that stick under the top of the scrolled area one over another, each shrinking a little
/// as the next ones stack on it.
///
/// ```no_run
/// use egpui::StackedCards;
/// # fn view() -> impl gpui::IntoElement {
/// StackedCards::new("stack").title("Stories")
/// # }
/// ```
#[derive(IntoElement)]
pub struct StackedCards {
    id: ElementId,
    cards: Vec<StackedCard>,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
}

impl StackedCards {
    /// EasyUI's four cards. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            cards: default_cards(),
            title: None,
            subtitle: None,
        }
    }

    /// The cards (`cards`). With none, nothing is drawn.
    pub fn cards(mut self, cards: impl IntoIterator<Item = StackedCard>) -> Self {
        self.cards = cards.into_iter().collect();
        self
    }

    /// The heading over the cards (`title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The line under the heading (`subtitle`).
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

/// The window's width against Tailwind's breakpoints.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Screen {
    Base,
    Sm,
    Md,
    Lg,
}

impl Screen {
    fn of(window: &Window) -> Self {
        match f32::from(window.viewport_size().width) {
            width if width >= 1024. => Self::Lg,
            width if width >= 768. => Self::Md,
            width if width >= 640. => Self::Sm,
            _ => Self::Base,
        }
    }

    /// The value for no breakpoint, `sm:` and `lg:`.
    fn pick<T>(self, base: T, sm: T, lg: T) -> T {
        match self {
            Self::Base => base,
            Self::Sm | Self::Md => sm,
            Self::Lg => lg,
        }
    }
}

/// The sticky offset of the first card (`4.5rem`); each next one is 16px lower.
const STICKY_TOP: f32 = 72.;

impl RenderOnce for StackedCards {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let dark = cx.theme().is_dark();
        if self.cards.is_empty() {
            return div().into_any_element();
        }
        let screen = Screen::of(window);
        let progress = window.use_keyed_state(key(&id, "progress"), cx, |_, _| 0_f32);
        let scroll = *progress.read(cx);
        let total = self.cards.len();

        let mut items = Vec::with_capacity(total);
        for (index, card) in self.cards.iter().enumerate() {
            // `useTransform(progress, [index / total, 1], [1, targetScale])`, clamped.
            let target = if total > 1 {
                1. - (total - index - 1) as f32 * 0.075
            } else {
                1.
            };
            let start = index as f32 / total as f32;
            let t = if scroll <= start {
                0.
            } else {
                ((scroll - start) / (1. - start)).min(1.)
            };
            let scale = motion::lerp(1., target, t);
            let look = CardLook {
                id: &id,
                index,
                card,
                screen,
                dark,
            };
            let spacer = look.render(1., window, cx).invisible();
            let shown = look.render(scale, window, cx);
            items.push(
                div()
                    .relative()
                    .w_full()
                    .child(spacer)
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left(relative((1. - scale) / 2.))
                            .w(relative(scale))
                            .child(shown),
                    )
                    .into_any_element(),
            );
        }

        let column = StickyColumn {
            children: items,
            gap: screen.pick(40., 64., 64.),
            padding_bottom: screen.pick(96., 144., 144.),
            progress,
        };

        let mut inner = div()
            .mx_auto()
            .w_full()
            .max_w(px(1160.))
            .px(px(screen.pick(16., 24., 32.)));
        if self.title.is_some() || self.subtitle.is_some() {
            let mut heading = div().mb(px(screen.pick(32., 48., 48.)));
            if screen == Screen::Base {
                heading = heading.text_center();
            }
            if let Some(title) = &self.title {
                let title = div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(hex(if dark { 0xffffff } else { ZINC_950 }))
                    .child(title.clone());
                let (size, line) = screen.pick((24., 32.), (36., 40.), (48., 48.));
                heading = heading.child(title.tw_text(size, line));
            }
            if let Some(subtitle) = &self.subtitle {
                let subtitle = div()
                    .mt_2()
                    .text_color(hex(if dark { ZINC_400 } else { ZINC_600 }))
                    .child(subtitle.clone());
                let (size, line) = screen.pick((14., 20.), (16., 24.), (18., 28.));
                heading = heading.child(subtitle.tw_text(size, line));
            }
            inner = inner.child(heading);
        }

        div()
            .id(id)
            .relative()
            .w_full()
            .py(px(screen.pick(32., 64., 64.)))
            .line_height(relative(1.5))
            .child(inner.child(column))
            .into_any_element()
    }
}

/// How one card looks at one scale.
struct CardLook<'a> {
    id: &'a ElementId,
    index: usize,
    card: &'a StackedCard,
    screen: Screen,
    dark: bool,
}

impl CardLook<'_> {
    fn render(&self, s: f32, window: &mut Window, cx: &mut App) -> gpui::Div {
        let (screen, dark, card) = (self.screen, self.dark, self.card);
        let even = self.index.is_multiple_of(2);
        let (ground, text, border): (Hsla, Hsla, Hsla) = match (even, dark) {
            (true, _) => (hex(ZINC_950), hex(0xffffff), hex(ZINC_800)),
            (false, true) => (hex(ZINC_900), hex(0xffffff), hex(ZINC_800)),
            (false, false) => (hex(0xffffff), hex(ZINC_950), hex(ZINC_200)),
        };
        let radius = screen.pick(22., 28., 28.) * s;
        let inner = (radius - 1.).max(0.);
        let two_columns = screen >= Screen::Md;

        let (title_size, title_line) = screen.pick((24., 30.), (36., 45.), (48., 60.));
        let mut title_block = div().flex().flex_col().gap(px(screen.pick(12., 16., 16.) * s)).child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_size(px(title_size * s))
                .line_height(px(title_line * s))
                .child(card.title.clone()),
        );
        title_block = title_block.min_w_0();

        let (text_size, _) = screen.pick((14., 20.), (16., 24.), (18., 28.));
        let mut bottom = div().pt(px(screen.pick(24., 40., 40.) * s)).child(
            div()
                .max_w(px(576. * s))
                .text_size(px(text_size * s))
                .line_height(relative(1.625))
                .text_color(if even || dark { hex(ZINC_300) } else { hex(ZINC_600) })
                .child(card.description.clone()),
        );
        if let (Some(label), Some(href)) = (&card.cta_label, &card.href) {
            bottom = bottom.child(
                div()
                    .mt(px(screen.pick(24., 32., 32.) * s))
                    .flex()
                    .child(self.link(label, href, even, s, window, cx)),
            );
        }
        let content = div()
            .flex()
            .flex_col()
            .justify_between()
            .p(px(screen.pick(24., 40., 48.) * s))
            .child(title_block)
            .child(bottom);

        let mut picture = div()
            .relative()
            .w_full()
            .min_h(px(220. * s))
            .overflow_hidden()
            .child(card_image(
                card,
                self.index,
                if two_columns {
                    [0., inner, inner, 0.]
                } else {
                    [inner, inner, 0., 0.]
                },
            ));
        if two_columns {
            picture = picture.h_full();
        } else {
            picture = picture.h(px(screen.pick(220., 280., 280.) * s)).child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(relative(0.5))
                    .bg(linear_gradient(
                        0.,
                        linear_color_stop(hexa(0x000000, 0.25), 0.),
                        linear_color_stop(hexa(0x000000, 0.), 1.),
                    )),
            );
        }

        let grid = div()
            .grid()
            .grid_cols(if two_columns { 2 } else { 1 })
            .min_h(px(screen.pick(460., 500., 500.) * s));
        let grid = if two_columns {
            grid.child(content).child(picture)
        } else {
            grid.child(picture).child(content)
        };

        let shadow = if dark {
            BoxShadow {
                color: hexa(0x000000, 0.5),
                offset: point(px(0.), px(20. * s)),
                blur_radius: px(50. * s),
                spread_radius: px(0.),
            }
        } else {
            BoxShadow {
                color: hexa(0x000000, 0.1),
                offset: point(px(0.), px(12. * s)),
                blur_radius: px(36. * s),
                spread_radius: px(0.),
            }
        };
        div()
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(px(radius))
            .border_1()
            .border_color(border)
            .bg(ground)
            .text_color(text)
            .shadow(vec![shadow])
            .child(grid)
    }

    fn link(
        &self,
        label: &SharedString,
        href: &SharedString,
        even: bool,
        s: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let link_key = ElementId::NamedChild(Box::new(self.id.clone()), format!("link-{}", self.card.id).into());
        let (hovered, hover) = flag(window, cx, key(&link_key, "hover"));
        let (pressed, press) = flag(window, cx, key(&link_key, "press"));
        let light = motion::animate(
            window,
            cx,
            key(&link_key, "light"),
            if hovered { 1. } else { 0. },
            Tween::tailwind(0.2),
        );
        let press_scale = motion::animate(
            window,
            cx,
            key(&link_key, "scale"),
            if pressed { 0.98 } else { 1. },
            Tween::tailwind(0.2),
        );
        let (ground, lit, color) = if even || self.dark {
            (hex(0xffffff), hex(ZINC_200), hex(ZINC_950))
        } else {
            (hex(ZINC_950), hex(ZINC_800), hex(0xffffff))
        };
        let s = s * press_scale;
        let (size, line) = if self.screen == Screen::Base {
            (12., 16.)
        } else {
            (14., 20.)
        };
        let href = href.clone();
        let release = press.clone();
        // An `<a href>`: a tab stop with the page's `:focus-visible` outline, scaled with the card.
        let focus = window
            .use_keyed_state(key(&link_key, "focus"), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let ring = is_focus_visible(&focus, window, cx);
        let indicator = cx.theme().indicator_active;
        div()
            .id(link_key)
            .track_focus(&focus)
            .relative()
            .flex()
            .items_center()
            .gap(px(8. * s))
            .rounded(px(19.6 * s))
            .px(px(20. * s))
            .py(px(10. * s))
            .bg(motion::mix_css(ground, lit, light))
            .text_color(color)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(size * s))
            .line_height(px(line * s))
            .cursor_pointer()
            .on_hover(move |hovered, _, cx| hover.set(*hovered, cx))
            .on_mouse_down(MouseButton::Left, move |_, _, cx| press.set(true, cx))
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release.set(false, cx))
            // A link follows Enter, and not Space.
            .on_click(move |event, _, cx| {
                if !matches!(event, ClickEvent::Keyboard(click) if click.button == KeyboardButton::Space) {
                    cx.open_url(&href)
                }
            })
            .child(label.clone())
            .child(arrow(15. * s, color))
            .when(ring, |link| {
                link.child(outline(px(19.6 * s), 2. * s, 2. * s, indicator))
            })
    }
}

/// The card's image, with the card's inner corners at `radii` (top-left, top-right, bottom-right, bottom-left), or a
/// gradient when it does not load.
fn card_image(card: &StackedCard, index: usize, radii: [f32; 4]) -> impl IntoElement + use<> {
    const FALLBACKS: [(u32, u32); 4] = [
        (0x3b4252, 0x1c1f26),
        (0x4a3f35, 0x1f1a16),
        (0x2f4a3a, 0x141f19),
        (0x2a3550, 0x11151f),
    ];
    let (top, bottom) = FALLBACKS[index % FALLBACKS.len()];
    let corners = move |element: gpui::Div| {
        element
            .rounded_tl(px(radii[0]))
            .rounded_tr(px(radii[1]))
            .rounded_br(px(radii[2]))
            .rounded_bl(px(radii[3]))
    };
    img(ImageSource::from(card.image.clone()))
        .absolute()
        .size_full()
        .rounded_tl(px(radii[0]))
        .rounded_tr(px(radii[1]))
        .rounded_br(px(radii[2]))
        .rounded_bl(px(radii[3]))
        .object_fit(ObjectFit::Cover)
        .with_fallback(move || {
            corners(div().size_full())
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(hex(top), 0.),
                    linear_color_stop(hex(bottom), 1.),
                ))
                .into_any_element()
        })
}

/// EasyUI's arrow (`M5 12H19M13 6L19 12L13 18`), `size` px square.
fn arrow(size: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let at = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let scale = size / 24.;
            let shaft: [P2; 2] = [(5., 12.), (19., 12.)];
            let head: [P2; 3] = [(13., 6.), (19., 12.), (13., 18.)];
            stroke_round(window, &place(&shaft, at, scale), 2. * scale, color);
            stroke_round(window, &place(&head, at, scale), 2. * scale, color);
        },
    )
    .size(px(size))
    .flex_none()
}

/// The column of cards: a flex column that moves each child down to its sticky place before painting it, and records
/// the scroll progress through itself (`useScroll` with `offset: ['start start', 'end end']`).
struct StickyColumn {
    children: Vec<AnyElement>,
    gap: f32,
    padding_bottom: f32,
    progress: Entity<f32>,
}

impl IntoElement for StickyColumn {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl gpui::Element for StickyColumn {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let children: Vec<LayoutId> = self
            .children
            .iter_mut()
            .map(|child| child.request_layout(window, cx))
            .collect();
        let mut layout = div()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(self.gap))
            .pb(px(self.padding_bottom));
        let mut style = Style::default();
        style.refine(layout.style());
        (window.request_layout(style, children.iter().copied(), cx), children)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        children: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let view = window.content_mask().bounds;
        let content_bottom = f32::from(bounds.bottom()) - self.padding_bottom;
        for (index, (child, layout)) in self.children.iter_mut().zip(children.iter()).enumerate() {
            let child_bounds = window.layout_bounds(*layout);
            let shift = sticky_shift(
                f32::from(child_bounds.top()),
                f32::from(child_bounds.bottom()),
                f32::from(view.top()) + STICKY_TOP + 16. * index as f32,
                content_bottom,
            );
            window.with_element_offset(point(px(0.), px(shift)), |window| {
                child.prepaint(window, cx);
            });
        }
        let progress = scroll_progress(
            f32::from(bounds.top()),
            f32::from(bounds.size.height),
            f32::from(view.top()),
            f32::from(view.size.height),
        );
        if (progress - *self.progress.read(cx)).abs() > 1e-4 {
            self.progress.update(cx, |value, cx| {
                *value = progress;
                cx.notify();
            });
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for child in &mut self.children {
            child.paint(window, cx);
        }
    }
}

/// How far down a sticky box at `top`..`bottom` moves to stay at `stick` without passing `limit`.
fn sticky_shift(top: f32, bottom: f32, stick: f32, limit: f32) -> f32 {
    (stick - top).min(limit - bottom).max(0.)
}

/// `useScroll`'s progress for `offset: ['start start', 'end end']`: 0 when the target's top meets the view's, 1 when
/// their bottoms meet.
fn scroll_progress(target_top: f32, target_height: f32, view_top: f32, view_height: f32) -> f32 {
    let range = target_height - view_height;
    if range <= 0. {
        return if view_top >= target_top { 1. } else { 0. };
    }
    ((view_top - target_top) / range).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticky_boxes_stop_at_their_place_and_at_the_end() {
        // Below the sticky line: stays.
        assert_eq!(sticky_shift(300., 800., 72., 3000.), 0.);
        // Scrolled past: moves down to the line.
        assert_eq!(sticky_shift(-100., 400., 72., 3000.), 172.);
        // Near the column's end: stops there.
        assert_eq!(sticky_shift(-100., 400., 72., 450.), 50.);
    }

    #[test]
    fn progress_runs_from_top_to_bottom() {
        assert_eq!(scroll_progress(0., 3000., -100., 800.), 0.);
        assert_eq!(scroll_progress(-1100., 3000., 0., 800.), 0.5);
        assert_eq!(scroll_progress(-5000., 3000., 0., 800.), 1.);
    }
}
