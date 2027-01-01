// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Dynamic Island (<https://easyui.site/components/dynamic-island>).
//!
//! ## Differences from EasyUI
//!
//! - The island's `layout` motion (framer-motion moves the size with `scale`, so the contents stretch and shrink too)
//!   moves the island's width and height themselves with a spring (the contents do not stretch or shrink). The contents
//!   are placed at the center of the island, and what is outside the island is cut off. GPUI cuts to the rectangle of
//!   the island's outline, so in the middle of the motion the contents that run over are also drawn over the border
//!   line and the rounded corners.
//! - The contents come and go without the `scale` (0.95, 0.98), with opacity alone. The contents that leave
//!   (`mode="popLayout"`) are laid over the center of the island. The buttons have no `active:scale-95` either.
//! - The avatar's `layoutId` is done by measuring the avatar's place in the contents (from their top left corner) every
//!   frame, and moving an avatar drawn over the island there with a spring. While the size of the island is moving too,
//!   the avatar goes to that place as measured from the island's top left corner. The person icon inside is drawn at
//!   half the avatar's size (in framer-motion it stretches and shrinks with the avatar).
//! - The image of `avatar` takes GPUI's [`ImageSource`]. `children`, `profileContent` and `shareContent` (ReactNode)
//!   take elements.
//! - Instead of links (`<a href>`), the `href` of the link that was pressed is passed to
//!   [`DynamicIsland::on_navigate`]. `socials` has no object form, and takes a list of [`DynamicIslandSocialItem`].
//! - The GitHub, X, LinkedIn and Instagram icons (SVGs inside the component) are drawn from the same SVGs as images,
//!   and change to the hover color with images in the two colors laid over each other.
//! - There is no tooltip of `title`, no `backdrop-blur-md`, `aria-*` or `useReducedMotion`, and `className` and
//!   `idPrefix` are not offered. `sm:` (640px) goes by the width of the window.
//! - The following options are not in EasyUI. With none of them given, the island stays as EasyUI's.
//!   [`DynamicIsland::avatar_content`] is any content in the avatar's circle, [`DynamicIsland::expanded_content`] takes
//!   the place of the greeting and the buttons, [`DynamicIslandState::List`] is a list the island turns into
//!   ([`DynamicIsland::list_content`], [`DynamicIsland::list_title`]), and [`DynamicIsland::expand_on_hover`] opens the
//!   island under the pointer and closes it once the pointer has left. With `expand_on_hover`, a press outside the
//!   expanded island does not collapse it: opened by the pointer, it closes by itself, and opened by a press, it stays
//!   until it is closed. The avatar then stays between the collapsed island, the expanded one and a list with a
//!   title, and does not fade in with what is shown.
//!   [`DynamicIsland::opaque`] makes the ground opaque: EasyUI blurs what is behind its translucent ground
//!   (`backdrop-blur-md`), and without the blur, text behind the island shows through it.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, DispatchPhase, ElementId, Entity, FontWeight, HitboxBehavior,
    Hsla, Image, ImageFormat, ImageSource, IntoElement, MouseDownEvent, MouseExitEvent, MouseMoveEvent, ParentElement,
    Pixels, RenderOnce, SharedString, Size, Styled, Task, Window, canvas, div, img, prelude::*, px, rgb, white,
};

use crate::focus::{self, focus_ring, keyed_focus};
use crate::icon::{Icon, IconName};
use crate::layout::{Slots, animate_bounds, slot_probe, use_slots};
use crate::motion::{self, Easing, Spring, Tween};
use crate::nav_layout::{key, key_n, on_window_key};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::{
    BREAKPOINT_SM, EMERALD_400, EMERALD_500, EMERALD_600, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400,
    NEUTRAL_500, NEUTRAL_600, NEUTRAL_700, NEUTRAL_800, NEUTRAL_900, NEUTRAL_950,
};
use crate::text::TrackedText;
use crate::theme::ActiveTheme;
use crate::truncate::TruncatedText;
use {crate::photo, crate::pointer::Hover};

/// Tailwind's `tracking-tight`: -0.025em.
const TIGHT: f32 = -0.025;

const SPRING: Spring = Spring::new(400., 30., 0.8);
const CONTENT: Tween = Tween::new(0.2, Easing::CubicBezier(0.22, 1., 0.36, 1.));

/// The radius of the island one row high (44px and its border): what the list keeps, so that the corners do not change
/// while the island turns into the list and back.
const ROW_RADIUS: f32 = 23.;

/// The size of the contents and the avatar's place, from the last frame they were measured.
#[derive(Clone, Copy, Default)]
struct LastLayout {
    size: Option<Size<Pixels>>,
    avatar: Option<Bounds<Pixels>>,
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

/// What a [`DynamicIsland`] shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DynamicIslandState {
    /// The avatar and a button to expand.
    #[default]
    Collapsed,
    /// The avatar, the greeting and the actions.
    Expanded,
    /// The profile card.
    Profile,
    /// The social links.
    Share,
    /// The list of [`DynamicIsland::list_content`] (not in EasyUI). Nothing in the island itself leads to it: the
    /// parent keeps the state and shows it, from a button of [`DynamicIsland::expanded_content`] for example. A press
    /// outside the island and Esc go back to [`DynamicIslandState::Expanded`].
    List,
}

impl DynamicIslandState {
    const ALL: [Self; 5] = [Self::Collapsed, Self::Expanded, Self::Profile, Self::Share, Self::List];

    fn index(self) -> usize {
        Self::ALL.iter().position(|state| *state == self).unwrap_or(0)
    }

    /// Whether the avatar, if this state has it, stays from here to another such state with `expand_on_hover`.
    fn keeps_avatar(self) -> bool {
        matches!(self, Self::Collapsed | Self::Expanded | Self::List)
    }
}

/// The site a [`DynamicIslandSocialItem`] links to, which picks its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DynamicIslandSocialPlatform {
    /// GitHub.
    Github,
    /// X (Twitter).
    X,
    /// LinkedIn.
    Linkedin,
    /// Instagram.
    Instagram,
    /// An email address.
    Email,
    /// A website.
    Website,
    /// Any other link.
    Custom,
}

