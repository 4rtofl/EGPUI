// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Profile Card (<https://easyui.site/components/profile-card>).
//!
//! ## Differences from EasyUI
//!
//! - The painted cover (layered radial gradients in pill and ellipse shapes, two of them turned) is a `canvas`
//!   drawing of the same shapes, each gradient painted as rings of its colors. The "lower darkness" layer is drawn
//!   opaque instead of at 90% opacity: the faint edge of the lower blue region that shows through it in EasyUI is not
//!   drawn, as rings laid over each other cannot leave a tenth of what is under them.
//! - The Follow button's `whileTap` and `hover:scale-[1.025]` grow and shrink its drawn ground and text about its
//!   center, as a `scale` would; `hover:brightness-[1.02]` lightens its color by 2%.
//! - The X logo, the verified badge, the link glyph and the avatar mark are drawn on `canvas`es from their SVG
//!   paths; their round line ends are drawn as discs.
//! - The sizes are those of `sm:` and up (a window at least 640px wide), where the gallery runs.

use std::rc::Rc;

use gpui::{
    App, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, KeyUpEvent, KeyboardButton, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, canvas, div, prelude::*, px, relative,
};

use crate::card_canvas::{
    self, P2, Radial, cubic, ellipse, fill, fill_even_odd, flag, hex, hexa, key, place, rounded_rect, stroke_round,
    turned_rounded_rect,
};
use crate::focus::{is_focus_visible, keyed_focus, outline};
use crate::motion::{self, Easing, Spring, Tween};
use crate::text::TrackedText;
use crate::theme::shadow;

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A dark social profile card: a painted blue cover with a Follow button, then the avatar, the name with a verified
/// badge, the handle, a bio, follower and post counts, and a link to a website.
///
/// ```no_run
/// use egpui::ProfileCard;
/// # fn view() -> impl gpui::IntoElement {
/// ProfileCard::new("profile")
///     .name("Suraj")
///     .on_action(|_, _| println!("followed"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct ProfileCard {
    id: ElementId,
    name: SharedString,
    username: SharedString,
    description: SharedString,
    followers: SharedString,
    posts: SharedString,
    website: SharedString,
    action_label: SharedString,
    on_action: Option<ActionHandler>,
}

