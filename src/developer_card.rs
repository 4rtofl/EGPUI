// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Developer Card (<https://easyui.site/components/developer-card>).
//!
//! ## Differences from EasyUI
//!
//! - The portrait is EasyUI's SVG drawn into a picture as large as the avatar's pixels, cut to the circle there. A
//!   photo is cut to its middle square and drawn round.
//! - `whileTap` shrinks a button's ground, text and icon about its center, as a `scale` would.
//! - `ring-1` around the card is not drawn: on easyui.site the card's own `box-shadow` replaces it.
//! - `liveClock` shows the computer's local time on Unix (macOS and Linux) and UTC elsewhere.
//! - `avatar_alt` is kept, and nothing reads it out; `aria-label` is not set.
//! - `prefers-reduced-motion`, which stops the banner and the buttons from moving, is not followed: GPUI has no such
//!   setting. `className` is not offered.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyElement, App, AsyncWindowContext, ClipboardItem, Div, ElementId, Entity, FontWeight, HoverListenerMode, Hsla,
    IntoElement, KeyboardButton, ParentElement, RenderImage, RenderOnce, SharedString, SharedUri, Styled, Task,
    WeakEntity, Window, div, img, prelude::*, px, relative,
};

use crate::canvas_2d::svg_image;
use crate::card_canvas::{hex, hexa, key};
use crate::focus::{clicked_by, is_focus_visible, keyed_focus, outline};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Spring, Tween};
use crate::photo;
use crate::pointer::Pointer;
use crate::pressable::{self, TAP_KEYS};
use crate::tailwind::{
    AMBER_400, EMERALD_400, NEUTRAL_100, NEUTRAL_200, NEUTRAL_400, NEUTRAL_500, NEUTRAL_900, NEUTRAL_950, TailwindText,
};
use crate::text::TrackedText;
use crate::theme::{ActiveTheme, shadow};

type HireHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type CopyHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// The colors of a [`DeveloperCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeveloperCardTheme {
    /// A black card.
    #[default]
    Dark,
    /// A white card.
    Light,
    /// Black or white as the app's theme.
    Auto,
}

/// A compact card for hiring someone: their role and the time, a portrait, the name and whether they are available, a
/// button to hire them and one that copies their email, with a green banner tucked under the card.
///
/// ```no_run
/// use egpui::DeveloperCard;
/// # fn view() -> impl gpui::IntoElement {
/// DeveloperCard::new("developer")
///     .name("Suraj Maurya")
///     .on_copy_email(|email, _, _| println!("copied {email}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct DeveloperCard {
    id: ElementId,
    role: SharedString,
    name: SharedString,
    organization: Option<SharedString>,
    status_text: SharedString,
    available: bool,
    time: SharedString,
    live_clock: bool,
    email: SharedString,
    avatar_url: Option<SharedUri>,
    avatar_alt: Option<SharedString>,
    hire_label: SharedString,
    copy_label: SharedString,
    hire_href: Option<SharedString>,
    on_hire: Option<HireHandler>,
    on_copy_email: Option<CopyHandler>,
    banner_text: SharedString,
    show_banner: bool,
    theme: DeveloperCardTheme,
}