impl DynamicIslandSocialPlatform {
    fn label(self) -> &'static str {
        match self {
            Self::Github => "GitHub",
            Self::X => "X",
            Self::Linkedin => "LinkedIn",
            Self::Instagram => "Instagram",
            Self::Email => "Email",
            Self::Website => "Website",
            Self::Custom => "Link",
        }
    }

    /// The brand icons EasyUI draws itself, as SVG with `{color}` for the color.
    fn svg(self) -> Option<&'static str> {
        match self {
            Self::Github => Some(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="{color}"><path fill-rule="evenodd" clip-rule="evenodd" d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z"/></svg>"#,
            ),
            Self::X => Some(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="{color}"><path d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z"/></svg>"#,
            ),
            Self::Linkedin => Some(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="{color}"><path d="M19 3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14m-.5 15.5v-5.3a3.26 3.26 0 0 0-3.26-3.26c-.85 0-1.84.52-2.28 1.3v-1.11h-2.79v8.37h2.79v-4.93c0-.77.62-1.4 1.39-1.4a1.4 1.4 0 0 1 1.4 1.4v4.93h2.75M6.88 8.56a1.68 1.68 0 0 0 1.68-1.68c0-.93-.75-1.69-1.68-1.69a1.69 1.69 0 0 0-1.69 1.69c0 .93.76 1.68 1.69 1.68m1.39 9.94v-8.37H5.5v8.37h2.77z"/></svg>"#,
            ),
            Self::Instagram => Some(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="20" x="2" y="2" rx="5" ry="5"/><path d="M16 11.37A4 4 0 1 1 12.63 8 4 4 0 0 1 16 11.37z"/><line x1="17.5" x2="17.51" y1="6.5" y2="6.5"/></svg>"#,
            ),
            _ => None,
        }
    }
}

/// The brand icon `svg` in `color`, as an image.
fn brand_image(svg: &str, color: Hsla) -> Arc<Image> {
    let color = gpui::Rgba::from(color);
    let hex = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
    let svg = svg.replace(
        "{color}",
        &format!("#{:02x}{:02x}{:02x}", hex(color.r), hex(color.g), hex(color.b)),
    );
    Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
}

/// A link of the share row of a [`DynamicIsland`].
#[derive(Clone)]
pub struct DynamicIslandSocialItem {
    platform: DynamicIslandSocialPlatform,
    href: SharedString,
    label: SharedString,
    icon: Option<IconName>,
}

impl DynamicIslandSocialItem {
    /// A link to `href` on `platform`. An email address without `mailto:` gets it.
    pub fn new(platform: DynamicIslandSocialPlatform, href: impl Into<SharedString>) -> Self {
        let href: SharedString = href.into();
        let href = if platform == DynamicIslandSocialPlatform::Email && !href.starts_with("mailto:") {
            format!("mailto:{href}").into()
        } else {
            href
        };
        Self {
            platform,
            href,
            label: platform.label().into(),
            icon: None,
        }
    }

    /// The name of the link (the platform's by default).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// An icon in place of the platform's.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Where the link leads.
    pub fn href(&self) -> &SharedString {
        &self.href
    }
}

/// A label and value shown as a badge on the profile card.
#[derive(Clone)]
pub struct DynamicIslandMetadataItem {
    label: SharedString,
    value: SharedString,
}

impl DynamicIslandMetadataItem {
    /// A badge reading `label: value`.
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

fn default_socials() -> Vec<DynamicIslandSocialItem> {
    use DynamicIslandSocialPlatform::*;
    vec![
        DynamicIslandSocialItem::new(Github, "https://github.com").label("GitHub"),
        DynamicIslandSocialItem::new(X, "https://x.com").label("X (Twitter)"),
        DynamicIslandSocialItem::new(Linkedin, "https://linkedin.com").label("LinkedIn"),
        DynamicIslandSocialItem::new(Instagram, "https://instagram.com").label("Instagram"),
        DynamicIslandSocialItem::new(Email, "mailto:contact@example.com").label("Email"),
    ]
}

type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App) + 'static>;
type SetState = Rc<dyn Fn(DynamicIslandState, &mut Window, &mut App) + 'static>;
type Action = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// A pill that grows into a greeting, a profile card and a row of links, like the iPhone's Dynamic Island.
///
/// ```no_run
/// use egpui::{DynamicIsland, DynamicIslandMetadataItem};
/// # fn view() -> impl gpui::IntoElement {
/// DynamicIsland::new("island")
///     .name("Ada Lovelace")
///     .role("Engineer")
///     .metadata([DynamicIslandMetadataItem::new("Location", "London")])
/// # }
/// ```
#[derive(IntoElement)]
pub struct DynamicIsland {
    id: ElementId,
    avatar: Option<ImageSource>,
    name: Option<SharedString>,
    role: Option<SharedString>,
    description: Option<SharedString>,
    greeting: Option<SharedString>,
    status_text: Option<SharedString>,
    metadata: Vec<DynamicIslandMetadataItem>,
    socials: Option<Vec<DynamicIslandSocialItem>>,
    default_state: DynamicIslandState,
    state: Option<DynamicIslandState>,
    on_state_change: Option<Handler<DynamicIslandState>>,
    on_navigate: Option<Handler<SharedString>>,
    profile_content: Option<AnyElement>,
    share_content: Option<AnyElement>,
    children: Option<AnyElement>,
    avatar_content: Option<AnyElement>,
    expanded_content: Option<AnyElement>,
    list_title: Option<AnyElement>,
    list_content: Option<(Pixels, AnyElement)>,
    close_delay: Option<Duration>,
    opaque: bool,
}