impl ProfileCard {
    /// EasyUI's own profile, as its props default to. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: "Suraj".into(),
            username: "@surajmaurya_m".into(),
            description: "Building EasyUI. Engineer.".into(),
            followers: "200K".into(),
            posts: "72".into(),
            website: "easyui.site".into(),
            action_label: "Follow".into(),
            on_action: None,
        }
    }

    /// The name at the top of the details (`name`).
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// The handle under the name (`username`).
    pub fn username(mut self, username: impl Into<SharedString>) -> Self {
        self.username = username.into();
        self
    }

    /// The bio under the handle (`description`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// The follower count, already formatted (`followers`).
    pub fn followers(mut self, followers: impl Into<SharedString>) -> Self {
        self.followers = followers.into();
        self
    }

    /// The post count, already formatted (`posts`).
    pub fn posts(mut self, posts: impl Into<SharedString>) -> Self {
        self.posts = posts.into();
        self
    }

    /// The website's domain: the link opens `https://` and it (`website`).
    pub fn website(mut self, website: impl Into<SharedString>) -> Self {
        self.website = website.into();
        self
    }

    /// The label of the button on the cover (`actionLabel`).
    pub fn action_label(mut self, label: impl Into<SharedString>) -> Self {
        self.action_label = label.into();
        self
    }

    /// Runs `handler` when the button on the cover is clicked (`onAction`).
    pub fn on_action(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

const RADIUS: f32 = 30.;
const COVER_H: f32 = 260.;
/// Tailwind's `ease-out`.
const EASE_OUT: Easing = Easing::CubicBezier(0., 0., 0.2, 1.);

impl RenderOnce for ProfileCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let (follow_hovered, follow_hover) = flag(window, cx, key(&id, "follow-hover"));
        let (follow_pressed, follow_press) = flag(window, cx, key(&id, "follow-press"));
        let (x_hovered, x_hover) = flag(window, cx, key(&id, "x-hover"));
        let (avatar_hovered, avatar_hover) = flag(window, cx, key(&id, "avatar-hover"));
        let (link_hovered, link_hover) = flag(window, cx, key(&id, "link-hover"));

        let fast = Tween::new(0.15, EASE_OUT);
        let hover_scale = motion::animate(
            window,
            cx,
            key(&id, "follow-scale"),
            if follow_hovered { 1.025 } else { 1. },
            fast,
        );
        let tap_scale = motion::animate(
            window,
            cx,
            key(&id, "follow-tap"),
            if follow_pressed { 0.97 } else { 1. },
            Spring::FRAMER_SCALE,
        );
        let x_light = motion::animate(window, cx, key(&id, "x-color"), if x_hovered { 1. } else { 0. }, fast);
        let avatar_lift = motion::animate(
            window,
            cx,
            key(&id, "avatar-lift"),
            if avatar_hovered { -3. } else { 0. },
            Tween::new(0.2, EASE_OUT),
        );
        let link_opacity = motion::animate(
            window,
            cx,
            key(&id, "link-opacity"),
            if link_hovered { 0.75 } else { 1. },
            fast,
        );

        // The `<button>`s and the `<a>`, each a tab stop with its `focus-visible:ring-*` (and
        // `focus-visible:outline-none`, which takes the page's outline away).
        let handle = |name, window: &mut Window, cx: &mut App| -> (FocusHandle, bool) {
            let focus = keyed_focus(window, cx, key(&id, name), true);
            let ring = is_focus_visible(&focus, window, cx);
            (focus, ring)
        };
        let (follow_focus, follow_ring) = handle("follow-focus", window, cx);
        let (x_focus, x_ring) = handle("x-focus", window, cx);
        let (link_focus, link_ring) = handle("link-focus", window, cx);
        // `ring-2 ring-offset-2 ring-offset-black`: 2px of black, then 2px of the ring's color.
        let offset_ring = |color: Hsla| [outline(px(0.), 2., 0., hex(0x000000)), outline(px(0.), 2., 2., color)];

        let scale = hover_scale * tap_scale;
        let grow = relative(-(scale - 1.) / 2.);
        let follow_ground = brightness(hex(0xe4e9f9), 1. + 0.02 * ((hover_scale - 1.) / 0.025));
        let x_color = motion::mix_css(hex(0xa5acbd), hex(0xffffff), x_light);

        let follow = {
            let on_action = self.on_action.clone();
            let press_up = follow_press.clone();
            let press_leave = follow_press.clone();
            let (key_press, key_release) = (follow_press.clone(), follow_press.clone());
            div()
                .id(key(&id, "follow"))
                .track_focus(&follow_focus)
                .relative()
                .h(px(36.))
                .min_w(px(112.))
                .px_5()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(gpui::transparent_black())
                .child(TrackedText::new(self.action_label.clone(), -0.02))
                .child(
                    div()
                        .absolute()
                        .top(grow)
                        .bottom(grow)
                        .left(grow)
                        .right(grow)
                        .rounded_full()
                        .bg(follow_ground)
                        .flex()
                        .items_center()
                        .justify_center()
                        .whitespace_nowrap()
                        .text_size(px(15. * scale))
                        .text_color(hex(0x141414))
                        .child(TrackedText::new(self.action_label.clone(), -0.02))
                        // `focus-visible:ring-4 focus-visible:ring-white/30`, scaled with the button.
                        .when(follow_ring, |ground| {
                            ground.child(outline(px(18. * scale), 4. * scale, 0., hexa(0xffffff, 0.3)))
                        }),
                )
                .on_hover(move |hovered, _, cx| {
                    follow_hover.set(*hovered, cx);
                    if !hovered {
                        press_leave.set(false, cx);
                    }
                })
                .on_mouse_down(MouseButton::Left, move |_, _, cx| follow_press.set(true, cx))
                .on_mouse_up(MouseButton::Left, move |_, _, cx| press_up.set(false, cx))
                // framer-motion's `whileTap` also follows Enter on a focused element.
                .on_key_down(move |event: &KeyDownEvent, _, cx| {
                    if event.keystroke.key == "enter" {
                        key_press.set(true, cx);
                    }
                })
                .on_key_up(move |event: &KeyUpEvent, _, cx| {
                    if event.keystroke.key == "enter" {
                        key_release.set(false, cx);
                    }
                })
                .on_click(move |_, window, cx| {
                    if let Some(on_action) = &on_action {
                        on_action(window, cx);
                    }
                })
        };

        let x_button = div()
            .id(key(&id, "x"))
            .track_focus(&x_focus)
            .relative()
            .size(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_hover(move |hovered, _, cx| x_hover.set(*hovered, cx))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| paint_x_logo(window, origin(bounds), 20. / 24., x_color),
                )
                .size(px(20.)),
            )
            // `focus-visible:ring-2 focus-visible:ring-white/40 focus-visible:ring-offset-2`
            .when(x_ring, |x| x.children(offset_ring(hexa(0xffffff, 0.4))));

        let cover = div()
            .relative()
            .h(px(COVER_H))
            .w_full()
            .child(
                canvas(|_, _, _| {}, |bounds, _, window, _| paint_cover(window, bounds))
                    .absolute()
                    .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(20.))
                    .right(px(24.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(x_button)
                    .child(follow),
            );

        let avatar = div()
            .id(key(&id, "avatar"))
            .absolute()
            .left(px(38.))
            .top(px(-58. + avatar_lift))
            .size(px(110.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(28.))
            .border(px(5.))
            .border_color(hex(0x000000))
            .bg(hex(0xdce5ff))
            .on_hover(move |hovered, _, cx| avatar_hover.set(*hovered, cx))
            .child(
                canvas(
                    |_, _, _| {},
                    |bounds, _, window, _| paint_avatar_mark(window, origin(bounds), 60. / 82.),
                )
                .size(px(60.)),
            );

        let stat = |count: SharedString, label: &'static str| {
            div()
                .flex()
                .gap(px(4.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(hex(0xffffff))
                        .child(TrackedText::new(count, -0.025)),
                )
                .child(div().text_color(hex(0x6f6f6f)).child(TrackedText::new(label, -0.025)))
        };

        let url: SharedString = format!("https://{}", self.website).into();
        let link = div()
            .id(key(&id, "link"))
            .track_focus(&link_focus)
            .relative()
            .mt(px(18.))
            .flex()
            .items_center()
            .gap(px(7.))
            .cursor_pointer()
            .opacity(link_opacity)
            .text_size(px(15.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(hex(0x6285d5))
            .on_hover(move |hovered, _, cx| link_hover.set(*hovered, cx))
            // A link follows Enter, and not Space.
            .on_click(move |event, _, cx| {
                if crate::focus::clicked_by(event, KeyboardButton::Enter) {
                    cx.open_url(&url)
                }
            })
            .child(
                canvas(
                    |_, _, _| {},
                    |bounds, _, window, _| paint_link_glyph(window, origin(bounds), 20. / 24.),
                )
                .size(px(20.)),
            )
            .child(TrackedText::new(self.website.clone(), -0.02))
            // `focus-visible:ring-2 focus-visible:ring-[#6285D5] focus-visible:ring-offset-2`
            .when(link_ring, |link| link.children(offset_ring(hex(0x6285d5))));

        let details = div()
            .relative()
            .min_h(px(280.))
            .bg(hex(0x030303))
            .rounded_b(px(RADIUS))
            .px(px(41.))
            .pb(px(28.))
            .pt(px(78.))
            .child(avatar)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(
                        div()
                            .text_size(px(30.))
                            .line_height(relative(1.))
                            .text_color(hex(0xffffff))
                            .child(TrackedText::new(self.name.clone(), -0.045)),
                    )
                    .child(
                        canvas(
                            |_, _, _| {},
                            |bounds, _, window, _| paint_verified(window, origin(bounds), 25. / 27.),
                        )
                        .size(px(25.)),
                    ),
            )
            .child(
                div()
                    .mt(px(7.))
                    .text_size(px(16.))
                    .line_height(relative(1.))
                    .text_color(hex(0x747474))
                    .child(TrackedText::new(self.username.clone(), -0.02)),
            )
            .child(
                div()
                    .mt(px(18.))
                    .max_w(px(500.))
                    .text_size(px(15.))
                    .line_height(relative(1.25))
                    .text_color(hex(0x8b8b8b))
                    .child(TrackedText::new(self.description.clone(), -0.025).wrap()),
            )
            .child(
                div()
                    .mt(px(18.))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(22.))
                    .gap_y_2()
                    .text_size(px(15.))
                    .line_height(relative(1.))
                    .child(stat(self.followers.clone(), "Followers"))
                    .child(stat(self.posts.clone(), "Posts")),
            )
            .child(link);

        div()
            .id(id)
            .relative()
            .mx_auto()
            .w_full()
            .max_w(px(586.))
            .rounded(px(RADIUS))
            .bg(hex(0x000000))
            .text_color(hex(0xffffff))
            .shadow(vec![shadow(0., 18., 45., 0., gpui::hsla(0., 0., 0., 0.14))])
            .child(cover)
            .child(details)
    }
}