impl DeveloperCard {
    /// EasyUI's own card, as its props default to. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            role: "Developer".into(),
            name: "Suraj Maurya".into(),
            organization: None,
            status_text: "Available for Work".into(),
            available: true,
            time: "9:41pm".into(),
            live_clock: false,
            email: "suraj@easyui.site".into(),
            avatar_url: None,
            avatar_alt: None,
            hire_label: "Hire Me".into(),
            copy_label: "Copy Email".into(),
            hire_href: None,
            on_hire: None,
            on_copy_email: None,
            banner_text: "Currently High On Creativity".into(),
            show_banner: true,
            theme: DeveloperCardTheme::default(),
        }
    }

    /// The role in the top left corner.
    pub fn role(mut self, role: impl Into<SharedString>) -> Self {
        self.role = role.into();
        self
    }

    /// The person's name.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// A company or handle after the name: `Suraj Maurya @ EasyUI`.
    pub fn organization(mut self, organization: impl Into<SharedString>) -> Self {
        self.organization = Some(organization.into());
        self
    }

    /// The status beside the dot (`statusText`).
    pub fn status_text(mut self, text: impl Into<SharedString>) -> Self {
        self.status_text = text.into();
        self
    }

    /// Whether the dot is green (available) or amber (busy).
    pub fn available(mut self, available: bool) -> Self {
        self.available = available;
        self
    }

    /// The time in the top right corner.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = time.into();
        self
    }

    /// Shows the computer's local time instead of [`DeveloperCard::time`], read again every 30 seconds
    /// (`liveClock`).
    pub fn live_clock(mut self, live: bool) -> Self {
        self.live_clock = live;
        self
    }

    /// The email the second button copies.
    pub fn email(mut self, email: impl Into<SharedString>) -> Self {
        self.email = email.into();
        self
    }

    /// The address of a photo to show instead of the drawn portrait (`avatarUrl`).
    pub fn avatar_url(mut self, url: impl Into<SharedUri>) -> Self {
        self.avatar_url = Some(url.into());
        self
    }

    /// What the photo shows, for those who cannot see it (`avatarAlt`).
    pub fn avatar_alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.avatar_alt = Some(alt.into());
        self
    }

    /// The first button's label (`hireLabel`).
    pub fn hire_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hire_label = label.into();
        self
    }

    /// The second button's label (`copyLabel`).
    pub fn copy_label(mut self, label: impl Into<SharedString>) -> Self {
        self.copy_label = label.into();
        self
    }

    /// Makes the first button a link to this address (`hireHref`).
    pub fn hire_href(mut self, href: impl Into<SharedString>) -> Self {
        self.hire_href = Some(href.into());
        self
    }

    /// Runs `handler` when the first button is clicked, unless it is a link (`onHire`).
    pub fn on_hire(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_hire = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the email once it is copied (`onCopyEmail`).
    pub fn on_copy_email(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_copy_email = Some(Rc::new(handler));
        self
    }

    /// The text of the banner under the card (`bannerText`).
    pub fn banner_text(mut self, text: impl Into<SharedString>) -> Self {
        self.banner_text = text.into();
        self
    }

    /// Whether the banner is shown (`showBanner`).
    pub fn show_banner(mut self, show: bool) -> Self {
        self.show_banner = show;
        self
    }

    /// The card's colors, which do not follow the app's theme unless [`DeveloperCardTheme::Auto`].
    pub fn theme(mut self, theme: DeveloperCardTheme) -> Self {
        self.theme = theme;
        self
    }
}

/// How long the second button says "Copied".
const COPIED: Duration = Duration::from_millis(1800);
/// How long the first button says "Let's Talk".
const HIRED: Duration = Duration::from_millis(1600);
/// How often `live_clock` reads the time.
const CLOCK: Duration = Duration::from_secs(30);
/// The avatar's width and height.
const AVATAR: f32 = 58.;

/// EasyUI's drawn portrait, in a box of 96 × 96.
const PORTRAIT: &str = r##"<circle cx="48" cy="48" r="48" fill="#FFFFFF"/>
<g clip-path="url(#circle)" fill="none" stroke="#111113" stroke-width="2.4">
<path d="M17 96c2.5-15.5 14-24 31-24s28.5 8.5 31 24H17Z" fill="#3B7A4B" stroke-linejoin="round"/>
<path d="M36 73.5c3.5 5 8 7.5 12 7.5s8.5-2.5 12-7.5" stroke-linecap="round"/>
<path d="M41.5 64v10.5c2 3.2 11 3.2 13 0V64" fill="#FFFFFF" stroke-linecap="round"/>
<circle cx="29" cy="46.5" r="5" fill="#FFFFFF"/>
<circle cx="67" cy="46.5" r="5" fill="#FFFFFF"/>
<path d="M30.5 39c0-11 7.8-18.5 17.5-18.5S65.5 28 65.5 39v9.5c0 10.5-7.8 18.5-17.5 18.5S30.5 59 30.5 48.5V39Z" fill="#FFFFFF"/>
<path d="M29.5 39.5c-0.8-10.8 6.8-21 18.5-21 11.7 0 19.3 10.2 18.5 21-2.5-6.2-8.2-9.5-18.5-9.5s-16 3.3-18.5 9.5Z" fill="#1E1E22" stroke-width="2.2" stroke-linejoin="round"/>
<path d="M36 39c1.8-1 4.2-1 6 0" stroke-width="2" stroke-linecap="round"/>
<path d="M54 39c1.8-1 4.2-1 6 0" stroke-width="2" stroke-linecap="round"/>
<rect x="34" y="41.5" width="11" height="8.5" rx="3" stroke-width="2.2"/>
<rect x="51" y="41.5" width="11" height="8.5" rx="3" stroke-width="2.2"/>
<path d="M45 45.5h6" stroke-width="2"/>
<path d="M30.5 45h3.5M62 45h3.5" stroke-width="2"/>
<circle cx="39.5" cy="45.8" r="1.4" fill="#111113" stroke="none"/>
<circle cx="56.5" cy="45.8" r="1.4" fill="#111113" stroke="none"/>
<path d="M48 46.5v4.5c0 0.8 1 1.2 1.8 1.2" stroke-width="1.9" stroke-linecap="round"/>
<path d="M43 56.5c2.2 2 6.8 2 9.5 0" stroke-width="2.1" stroke-linecap="round"/>
<circle cx="36.5" cy="52.5" r="1.8" fill="#F9A8D4" stroke="none" opacity="0.65"/>
</g>"##;