impl DynamicIsland {
    /// EasyUI's island with its default profile. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            avatar: None,
            name: Some("Suraj Maurya".into()),
            role: Some("Frontend Developer".into()),
            description: Some("Building thoughtful interfaces with React, Next.js, and Framer Motion.".into()),
            greeting: None,
            status_text: Some("Available for work".into()),
            metadata: Vec::new(),
            socials: None,
            default_state: DynamicIslandState::Collapsed,
            state: None,
            on_state_change: None,
            on_navigate: None,
            profile_content: None,
            share_content: None,
            children: None,
            avatar_content: None,
            expanded_content: None,
            list_title: None,
            list_content: None,
            close_delay: None,
            opaque: false,
        }
    }

    /// The picture in the avatar (a person icon by default).
    pub fn avatar(mut self, avatar: impl Into<ImageSource>) -> Self {
        self.avatar = Some(avatar.into());
        self
    }

    /// The name on the profile card and in the greeting.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The role under the name.
    pub fn role(mut self, role: impl Into<SharedString>) -> Self {
        self.role = Some(role.into());
        self
    }

    /// The text of the profile card.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The greeting when expanded ("Hello, I'm <name>" by default).
    pub fn greeting(mut self, greeting: impl Into<SharedString>) -> Self {
        self.greeting = Some(greeting.into());
        self
    }

    /// The status in the green badge by the name.
    pub fn status_text(mut self, status: impl Into<SharedString>) -> Self {
        self.status_text = Some(status.into());
        self
    }

    /// The badges of the profile card.
    pub fn metadata(mut self, metadata: impl IntoIterator<Item = DynamicIslandMetadataItem>) -> Self {
        self.metadata = metadata.into_iter().collect();
        self
    }

    /// The links of the share row.
    pub fn socials(mut self, socials: impl IntoIterator<Item = DynamicIslandSocialItem>) -> Self {
        self.socials = Some(socials.into_iter().collect());
        self
    }

    /// What the island shows at first, when the parent does not keep it.
    pub fn default_state(mut self, state: DynamicIslandState) -> Self {
        self.default_state = state;
        self
    }

    /// What the island shows, when the parent keeps it.
    pub fn state(mut self, state: DynamicIslandState) -> Self {
        self.state = Some(state);
        self
    }

    /// Runs `handler` with what the island is to show.
    pub fn on_state_change(mut self, handler: impl Fn(&DynamicIslandState, &mut Window, &mut App) + 'static) -> Self {
        self.on_state_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the `href` of the link that was clicked.
    pub fn on_navigate(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_navigate = Some(Rc::new(handler));
        self
    }

    /// A profile card in place of EasyUI's.
    pub fn profile_content(mut self, content: impl IntoElement) -> Self {
        self.profile_content = Some(content.into_any_element());
        self
    }

    /// A share row in place of EasyUI's.
    pub fn share_content(mut self, content: impl IntoElement) -> Self {
        self.share_content = Some(content.into_any_element());
        self
    }

    /// More content of the expanded island, between the greeting and the actions.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children = Some(child.into_any_element());
        self
    }

    /// Any content in the avatar, in place of the picture and the person icon (not in EasyUI). It lies over the
    /// avatar's circle, centered, in a box as large as the avatar (28px, and 48px on the profile card), and is not cut
    /// to the circle: a dot can stand over its edge.
    pub fn avatar_content(mut self, content: impl IntoElement) -> Self {
        self.avatar_content = Some(content.into_any_element());
        self
    }

    /// Everything beside the avatar in the expanded island, in place of the greeting, [`DynamicIsland::child`] and the
    /// buttons, the one that collapses the island among them (not in EasyUI). Its buttons change what the island shows
    /// through the state the parent keeps ([`DynamicIsland::state`]).
    pub fn expanded_content(mut self, content: impl IntoElement) -> Self {
        self.expanded_content = Some(content.into_any_element());
        self
    }

    /// What the island shows in [`DynamicIslandState::List`], and how wide the island is then, its border included (not
    /// in EasyUI). It is as high as `content`, which gets the width inside the border and a padding of 6px. The island
    /// is never wider than the window less 32px.
    ///
    /// Give it whatever the state is: the list is still drawn while it fades out.
    pub fn list_content(mut self, width: impl Into<Pixels>, content: impl IntoElement) -> Self {
        self.list_content = Some((width.into(), content.into_any_element()));
        self
    }

    /// A row over [`DynamicIsland::list_content`]: the avatar, `title` and a button back to
    /// [`DynamicIslandState::Expanded`], with a line under them (not in EasyUI). Without it, the list has no avatar.
    pub fn list_title(mut self, title: impl IntoElement) -> Self {
        self.list_title = Some(title.into_any_element());
        self
    }

    /// Expands the collapsed island when the pointer comes over it, and collapses it `close_delay` after the pointer
    /// has left (not in EasyUI). What a press opened stays without the pointer: the other states, and the expanded
    /// island when its button or its parent opened it. A press outside the expanded island does not collapse it then, and
    /// the avatar stays as the island goes between collapsed, expanded and a list with a title, instead of fading in
    /// again.
    pub fn expand_on_hover(mut self, close_delay: Duration) -> Self {
        self.close_delay = Some(close_delay);
        self
    }

    /// Whether the island's ground is opaque, in the same color (not in EasyUI; `false` by default, a ground of 95%).
    /// For an island laid over text, which a translucent ground without EasyUI's blur lets through.
    pub fn opaque(mut self, opaque: bool) -> Self {
        self.opaque = opaque;
        self
    }

    fn has_avatar(&self, state: DynamicIslandState) -> bool {
        match state {
            DynamicIslandState::Share => false,
            DynamicIslandState::List => self.list_title.is_some(),
            _ => true,
        }
    }
}

struct Colors {
    dark: bool,
    button: Hsla,
    button_hover: Hsla,
    hover_bg: Hsla,
    strong: Hsla,
    divider: Hsla,
}

impl Colors {
    fn new(dark: bool) -> Self {
        Self {
            dark,
            button: hsla(if dark { NEUTRAL_400 } else { NEUTRAL_600 }),
            button_hover: if dark { white() } else { hsla(NEUTRAL_950) },
            hover_bg: if dark {
                white().alpha(0.1)
            } else {
                gpui::black().alpha(0.05)
            },
            strong: hsla(if dark { NEUTRAL_100 } else { NEUTRAL_900 }),
            divider: hsla(if dark { NEUTRAL_800 } else { NEUTRAL_200 }),
        }
    }
}

/// A 28px round icon button of the island: `icon` drawn by the color it is given.
fn round_button(
    id: ElementId,
    colors: &Colors,
    rest: Hsla,
    window: &mut Window,
    cx: &mut App,
    icon: impl FnOnce(Hsla, f32) -> AnyElement,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    round_control(id, colors, rest, false, window, cx, icon, on_click)
}