fn origin(bounds: gpui::Bounds<gpui::Pixels>) -> P2 {
    (f32::from(bounds.origin.x), f32::from(bounds.origin.y))
}

/// CSS's `brightness()`: each channel times `amount`.
fn brightness(color: Hsla, amount: f32) -> Hsla {
    let c: gpui::Rgba = color.into();
    gpui::Rgba {
        r: (c.r * amount).min(1.),
        g: (c.g * amount).min(1.),
        b: (c.b * amount).min(1.),
        a: c.a,
    }
    .into()
}

/// One layer of the cover: a pill or an ellipse at `left`, `top`, `w` × `h` (px from the cover's top-left), turned
/// `rotate` degrees, with a radial gradient whose center is at `at` (fractions of the layer) or a solid color.
struct Layer {
    left: f32,
    top: f32,
    w: f32,
    h: f32,
    ellipse: bool,
    rotate: f32,
    at: Option<P2>,
    circle: bool,
    stops: &'static [(f32, u32)],
}

const LAYERS: [Layer; 6] = [
    // Upper blue glow
    Layer {
        left: -170.,
        top: -150.,
        w: 760.,
        h: 340.,
        ellipse: false,
        rotate: 0.,
        at: Some((0.55, 0.6)),
        circle: false,
        stops: &[(0., 0x6e87ed), (0.28, 0x354e9a), (0.57, 0x101a36), (0.78, 0x020307)],
    },
    // Upper black curve
    Layer {
        left: -220.,
        top: -155.,
        w: 880.,
        h: 300.,
        ellipse: true,
        rotate: -16.,
        at: None,
        circle: false,
        stops: &[(0., 0x000000)],
    },
    // Main blue curve
    Layer {
        left: -55.,
        top: 120.,
        w: 720.,
        h: 220.,
        ellipse: true,
        rotate: 0.,
        at: Some((0.45, 0.35)),
        circle: false,
        stops: &[(0., 0x5b72cf), (0.34, 0x273967), (0.62, 0x0a1225), (0.82, 0x000000)],
    },
    // Black separator
    Layer {
        left: -110.,
        top: 100.,
        w: 820.,
        h: 140.,
        ellipse: true,
        rotate: -4.,
        at: None,
        circle: false,
        stops: &[(0., 0x000000)],
    },
    // Lower blue region
    Layer {
        left: -65.,
        top: 160.,
        w: 760.,
        h: 170.,
        ellipse: true,
        rotate: 0.,
        at: Some((0.48, 0.)),
        circle: false,
        stops: &[(0., 0x7188e7), (0.35, 0x394e92), (0.66, 0x101a35), (0.88, 0x020307)],
    },
    // Lower darkness: right -180px, bottom -90px; its left and top are set from the cover's size.
    Layer {
        left: f32::NAN,
        top: f32::NAN,
        w: 520.,
        h: 240.,
        ellipse: false,
        rotate: 0.,
        at: Some((0.5, 0.5)),
        circle: true,
        stops: &[(0., 0x0d152c), (0.55, 0x03050b), (0.78, 0x000000)],
    },
];