/// The colors of a card on a black or a white ground.
struct Colors {
    ground: Hsla,
    title: Hsla,
    muted: Hsla,
    button: Hsla,
    button_hover: Hsla,
    button_text: Hsla,
}

impl Colors {
    fn of(dark: bool) -> Self {
        if dark {
            Self {
                ground: hex(0x050506),
                title: hex(0xffffff),
                muted: hex(NEUTRAL_400),
                button: hex(0x232326),
                button_hover: hex(0x2d2d31),
                button_text: hex(0xffffff),
            }
        } else {
            Self {
                ground: hex(0xffffff),
                title: hex(NEUTRAL_950),
                muted: hex(NEUTRAL_500),
                button: hex(NEUTRAL_100),
                button_hover: hexa(NEUTRAL_200, 0.8),
                button_text: hex(NEUTRAL_900),
            }
        }
    }
}

struct CardState {
    copied: bool,
    hired: bool,
    /// The `time` last given, to see it change.
    given: SharedString,
    /// The time shown.
    shown: SharedString,
    copied_reset: Option<Task<()>>,
    hired_reset: Option<Task<()>>,
    clock: Option<Task<()>>,
}

impl RenderOnce for DeveloperCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let app_dark = cx.theme().is_dark();
        let colors = Colors::of(match self.theme {
            DeveloperCardTheme::Dark => true,
            DeveloperCardTheme::Light => false,
            DeveloperCardTheme::Auto => app_dark,
        });

        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| CardState {
            copied: false,
            hired: false,
            given: self.time.clone(),
            shown: self.time.clone(),
            copied_reset: None,
            hired_reset: None,
            clock: None,
        });
        keep_time(&state, &self.time, self.live_clock, window, cx);
        let (copied, hired, time) = {
            let state = state.read(cx);
            (state.copied, state.hired, state.shown.clone())
        };

        let hover = Pointer::new(window, cx, key(&id, "hover"));
        let banner = self.show_banner.then(|| {
            let y = motion::animate(
                window,
                cx,
                key(&id, "banner"),
                if hover.hovered { 2. } else { 0. },
                Spring::new(360., 28., 0.5),
            );
            div()
                .absolute()
                .left_3()
                .right_3()
                .bottom(px(-y))
                .h(px(60.))
                .flex()
                .items_end()
                .justify_center()
                .rounded_b(px(26.))
                .bg(hex(0x43b75b))
                .px_4()
                .pb_2p5()
                // `shadow-sm`
                .shadow(vec![
                    shadow(0., 1., 3., 0., hexa(0x000000, 0.1)),
                    shadow(0., 1., 2., -1., hexa(0x000000, 0.1)),
                ])
                .child(
                    div()
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap_1p5()
                        .text_size(px(13.))
                        .line_height(relative(1.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hex(0xffffff))
                        .child(Icon::new(IconName::Zap).size(px(14.)).color(hex(0xffffff)))
                        .child(
                            div()
                                .min_w_0()
                                .child(TrackedText::new(self.banner_text, -0.01).truncate()),
                        ),
                )
        });

        let top = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .text_size(px(13.))
            .line_height(relative(1.5))
            .text_color(colors.muted)
            .child(div().min_w_0().child(TrackedText::new(self.role, -0.01).truncate()))
            .child(div().flex_none().tw_tabular_nums().child(TrackedText::new(time, -0.01)));

        let heading: SharedString = match &self.organization {
            Some(organization) if !organization.is_empty() => format!("{} @ {organization}", self.name).into(),
            _ => self.name.clone(),
        };
        let avatar = match &self.avatar_url {
            Some(url) => photo::square_photo(key(&id, "photo"), url.clone(), window, cx),
            None => portrait(&id, window, cx),
        };
        let person = div()
            .mt_3p5()
            .flex()
            .items_center()
            .gap_3p5()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size(px(AVATAR))
                    .rounded_full()
                    .bg(hex(0xffffff))
                    .children(avatar.map(|picture| img(picture).size(px(AVATAR)).rounded_full()))
                    // `ring-1`
                    .child(outline(
                        px(AVATAR / 2.),
                        1.,
                        0.,
                        if app_dark {
                            hexa(0xffffff, 0.15)
                        } else {
                            hexa(0x000000, 0.1)
                        },
                    )),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(18.))
                            .line_height(relative(1.375))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(colors.title)
                            .child(TrackedText::new(heading, -0.02).truncate()),
                    )
                    .child(
                        div()
                            .mt_1()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(div().flex_none().size_2().rounded_full().bg(if self.available {
                                hex(0x22ee3b)
                            } else {
                                hex(AMBER_400)
                            }))
                            .child(
                                div()
                                    .min_w_0()
                                    .text_size(px(12.))
                                    .line_height(relative(1.5))
                                    .text_color(colors.muted)
                                    .child(TrackedText::new(self.status_text, -0.01).truncate()),
                            ),
                    ),
            );

        let white = hex(0xffffff);
        let hire = Action {
            id: key(&id, "hire"),
            icon: hired.then_some(white),
            label: if hired { "Let's Talk".into() } else { self.hire_label },
            text: white,
            ground: hex(0x007aff),
            ground_hover: hex(0x0a84ff),
            ring: if self.hire_href.is_some() {
                Ring::Offset {
                    ring: hexa(0x3b82f6, 0.7),
                    gap: hex(0x050506),
                }
            } else {
                Ring::Plain(hexa(0xffffff, 0.6))
            },
            link: self.hire_href.is_some(),
            on_click: {
                let (state, href, on_hire) = (state.clone(), self.hire_href, self.on_hire);
                Rc::new(move |window, cx| {
                    if let Some(href) = &href {
                        cx.open_url(href);
                        return;
                    }
                    if let Some(on_hire) = &on_hire {
                        on_hire(window, cx);
                    }
                    let reset = after(HIRED, &state, window, cx, |state| state.hired = false);
                    state.update(cx, |state, cx| {
                        state.hired = true;
                        state.hired_reset = Some(reset);
                        cx.notify();
                    });
                })
            },
        };
        let copy = Action {
            id: key(&id, "copy"),
            icon: copied.then(|| hex(EMERALD_400)),
            label: if copied { "Copied".into() } else { self.copy_label },
            text: colors.button_text,
            ground: colors.button,
            ground_hover: colors.button_hover,
            ring: Ring::Plain(if app_dark {
                hexa(0xffffff, 0.5)
            } else {
                hexa(NEUTRAL_400, 0.7)
            }),
            link: false,
            on_click: {
                let (state, email, on_copy_email) = (state, self.email, self.on_copy_email);
                Rc::new(move |window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(email.to_string()));
                    let reset = after(COPIED, &state, window, cx, |state| state.copied = false);
                    state.update(cx, |state, cx| {
                        state.copied = true;
                        state.copied_reset = Some(reset);
                        cx.notify();
                    });
                    if let Some(on_copy_email) = &on_copy_email {
                        on_copy_email(&email, window, cx);
                    }
                })
            },
        };
        // `grid-cols-1 min-[300px]:grid-cols-2`
        let two_columns = window.viewport_size().width >= px(300.);
        let actions = div()
            .mt_4()
            .flex()
            .gap_2p5()
            .map(|actions| if two_columns { actions } else { actions.flex_col() })
            .child(action(hire, two_columns, window, cx))
            .child(action(copy, two_columns, window, cx));

        // `transition-colors duration-200`
        let ground = motion::transition_color(window, cx, key(&id, "ground"), colors.ground, Tween::tailwind(0.2));
        div()
            .id(id)
            .relative()
            .w_full()
            .max_w(px(356.))
            .mx_auto()
            .when(self.show_banner, |card| card.pb(px(36.)))
            .font_family(cx.theme().font_sans.clone())
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(hover.hover_listener())
            .children(banner)
            .child(
                div()
                    .relative()
                    .w_full()
                    .rounded(px(28.))
                    .p_5()
                    .bg(ground)
                    .shadow(vec![shadow(0., 14., 32., -16., hexa(0x000000, 0.42))])
                    .child(top)
                    .child(person)
                    .child(actions),
            )
    }
}