/// [`round_button`] as an `<a href>`: Enter follows it, Space does not.
fn round_link(
    id: ElementId,
    colors: &Colors,
    rest: Hsla,
    window: &mut Window,
    cx: &mut App,
    icon: impl FnOnce(Hsla, f32) -> AnyElement,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    round_control(id, colors, rest, true, window, cx, icon, on_click)
}

#[allow(clippy::too_many_arguments)]
fn round_control(
    id: ElementId,
    colors: &Colors,
    rest: Hsla,
    link: bool,
    window: &mut Window,
    cx: &mut App,
    icon: impl FnOnce(Hsla, f32) -> AnyElement,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let hover = Hover::colors(window, cx, ElementId::NamedChild(Arc::new(id.clone()), "hover".into()));
    let color = hover.mix(rest, colors.button_hover);
    let progress = hover.progress;
    // `focus-ring`: a 1px `--accent-ring` outline, 1px out.
    let focus = keyed_focus(
        window,
        cx,
        ElementId::NamedChild(Arc::new(id.clone()), "focus".into()),
        true,
    );
    let focus_visible = focus::is_focus_visible(&focus, window, cx);
    let accent_ring = cx.theme().accent_ring;
    div()
        .id(id)
        .track_focus(&focus)
        .relative()
        .size_7()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .bg(hover.mix(colors.hover_bg.alpha(0.), colors.hover_bg))
        .on_hover(hover.listener())
        .on_click(move |event, window, cx| {
            if !link || crate::focus::clicked_by(event, gpui::KeyboardButton::Enter) {
                on_click(window, cx);
            }
        })
        .child(icon(color, progress))
        .when(focus_visible, |button| button.child(focus_ring(px(9999.), accent_ring)))
}

fn icon(name: IconName, size: f32) -> impl FnOnce(Hsla, f32) -> AnyElement {
    move |color, _| Icon::new(name).size(px(size)).color(color).into_any_element()
}

struct IslandState {
    /// What the island shows, when its parent does not keep it.
    state: DynamicIslandState,
    /// What it showed when last drawn, whoever keeps it.
    shown: DynamicIslandState,
    /// Whether the pointer is over it (only with `expand_on_hover`, as what follows).
    hovered: bool,
    /// Whether the pointer coming over it opened it, so that the pointer leaving closes it.
    opened_by_hover: bool,
    closing: Option<Task<()>>,
    /// Whether it is still coming back from the list to the height of another state.
    leaving_list: bool,
}

/// Shows `next`, or asks the parent to when it keeps the state (`controlled`).
fn change_state(
    state: &Entity<IslandState>,
    controlled: bool,
    on_change: Option<&Handler<DynamicIslandState>>,
    next: DynamicIslandState,
    window: &mut Window,
    cx: &mut App,
) {
    if !controlled {
        state.update(cx, |state, cx| {
            state.state = next;
            cx.notify();
        });
    }
    if let Some(on_change) = on_change {
        on_change(&next, window, cx);
    }
}

/// `expand_on_hover`: the expanded island that the pointer opened collapses `delay` after the pointer has left it.
/// Called each time the island is drawn, showing `current`.
fn close_after_hover(
    state: &Entity<IslandState>,
    current: DynamicIslandState,
    delay: Duration,
    controlled: bool,
    on_change: Option<&Handler<DynamicIslandState>>,
    window: &mut Window,
    cx: &mut App,
) {
    let starts = state.update(cx, |state, _| {
        if current == DynamicIslandState::Collapsed && (state.shown != current || !state.hovered) {
            state.opened_by_hover = false;
        }
        let left = current == DynamicIslandState::Expanded && state.opened_by_hover && !state.hovered;
        if !left {
            state.closing = None;
        }
        left && state.closing.is_none()
    });
    if !starts {
        return;
    }
    // The task is kept in the state, so it holds the state weakly: it goes with the island.
    let (target, on_change) = (state.downgrade(), on_change.cloned());
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        cx.update(|window, cx| {
            if let Some(state) = target.upgrade() {
                let next = DynamicIslandState::Collapsed;
                change_state(&state, controlled, on_change.as_ref(), next, window, cx);
            }
        })
        .ok();
    });
    state.update(cx, |state, _| state.closing = Some(task));
}