fn paint_cover(window: &mut Window, bounds: gpui::Bounds<gpui::Pixels>) {
    let (x0, y0) = origin(bounds);
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let clip = rounded_rect(x0, y0, w, h, [RADIUS, RADIUS, 0., 0.]);
    fill(window, &clip, hex(0x000000));
    for layer in &LAYERS {
        let left = if layer.left.is_nan() {
            w + 180. - layer.w
        } else {
            layer.left
        };
        let top = if layer.top.is_nan() {
            h + 90. - layer.h
        } else {
            layer.top
        };
        let center = (x0 + left + layer.w / 2., y0 + top + layer.h / 2.);
        let rotation = layer.rotate.to_radians();
        let shape = if layer.ellipse {
            ellipse(center, layer.w / 2., layer.h / 2., rotation, 96)
        } else {
            turned_rounded_rect(center, layer.w, layer.h, layer.h / 2., rotation)
        };
        let Some((ax, ay)) = layer.at else {
            card_canvas::fill_clipped(window, &shape, &[&clip], hex(layer.stops[0].1));
            continue;
        };
        // The gradient's center in the layer, turned with it.
        let (dx, dy) = (layer.w * (ax - 0.5), layer.h * (ay - 0.5));
        let (sin, cos) = rotation.sin_cos();
        let at = (center.0 + dx * cos - dy * sin, center.1 + dx * sin + dy * cos);
        // `farthest-corner`: a circle reaches the farthest corner; an ellipse keeps the farthest sides' ratio and
        // passes through it (√2 times those sides).
        let (fx, fy) = (
            (layer.w * ax).max(layer.w * (1. - ax)),
            (layer.h * ay).max(layer.h * (1. - ay)),
        );
        let (rx, ry) = if layer.circle {
            let r = (fx * fx + fy * fy).sqrt();
            (r, r)
        } else {
            (fx * std::f32::consts::SQRT_2, fy * std::f32::consts::SQRT_2)
        };
        let stops: Vec<(f32, Hsla)> = layer.stops.iter().map(|&(t, c)| (t, hex(c))).collect();
        Radial {
            center: at,
            rx,
            ry,
            rotation,
            stops: &stops,
        }
        .paint(window, &shape, &[&clip], 40);
    }
}