/// The ring of a focused button.
#[derive(Clone, Copy)]
enum Ring {
    /// `ring-2`
    Plain(Hsla),
    /// `ring-2 ring-offset-2`: the ring outside 2px of another color.
    Offset { ring: Hsla, gap: Hsla },
}

/// One of the card's two buttons.
struct Action {
    id: ElementId,
    /// The color of the check before the label, when there is one.
    icon: Option<Hsla>,
    label: SharedString,
    text: Hsla,
    ground: Hsla,
    ground_hover: Hsla,
    ring: Ring,
    /// Whether it is a link, which Space does not click.
    link: bool,
    on_click: HireHandler,
}

fn action(action: Action, two_columns: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let id = action.id;
    let mut pointer = Pointer::of(window, cx, &id);
    let focus = keyed_focus(window, cx, key(&id, "focus"), true);
    let focused = is_focus_visible(&focus, window, cx);
    let key_press = pressable::key_press(window, cx, &id, "key-press", &focus);
    pointer.pressed |= *key_press.read(cx);
    let scale = pointer.scale(window, cx, key(&id, "scale"), 1., 0.97, Spring::new(420., 28., 0.5));
    // `transition-colors`
    let ground = if pointer.hovered {
        action.ground_hover
    } else {
        action.ground
    };
    let ground = motion::transition_color(window, cx, key(&id, "ground"), ground, Tween::TAILWIND);
    let text = motion::transition_color(window, cx, key(&id, "text"), action.text, Tween::TAILWIND);

    let radius = px(21.);
    let ring = |layer: Div| match action.ring {
        Ring::Plain(color) => layer.child(outline(radius, 2., 0., color)),
        Ring::Offset { ring, gap } => layer
            .child(outline(radius, 2., 0., gap))
            .child(outline(radius, 2., 2., ring)),
    };
    let (link, on_click) = (action.link, action.on_click);
    let button = pointer.track(div().id(id).relative());
    pressable::track_key_press(button, &key_press, TAP_KEYS)
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .track_focus(&focus)
        .cursor_pointer()
        .h(px(42.))
        .map(|button| {
            if two_columns {
                button.flex_1().min_w_0()
            } else {
                button.w_full()
            }
        })
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6. * scale))
        .px_4()
        .text_size(px(13.5 * scale))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(text)
        .on_click(move |event, window, cx| {
            if !link || clicked_by(event, KeyboardButton::Enter) {
                on_click(window, cx);
            }
        })
        .child(pressable::scaled(scale).rounded_full().bg(ground).when(focused, ring))
        .children(
            action
                .icon
                .map(|color| Icon::new(IconName::Check).size(px(14. * scale)).color(color)),
        )
        .child(
            div()
                .relative()
                .flex_none()
                .child(TrackedText::new(action.label, -0.01)),
        )
        .into_any_element()
}