/// The child of an element of the island's size that keeps [`IslandState::hovered`], and expands the collapsed island
/// when the pointer comes over it.
///
/// Not gpui's `on_hover`: when the pointer leaves the window, gpui goes on giving its last place in it, and
/// `on_hover` says that the pointer is over the element again as soon as the element is drawn. An island at the top of
/// the window would stay open.
fn hover_probe(state: &Entity<IslandState>, set_state: &SetState) -> impl IntoElement + use<> {
    let (state, set_state) = (state.clone(), set_state.clone());
    canvas(
        {
            let state = state.clone();
            move |bounds, window, cx| {
                // The island drew itself in from under a pointer that did not move.
                if state.read(cx).hovered && !bounds.contains(&window.mouse_position()) {
                    set_hovered(&state, false, cx);
                    window.request_animation_frame();
                }
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            }
        },
        move |_, hitbox, window, _| {
            let moved = state.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let (was_hovered, shown) = {
                    let state = moved.read(cx);
                    (state.hovered, state.shown)
                };
                // What is dragged over the island (a selection of text, a file) does not open it.
                let dragging = event.pressed_button.is_some() || cx.has_active_drag();
                let hovered = hitbox.is_hovered(window) && (was_hovered || !dragging);
                if hovered == was_hovered {
                    return;
                }
                set_hovered(&moved, hovered, cx);
                if hovered && shown == DynamicIslandState::Collapsed {
                    moved.update(cx, |state, _| state.opened_by_hover = true);
                    set_state(DynamicIslandState::Expanded, window, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && state.read(cx).hovered {
                    set_hovered(&state, false, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

fn set_hovered(state: &Entity<IslandState>, hovered: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.hovered = hovered;
        cx.notify();
    });
}

// Slots: the island, the contents of the states by their index, and the avatars' places in them after `AVATARS`.
const ISLAND: usize = usize::MAX;
const CONTENTS: usize = 0;
const AVATARS: usize = 10;

impl RenderOnce for DynamicIsland {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let colors = Rc::new(Colors::new(theme.is_dark()));
        let id = self.id.clone();
        let state = window.use_keyed_state(key(&id, "state"), cx, |_, _| IslandState {
            state: self.default_state,
            shown: self.state.unwrap_or(self.default_state),
            hovered: false,
            opened_by_hover: false,
            closing: None,
            leaving_list: false,
        });
        let controlled = self.state.is_some();
        let current = self.state.unwrap_or(state.read(cx).state);
        let set_state: SetState = {
            let (state, on_change) = (state.clone(), self.on_state_change.clone());
            Rc::new(move |next, window, cx| change_state(&state, controlled, on_change.as_ref(), next, window, cx))
        };
        if let Some(delay) = self.close_delay {
            let on_change = self.on_state_change.as_ref();
            close_after_hover(&state, current, delay, controlled, on_change, window, cx);
        }
        state.update(cx, |state, _| state.shown = current);
        let measured = use_slots(window, cx, key(&id, "bounds"));

        // Esc and a press outside collapse the island, and lead from the list back to the expanded island.
        let closed = if current == DynamicIslandState::List {
            DynamicIslandState::Expanded
        } else {
            DynamicIslandState::Collapsed
        };
        if current != DynamicIslandState::Collapsed {
            on_window_key(window, cx, key(&id, "keys"), {
                let set_state = set_state.clone();
                move |keystroke, window, cx| {
                    if keystroke.key == "escape" {
                        set_state(closed, window, cx);
                    }
                }
            });
        }
        // With `expand_on_hover`, the expanded island closes by itself or is held open by the press that opened it.
        let closes_outside = match current {
            DynamicIslandState::Collapsed => false,
            DynamicIslandState::Expanded => self.close_delay.is_none(),
            _ => true,
        };
        let outside = closes_outside.then(|| {
            let (measured, set_state) = (measured.clone(), set_state.clone());
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let (measured, set_state) = (measured.clone(), set_state.clone());
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        let inside = measured
                            .read(cx)
                            .get(ISLAND)
                            .is_some_and(|bounds| bounds.contains(&event.position));
                        if phase == DispatchPhase::Bubble && !inside {
                            set_state(closed, window, cx);
                        }
                    });
                },
            )
            .absolute()
            .size_0()
        });

        // `AnimatePresence mode="popLayout" initial={false}`: the state shown enters while the one before leaves.
        let mut entering = None;
        let mut leaving = Vec::new();
        let mut avatar_opacity = None;
        // How much is shown of the states the avatar stays between: 1 all the way from one to another.
        let mut avatar_shown = 0.;
        for island_state in DynamicIslandState::ALL {
            let shown = motion::animate(
                window,
                cx,
                key_n(&id, "content", island_state.index()),
                if island_state == current { 1. } else { 0. },
                CONTENT,
            );
            if island_state != current && shown <= 0. {
                continue;
            }
            let has_avatar = self.has_avatar(island_state);
            if has_avatar && island_state.keeps_avatar() {
                avatar_shown += shown;
            }
            let content = self.content(island_state, &colors, &set_state, &state, &measured, window, cx);
            let wrapper = div()
                .relative()
                .flex_none()
                .opacity(shown.clamp(0., 1.))
                .child(slot_probe(&measured, CONTENTS + island_state.index()))
                .child(content);
            if has_avatar && (island_state == current || avatar_opacity.is_none()) {
                avatar_opacity = Some((island_state, shown));
            }
            if island_state == current {
                entering = Some(wrapper);
            } else {
                // Laid over the island's center, out of its layout.
                let measured = measured.read(cx);
                let (island, content) = (
                    measured.get(ISLAND).map(|bounds| bounds.size),
                    measured.get(CONTENTS + island_state.index()).map(|bounds| bounds.size),
                );
                let (left, top) = island.zip(content).map_or((px(0.), px(0.)), |(island, content)| {
                    (
                        (island.width - content.width) / 2.,
                        (island.height - content.height) / 2.,
                    )
                });
                leaving.push(div().absolute().left(left).top(top).child(wrapper));
            }
        }

        // With `expand_on_hover`, the avatar stays while the pointer opens and closes the island and as it turns into the
        // list, where EasyUI's fades in with what is shown: each time the pointer comes over the island, it would blink.
        if self.close_delay.is_some()
            && let Some((owner, shown)) = &mut avatar_opacity
            && owner.keeps_avatar()
        {
            *shown = avatar_shown;
        }

        // The island takes the size of what it shows, with a spring. The first frame a state is shown, its contents
        // and its avatar are not measured yet: the last sizes are kept for that frame, so that the springs go on
        // (`motion::animate` keeps its state only while it is called every frame).
        let last = window.use_keyed_state(key(&id, "last"), cx, |_, _| LastLayout::default());
        let size = measured
            .read(cx)
            .get(CONTENTS + current.index())
            .map(|bounds| bounds.size)
            .or(last.read(cx).size);
        // `layoutId` moves the avatar from its box in the last layout to its box in the new one. The avatar of what is
        // shown goes to its place in its contents: the contents are centered in the island while the island springs,
        // and they start where the island's contents start once it has its size.
        let avatar_target = avatar_opacity
            .and_then(|(owner, _)| {
                let origin = if owner == current {
                    CONTENTS + owner.index()
                } else {
                    ISLAND
                };
                measured.read(cx).relative(AVATARS + owner.index(), origin)
            })
            .or(last.read(cx).avatar);
        last.update(cx, |last, _| {
            *last = LastLayout {
                size,
                avatar: avatar_target,
            }
        });
        let size = size.map(|size| {
            (
                motion::animate(window, cx, key(&id, "width"), f32::from(size.width) + 2., SPRING),
                motion::animate(window, cx, key(&id, "height"), f32::from(size.height) + 2., SPRING),
            )
        });
        // Coming back from the list, the island keeps the list's corners until it has the height of what it shows:
        // half the height it still has would round it to a large oval on the way.
        let target = measured.read(cx).get(CONTENTS + current.index());
        let leaving_list = state.update(cx, |state, _| {
            let arrived = size
                .zip(target)
                .is_some_and(|((_, height), target)| (height - f32::from(target.size.height) - 2.).abs() < 0.5);
            state.leaving_list = match current {
                DynamicIslandState::List => true,
                DynamicIslandState::Profile => false,
                _ => state.leaving_list && !arrived,
            };
            state.leaving_list
        });
        let radius = match (current, size) {
            (DynamicIslandState::Profile, _) => px(26.),
            (_, Some((_, height))) if leaving_list => px((height / 2.).min(ROW_RADIUS)),
            (_, Some((_, height))) => px(height / 2.),
            _ => px(9999.),
        };

        // The avatar glides to its place in what is shown (`layoutId`).
        let avatar = avatar_opacity.zip(avatar_target).map(|((_, opacity), target)| {
            let bounds = animate_bounds(window, cx, &key(&id, "avatar"), target, SPRING);
            let side = f32::from(bounds.size.width);
            let circle = div()
                .debug_selector(|| "dynamic-island-avatar".into())
                .absolute()
                .left(bounds.origin.x)
                .top(bounds.origin.y)
                .size(bounds.size.width)
                .opacity(opacity.clamp(0., 1.));
            let ground = |circle: gpui::Div| {
                circle
                    .rounded_full()
                    .border_1()
                    .border_color(if colors.dark {
                        white().alpha(0.15)
                    } else {
                        gpui::black().alpha(0.1)
                    })
                    .bg(hsla(if colors.dark { NEUTRAL_800 } else { NEUTRAL_200 }))
                    .tw_shadow_xs()
            };
            if let Some(content) = self.avatar_content.take() {
                // The content is laid over the circle, and not inside it: GPUI draws a border over the children.
                return circle.child(ground(div().absolute().inset_0())).child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(content),
                );
            }
            // `rounded-full overflow-hidden` with the photo: its middle square, drawn round.
            let photo = self.avatar.clone().map(|source| {
                photo::square_photo(key(&id, "avatar-photo"), source.clone(), window, cx)
                    .map_or(source, ImageSource::from)
            });
            let person = hsla(if colors.dark { NEUTRAL_300 } else { NEUTRAL_600 });
            ground(circle)
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .map(|avatar| match photo {
                    Some(photo) => avatar.child(img(photo).size_full().rounded_full()),
                    None => avatar.child(
                        Icon::new(IconName::User)
                            .size(px(side / 2.))
                            .stroke_width(1.8)
                            .color(person),
                    ),
                })
        });

        let ground = if self.opaque { 1. } else { 0.95 };
        let (bg, border, text) = if colors.dark {
            (hsla(0x141416).alpha(ground), white().alpha(0.12), hsla(0xf4f4f5))
        } else {
            (white().alpha(ground), gpui::black().alpha(0.08), hsla(0x0a0a0a))
        };
        let (shadow, ring) = if colors.dark {
            (
                crate::theme::shadow(0., 16., 40., -8., gpui::black().alpha(0.7)),
                white().alpha(0.06),
            )
        } else {
            (
                crate::theme::shadow(0., 12., 32., -6., gpui::black().alpha(0.12)),
                gpui::black().alpha(0.04),
            )
        };
        let hover = self.close_delay.map(|_| hover_probe(&state, &set_state));
        div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .relative()
                    .children(hover)
                    .child(
                        div()
                            .debug_selector(|| "dynamic-island".into())
                            .relative()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .when_some(size, |island, (width, height)| island.w(px(width)).h(px(height)))
                            .border_1()
                            .border_color(border)
                            .bg(bg)
                            .text_color(text)
                            .shadow(vec![shadow])
                            .rounded(radius)
                            .child(slot_probe(&measured, ISLAND))
                            .children(entering)
                            .children(leaving)
                            .children(avatar),
                    )
                    // The shadow's `0 0 0 1px`: a line outside the island, out of its clip, which leaves the
                    // translucent ground as it is.
                    .child(focus::outline(radius, 1., 0., ring)),
            )
            .children(outside)
    }
}