/// The X logo (`viewBox="0 0 24 24"`).
fn paint_x_logo(window: &mut Window, at: P2, scale: f32, color: Hsla) {
    let outer = [
        (18.244, 2.25),
        (21.552, 2.25),
        (14.325, 10.51),
        (22.827, 21.75),
        (16.17, 21.75),
        (10.956, 14.933),
        (4.99, 21.75),
        (1.68, 21.75),
        (9.41, 12.915),
        (1.254, 2.25),
        (8.08, 2.25),
        (12.793, 8.481),
    ];
    let hole = [(17.083, 19.77), (18.916, 19.77), (7.084, 4.126), (5.117, 4.126)];
    fill_even_odd(window, &[place(&outer, at, scale), place(&hole, at, scale)], color);
}

/// The blue verified badge (`viewBox="0 0 27 27"`).
fn paint_verified(window: &mut Window, at: P2, scale: f32) {
    let star = [
        (13.5, 0.8),
        (16.1, 2.15),
        (19., 1.9),
        (20.7, 4.25),
        (23.4, 5.15),
        (23.55, 8.05),
        (25.25, 10.45),
        (23.75, 12.95),
        (23.9, 15.85),
        (21.35, 17.2),
        (20.05, 19.85),
        (17.15, 19.7),
        (14.7, 21.3),
        (12.2, 19.8),
        (9.3, 19.95),
        (7.95, 17.4),
        (5.3, 16.1),
        (5.45, 13.2),
        (3.9, 10.75),
        (5.4, 8.3),
        (5.25, 5.4),
        (7.9, 4.1),
        (9.2, 1.45),
        (12.1, 1.6),
    ];
    fill(window, &place(&star, at, scale), hex(0x1597e8));
    let check = [(9.3, 10.9), (12.05, 13.6), (18., 7.8)];
    stroke_round(window, &place(&check, at, scale), 2.2 * scale, hex(0xffffff));
}

/// The link glyph (`viewBox="0 0 24 24"`).
fn paint_link_glyph(window: &mut Window, at: P2, scale: f32) {
    let color = hex(0x8799d4);
    let width = 1.8 * scale;
    stroke_round(window, &place(&[(10., 13.9), (14., 10.1)], at, scale), width, color);

    let mut left = vec![(9.2, 16.8), (7.65, 18.35)];
    left.extend(cubic((7.65, 18.35), (6.15, 19.85), (3.7, 19.85), (2.2, 18.35), 10));
    left.extend(cubic((2.2, 18.35), (0.7, 16.85), (0.7, 14.4), (2.2, 12.9), 10));
    left.push((6.7, 8.4));
    left.extend(cubic((6.7, 8.4), (8.2, 6.9), (10.65, 6.9), (12.15, 8.4), 10));
    stroke_round(window, &place(&left, at, scale), width, color);

    let mut right = vec![(11.85, 15.6)];
    right.extend(cubic((11.85, 15.6), (13.35, 17.1), (15.8, 17.1), (17.3, 15.6), 10));
    right.push((21.8, 11.1));
    right.extend(cubic((21.8, 11.1), (23.3, 9.6), (23.3, 7.15), (21.8, 5.65), 10));
    right.extend(cubic((21.8, 5.65), (20.3, 4.15), (17.85, 4.15), (16.35, 5.65), 10));
    right.push((14.8, 7.2));
    stroke_round(window, &place(&right, at, scale), width, color);
}

/// EasyUI's mark in the avatar (`viewBox="0 0 82 82"`).
fn paint_avatar_mark(window: &mut Window, at: P2, scale: f32) {
    fill(
        window,
        &place(&rounded_rect(0., 0., 82., 82., [23.; 4]), at, scale),
        hex(0xdce5ff),
    );
    let black = hex(0x000000);
    for shape in [
        &[(29., 20.), (48., 20.), (48., 38.), (29., 38.)][..],
        &[(48., 20.), (67., 20.), (67., 47.), (48., 58.)],
        &[(29., 38.), (48., 38.), (48., 67.), (29., 57.)],
        &[(48., 48.), (67., 48.), (67., 67.), (48., 67.)],
    ] {
        fill(window, &place(shape, at, scale), black);
    }
}