/// The drawn portrait in its circle, at the pixels of the window's scale.
fn portrait(id: &ElementId, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    let side = (AVATAR * window.scale_factor()).round() as u32;
    let kept = window.use_keyed_state(key(id, "portrait"), cx, |_, _| (0, None));
    if kept.read(cx).0 != side {
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" viewBox="0 0 96 96"><clipPath id="circle"><circle cx="48" cy="48" r="48"/></clipPath>{PORTRAIT}</svg>"##
        );
        let picture = svg_image(&svg, cx);
        kept.update(cx, |kept, _| *kept = (side, picture));
    }
    kept.read(cx).1.clone()
}

/// EasyUI's timers: changes the card's state once `delay` has passed, unless the task is dropped before.
fn after(
    delay: Duration,
    state: &Entity<CardState>,
    window: &mut Window,
    cx: &mut App,
    change: fn(&mut CardState),
) -> Task<()> {
    let state = state.downgrade();
    window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        state
            .update(cx, |state, cx| {
                change(state);
                cx.notify();
            })
            .ok();
    })
}

/// Shows `time` when it changed, and starts or stops the clock.
fn keep_time(state: &Entity<CardState>, time: &SharedString, live: bool, window: &mut Window, cx: &mut App) {
    let weak = state.downgrade();
    let start = live && state.read(cx).clock.is_none();
    let clock = start.then(|| window.spawn(cx, async move |cx| run_clock(weak, cx).await));
    state.update(cx, |state, _| {
        if state.given != *time {
            state.given = time.clone();
            state.shown = time.clone();
        }
        if start {
            state.shown = local_time();
            state.clock = clock;
        } else if !live {
            state.clock = None;
        }
    });
}