impl DynamicIsland {
    /// The content of `island_state`, with an empty place where the avatar is drawn over it.
    #[allow(clippy::too_many_arguments)]
    fn content(
        &mut self,
        island_state: DynamicIslandState,
        colors: &Colors,
        set_state: &SetState,
        state: &Entity<IslandState>,
        measured: &Entity<Slots>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id = self.id.clone();
        let sm = window.viewport_size().width >= BREAKPOINT_SM;
        let max_width = window.viewport_size().width - px(32.);
        let avatar_place = |side: f32| {
            div()
                .relative()
                .size(px(side))
                .flex_none()
                .child(slot_probe(measured, AVATARS + island_state.index()))
        };
        let go = |next: DynamicIslandState| {
            let set_state = set_state.clone();
            move |window: &mut Window, cx: &mut App| set_state(next, window, cx)
        };
        let name = |part: &str| key(&id, &format!("{part}-{}", island_state.index()));
        match island_state {
            DynamicIslandState::Collapsed => div()
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .py_1p5()
                .min_h(px(44.))
                .child(avatar_place(28.))
                .child(round_button(
                    name("expand"),
                    colors,
                    colors.button,
                    window,
                    cx,
                    icon(IconName::Plus, 16.),
                    {
                        // A press holds the island open without the pointer.
                        let (state, expand) = (state.clone(), go(DynamicIslandState::Expanded));
                        move |window, cx| {
                            state.update(cx, |state, _| state.opened_by_hover = false);
                            expand(window, cx);
                        }
                    },
                ))
                .into_any_element(),
            DynamicIslandState::Expanded => {
                let row = div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .px_3()
                    .py_1p5()
                    .min_h(px(44.))
                    .max_w(max_width)
                    .child(avatar_place(28.));
                if let Some(content) = self.expanded_content.take() {
                    return row
                        .child(div().flex().items_center().min_w_0().child(content))
                        .into_any_element();
                }
                let greeting = self.greeting.clone().unwrap_or_else(|| match &self.name {
                    Some(name) => format!("Hello, I'm {name}").into(),
                    None => "Welcome to EasyUI".into(),
                });
                row.child(
                    div().flex().items_center().min_w_0().pr_1().child(
                        div()
                            .map(|text| if sm { text.tw_text_sm() } else { text.tw_text_xs() })
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .max_w(px(if sm { 210. } else { 140. }))
                            .text_color(colors.strong)
                            // `tracking-tight`
                            .child(TrackedText::new(greeting, TIGHT).truncate()),
                    ),
                )
                .children(self.children.take())
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_1()
                        .child(round_button(
                            name("profile"),
                            colors,
                            colors.button,
                            window,
                            cx,
                            icon(IconName::User, 14.),
                            go(DynamicIslandState::Profile),
                        ))
                        .child(round_button(
                            name("share"),
                            colors,
                            colors.button,
                            window,
                            cx,
                            icon(IconName::ArrowUpRight, 14.),
                            go(DynamicIslandState::Share),
                        ))
                        .child(div().w_px().h(px(14.)).mx_0p5().bg(colors.divider))
                        .child(round_button(
                            name("collapse"),
                            colors,
                            hsla(if colors.dark { NEUTRAL_500 } else { NEUTRAL_400 }),
                            window,
                            cx,
                            icon(IconName::X, 14.),
                            go(DynamicIslandState::Collapsed),
                        )),
                )
                .into_any_element()
            }
            DynamicIslandState::Profile => {
                let content = match self.profile_content.take() {
                    Some(content) => vec![content],
                    None => self.profile(colors, set_state, avatar_place(48.).into_any_element(), window, cx),
                };
                div()
                    .w(px(380.).min(max_width))
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .children(content)
                    .into_any_element()
            }
            DynamicIslandState::Share => {
                let content = match self.share_content.take() {
                    Some(content) => vec![content],
                    None => self.share(colors, set_state, window, cx),
                };
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .px_2p5()
                    .py_1p5()
                    .min_h(px(44.))
                    .max_w(max_width)
                    .children(content)
                    .into_any_element()
            }
            DynamicIslandState::List => {
                let (width, content) = self.list_content.take().unzip();
                let title = self.list_title.take().map(|title| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .min_h_8()
                        .py_0p5()
                        .pl_1p5()
                        .child(avatar_place(28.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .tw_text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors.strong)
                                .child(title),
                        )
                        .child(round_button(
                            name("list-back"),
                            colors,
                            hsla(if colors.dark { NEUTRAL_500 } else { NEUTRAL_400 }),
                            window,
                            cx,
                            icon(IconName::X, 14.),
                            go(DynamicIslandState::Expanded),
                        ))
                });
                let titled = title.is_some();
                div()
                    .flex()
                    .flex_col()
                    .p_1p5()
                    // The width is the island's, with its border.
                    .when_some(width, |list, width| list.w(width.min(max_width) - px(2.)))
                    .children(title)
                    .children(content.map(|content| {
                        div()
                            .w_full()
                            .when(titled, |content| {
                                content
                                    .mt_1p5()
                                    .pt_1p5()
                                    .border_t_1()
                                    .border_color(colors.divider.alpha(0.8))
                            })
                            .child(content)
                    }))
                    .into_any_element()
            }
        }
    }

    /// EasyUI's profile card: the header, the description, the badges and the actions.
    fn profile(
        &self,
        colors: &Colors,
        set_state: &SetState,
        avatar_place: AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let dark = colors.dark;
        let id = &self.id;
        let go = |next: DynamicIslandState| {
            let set_state = set_state.clone();
            move |window: &mut Window, cx: &mut App| set_state(next, window, cx)
        };
        let status = self.status_text.clone().map(|status| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1()
                .px_1p5()
                .py_0p5()
                .rounded_full()
                .text_size(px(10.))
                .font_weight(FontWeight::MEDIUM)
                .bg(hsla(EMERALD_500).alpha(0.1))
                .text_color(hsla(if dark { EMERALD_400 } else { EMERALD_600 }))
                .border_1()
                .border_color(hsla(EMERALD_500).alpha(0.2))
                .child(status_dot())
                .child(div().truncate().max_w(px(90.)).child(TruncatedText::new(status)))
        });
        let header = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                div().flex().items_center().gap_3().min_w_0().child(avatar_place).child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .children(self.name.clone().map(|name| {
                                    div()
                                        .tw_text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors.strong)
                                        .truncate()
                                        // `tracking-tight`
                                        .child(TrackedText::new(name, TIGHT).truncate())
                                }))
                                .children(status),
                        )
                        .children(self.role.clone().map(|role| {
                            div()
                                .tw_text_xs()
                                .text_color(hsla(if dark { NEUTRAL_400 } else { NEUTRAL_500 }))
                                .truncate()
                                .mt_0p5()
                                .child(TruncatedText::new(role))
                        })),
                ),
            )
            .child(round_button(
                key(id, "profile-close"),
                colors,
                hsla(NEUTRAL_500),
                window,
                cx,
                icon(IconName::X, 16.),
                go(DynamicIslandState::Expanded),
            ));
        let description = self.description.clone().map(|description| {
            div()
                .tw_text_xs()
                .line_height(px(12. * 1.625))
                .text_color(hsla(if dark { NEUTRAL_300 } else { NEUTRAL_600 }))
                .child(description)
        });
        let metadata = (!self.metadata.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .gap_1p5()
                .pt_0p5()
                .children(self.metadata.iter().map(|item| {
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_2p5()
                        .py_1()
                        .rounded(theme.rounded_md())
                        .text_size(px(11.))
                        .bg(if dark {
                            hsla(NEUTRAL_800).alpha(0.8)
                        } else {
                            hsla(NEUTRAL_100)
                        })
                        .border_1()
                        .border_color(if dark {
                            hsla(NEUTRAL_700).alpha(0.6)
                        } else {
                            hsla(NEUTRAL_200)
                        })
                        .text_color(hsla(if dark { NEUTRAL_300 } else { NEUTRAL_700 }))
                        .child(
                            div()
                                .text_color(hsla(if dark { NEUTRAL_500 } else { NEUTRAL_400 }))
                                .child(format!("{}:", item.label)),
                        )
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors.strong)
                                .child(item.value.clone()),
                        )
                }))
        });
        let text_button = |name: &str, rest: Hsla, window: &mut Window, cx: &mut App, on_click: Action| {
            let button_id = key(id, name);
            let hover = Hover::colors(window, cx, key(&button_id, "hover"));
            let color = hover.mix(rest, colors.button_hover);
            // `focus-ring` on a `rounded` button.
            let focus = keyed_focus(window, cx, key(&button_id, "focus"), true);
            let focus_visible = focus::is_focus_visible(&focus, window, cx);
            (
                color,
                div()
                    .id(button_id)
                    .track_focus(&focus)
                    .relative()
                    .when(focus_visible, |button| {
                        button.child(focus_ring(theme.rounded(), theme.accent_ring))
                    })
                    .flex()
                    .items_center()
                    .tw_text_xs()
                    .py_1()
                    .px_1p5()
                    .rounded(theme.rounded())
                    .cursor_pointer()
                    .text_color(color)
                    .on_hover(hover.listener())
                    .on_click(move |_, window, cx| on_click(window, cx)),
            )
        };
        let (share_color, share) = text_button(
            "profile-share",
            hsla(if dark { NEUTRAL_300 } else { NEUTRAL_700 }),
            window,
            cx,
            Box::new(go(DynamicIslandState::Share)),
        );
        let (back_color, back) = text_button(
            "profile-back",
            hsla(if dark { NEUTRAL_400 } else { NEUTRAL_500 }),
            window,
            cx,
            Box::new(go(DynamicIslandState::Expanded)),
        );
        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .pt_1()
            .mt_0p5()
            .border_t_1()
            .border_color(hsla(if dark { NEUTRAL_800 } else { NEUTRAL_200 }).alpha(0.8))
            .child(
                share
                    .gap_1p5()
                    .font_weight(FontWeight::MEDIUM)
                    .child("Share Profile")
                    .child(Icon::new(IconName::ArrowUpRight).size(px(14.)).color(share_color)),
            )
            .child(
                back.gap_1()
                    .child(Icon::new(IconName::ArrowLeft).size(px(12.)).color(back_color))
                    .child("Back"),
            );
        let mut parts = vec![header.into_any_element()];
        parts.extend(description.map(IntoElement::into_any_element));
        parts.extend(metadata.map(IntoElement::into_any_element));
        parts.push(footer.into_any_element());
        parts
    }

    /// EasyUI's share row: back, a line, and the links.
    fn share(&self, colors: &Colors, set_state: &SetState, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let id = &self.id;
        let back = {
            let set_state = set_state.clone();
            round_button(
                key(id, "share-back"),
                colors,
                hsla(NEUTRAL_500),
                window,
                cx,
                icon(IconName::ArrowLeft, 14.),
                move |window, cx| set_state(DynamicIslandState::Expanded, window, cx),
            )
        };
        let socials = self.socials.clone().unwrap_or_else(default_socials);
        let mut links = div().flex().items_center().gap_1().py_0p5();
        if socials.is_empty() {
            links = links.child(
                div()
                    .tw_text_xs()
                    .text_color(hsla(NEUTRAL_500))
                    .px_2()
                    .child("No links configured"),
            );
        }
        for (index, item) in socials.into_iter().enumerate() {
            let on_navigate = self.on_navigate.clone();
            let href = item.href.clone();
            let size = if item.platform == DynamicIslandSocialPlatform::X {
                14.
            } else {
                16.
            };
            let (rest, hover) = (colors.button, colors.button_hover);
            let draw = move |color: Hsla, progress: f32| -> AnyElement {
                if let Some(icon) = item.icon {
                    return Icon::new(icon).size(px(16.)).color(color).into_any_element();
                }
                match item.platform.svg() {
                    // Two images, one of each color, for `transition-all` between them.
                    Some(svg) => div()
                        .relative()
                        .size(px(size))
                        .child(img(brand_image(svg, rest)).absolute().inset_0().opacity(1. - progress))
                        .child(img(brand_image(svg, hover)).absolute().inset_0().opacity(progress))
                        .into_any_element(),
                    None => Icon::new(match item.platform {
                        DynamicIslandSocialPlatform::Email => IconName::Mail,
                        DynamicIslandSocialPlatform::Website => IconName::Globe,
                        _ => IconName::ExternalLink,
                    })
                    .size(px(16.))
                    .color(color)
                    .into_any_element(),
                }
            };
            links = links.child(round_link(
                key_n(id, "social", index),
                colors,
                colors.button,
                window,
                cx,
                draw,
                move |window, cx| {
                    if let Some(on_navigate) = &on_navigate {
                        on_navigate(&href, window, cx);
                    }
                },
            ));
        }
        vec![
            back.into_any_element(),
            div()
                .w_px()
                .h(px(14.))
                .mx_1()
                .flex_none()
                .bg(colors.divider)
                .into_any_element(),
            links.into_any_element(),
        ]
    }
}

/// Tailwind's `animate-pulse`: the opacity at `delta` of its 2s loop, down to 0.5 half way with
/// `cubic-bezier(0.4, 0, 0.6, 1)` each way.
fn pulse(delta: f32) -> f32 {
    let easing = Easing::CubicBezier(0.4, 0., 0.6, 1.);
    if delta < 0.5 {
        1. - 0.5 * easing.apply(delta * 2.)
    } else {
        0.5 + 0.5 * easing.apply((delta - 0.5) * 2.)
    }
}

fn status_dot() -> impl IntoElement {
    div().size_1p5().rounded_full().bg(hsla(EMERALD_500)).with_animation(
        "pulse",
        Animation::new(Duration::from_secs(2)).repeat(),
        |dot, delta| dot.opacity(pulse(delta)),
    )
}

#[cfg(test)]
mod window_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_dims_to_half_and_back() {
        assert_eq!(pulse(0.), 1.);
        assert!((pulse(0.5) - 0.5).abs() < 1e-4);
        assert!((pulse(0.999) - 1.).abs() < 1e-2);
        assert!(pulse(0.25) > 0.5 && pulse(0.25) < 1.);
    }
}