async fn run_clock(state: WeakEntity<CardState>, cx: &mut AsyncWindowContext) {
    loop {
        cx.background_executor().timer(CLOCK).await;
        let shown = state.update(cx, |state, cx| {
            let time = local_time();
            if state.shown != time {
                state.shown = time;
                cx.notify();
            }
        });
        if shown.is_err() {
            return;
        }
    }
}

fn local_time() -> SharedString {
    let (hours, minutes) = local_clock();
    format_time(hours, minutes).into()
}

/// EasyUI's `formatLocalTime`.
fn format_time(hours: u32, minutes: u32) -> String {
    let period = if hours >= 12 { "pm" } else { "am" };
    let hour = match hours % 12 {
        0 => 12,
        hour => hour,
    };
    format!("{hour}:{minutes:02}{period}")
}

/// The hour (0 to 23) and the minute of the computer's local time.
#[cfg(all(unix, target_pointer_width = "64"))]
fn local_clock() -> (u32, u32) {
    use std::ffi::{c_char, c_int, c_long};

    #[repr(C)]
    struct Tm {
        tm_sec: c_int,
        tm_min: c_int,
        tm_hour: c_int,
        tm_mday: c_int,
        tm_mon: c_int,
        tm_year: c_int,
        tm_wday: c_int,
        tm_yday: c_int,
        tm_isdst: c_int,
        tm_gmtoff: c_long,
        tm_zone: *const c_char,
    }
    unsafe extern "C" {
        fn localtime_r(time: *const i64, result: *mut Tm) -> *mut Tm;
    }

    let now = unix_seconds();
    let mut tm = std::mem::MaybeUninit::<Tm>::zeroed();
    // SAFETY: `localtime_r` reads one `time_t` (64 bits on 64-bit Unix) and writes one `struct tm`, whose layout this
    // `Tm` repeats; it keeps no pointer to either.
    let filled = unsafe { !localtime_r(&now, tm.as_mut_ptr()).is_null() };
    if !filled {
        return utc_clock(now);
    }
    // SAFETY: `localtime_r` filled it, and it started zeroed.
    let tm = unsafe { tm.assume_init() };
    (tm.tm_hour as u32, tm.tm_min as u32)
}

#[cfg(not(all(unix, target_pointer_width = "64")))]
fn local_clock() -> (u32, u32) {
    utc_clock(unix_seconds())
}

fn utc_clock(seconds: i64) -> (u32, u32) {
    let minutes = seconds.div_euclid(60).rem_euclid(24 * 60) as u32;
    (minutes / 60, minutes % 60)
}

fn unix_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_as_on_a_twelve_hour_clock() {
        let cases = [
            ((0, 5), "12:05am"),
            ((9, 41), "9:41am"),
            ((12, 0), "12:00pm"),
            ((21, 41), "9:41pm"),
        ];
        for ((hours, minutes), text) in cases {
            assert_eq!(format_time(hours, minutes), text);
        }
        assert_eq!(utc_clock(86_400 + 3 * 3600 + 7 * 60 + 9), (3, 7));
        let (hours, minutes) = local_clock();
        assert!(hours < 24 && minutes < 60);
    }
    #[gpui::test]
    fn the_second_button_copies_the_email(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;

        use gpui::{Modifiers, point};

        let seen: Rc<RefCell<Vec<String>>> = Rc::default();
        let (_, cx) = cx.add_window_view({
            let seen = seen.clone();
            move |_, _| crate::focus::Holder {
                draw: Rc::new(move || {
                    let (hired, copied) = (seen.clone(), seen.clone());
                    let card = DeveloperCard::new("card")
                        .email("hi@easyui.site")
                        .on_hire(move |_, _| hired.borrow_mut().push("hired".into()))
                        .on_copy_email(move |email, _, _| copied.borrow_mut().push(email.to_string()));
                    div().w(px(356.)).child(card).into_any_element()
                }),
                keys: Default::default(),
            }
        });
        cx.run_until_parked();
        cx.simulate_click(point(px(96.), px(148.)), Modifiers::default());
        assert_eq!(cx.read_from_clipboard(), None);
        cx.simulate_click(point(px(260.), px(148.)), Modifiers::default());
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("hi@easyui.site"));
        assert_eq!(*seen.borrow(), ["hired", "hi@easyui.site"]);
    }
}
