// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's `MorphingIconShowcase`. EGPUI's `IconName` has no `Bookmark`, `BookmarkCheck`, `Volume2`, `VolumeX`,
//! `Sun`, `Moon` or `Play`: this page draws other icons in their place (see `docs/porting/buttons.md`).

use egpui::TailwindShadow;
use egpui::TailwindText;
use egpui::motion::{self, Easing, Tween};
use egpui::{ActiveTheme, Icon, IconName, MorphingIcon, tailwind};
use gpui::{
    AnimationExt, AnyView, App, Context, ElementId, FontWeight, Hsla, MouseButton, SharedString, Window, div,
    prelude::*, px, relative, rgb,
};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MorphingIconPage {
        active: [false; 5],
        cta: false,
        pressed: None,
    })
    .into()
}

/// The strip's actions: the icon before and after, the color of the active button and of the `to` icon, and the
/// `from` icon's own color, if any.
struct Action {
    name: &'static str,
    from: IconName,
    to: IconName,
    tone: u32,
    from_color: Option<u32>,
}

const ACTIONS: [Action; 5] = [
    // Bookmark → BookmarkCheck
    Action {
        name: "bookmark",
        from: IconName::Bookmark,
        to: IconName::BookmarkCheck,
        tone: tailwind::EMERALD_400,
        from_color: None,
    },
    // Volume2 → VolumeX
    Action {
        name: "audio",
        from: IconName::Volume2,
        to: IconName::VolumeX,
        tone: tailwind::ROSE_400,
        from_color: None,
    },
    // Sun → Moon
    Action {
        name: "theme",
        from: IconName::Sun,
        to: IconName::Moon,
        tone: tailwind::SKY_400,
        from_color: Some(tailwind::AMBER_400),
    },
    // Play → Pause
    Action {
        name: "media",
        from: IconName::Play,
        to: IconName::Pause,
        tone: tailwind::EMERALD_400,
        from_color: None,
    },
    // Lock → Unlock
    Action {
        name: "lock",
        from: IconName::Lock,
        to: IconName::LockOpen,
        tone: tailwind::AMBER_400,
        from_color: None,
    },
];

struct MorphingIconPage {
    active: [bool; 5],
    cta: bool,
    /// The button held down: EasyUI's `active:scale-*`.
    pressed: Option<&'static str>,
}

impl MorphingIconPage {
    /// How much `name` is pressed now, eased over EasyUI's `duration-200`.
    fn press(&self, name: &'static str, window: &mut Window, cx: &mut App) -> f32 {
        motion::animate(
            window,
            cx,
            ElementId::Name(format!("morphing-icon-press-{name}").into()),
            if self.pressed == Some(name) { 1. } else { 0. },
            Tween::new(0.2, Easing::CubicBezier(0.4, 0., 0.2, 1.)),
        )
    }
}

/// A layer filling its parent, scaled about its center: the button's ground, so its content keeps its size.
fn ground(scale: f32) -> gpui::Div {
    let inset = relative((1. - scale) / 2.);
    div().absolute().top(inset).bottom(inset).left(inset).right(inset)
}

/// Tailwind's `animate-pulse`: opacity 1 → 0.5 → 1 in 2s.
fn pulse(delta: f32) -> f32 {
    let ease = Easing::CubicBezier(0.4, 0., 0.6, 1.);
    if delta < 0.5 {
        1. - 0.5 * ease.apply(delta * 2.)
    } else {
        0.5 + 0.5 * ease.apply((delta - 0.5) * 2.)
    }
}

impl Render for MorphingIconPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let hsla = |color: u32| -> Hsla { rgb(color).into() };

        let press = self.press("cta", window, cx);
        let cta_label: SharedString = if self.cta {
            "Saved to Collection".into()
        } else {
            "Save to Collection".into()
        };
        let cta_hovered = window.use_keyed_state("morphing-icon-cta-hover", cx, |_, _| false);
        let cta_over = *cta_hovered.read(cx);
        let cta = div()
            .id("cta")
            .group("cta")
            .relative()
            // `px-5 py-2.5` and the 1px border, which the ground below draws out of the flow.
            .px(px(21.))
            .py(px(11.))
            .flex()
            .items_center()
            .gap_2p5()
            .tw_text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text_primary)
            .cursor_pointer()
            .child(
                ground(motion::lerp(1., 0.95, press))
                    .rounded_full()
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .group_hover("cta", |ground| ground.border_color(theme.border_hover))
                    .tw_shadow_xs(),
            )
            .child(
                div().relative().child(
                    MorphingIcon::new(
                        "cta-icon",
                        Icon::new(IconName::Bookmark).size(px(16.)).color(if cta_over {
                            theme.text_primary
                        } else {
                            theme.text_muted
                        }),
                        Icon::new(IconName::BookmarkCheck)
                            .size(px(16.))
                            .color(hsla(tailwind::EMERALD_400)),
                    )
                    .active(self.cta)
                    .size(16.),
                ),
            )
            .child(div().relative().child(cta_label))
            .on_hover(move |over, _, cx| {
                cta_hovered.update(cx, |hovered, cx| {
                    *hovered = *over;
                    cx.notify();
                })
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|page, _, _, cx| {
                    page.pressed = Some("cta");
                    cx.notify();
                }),
            )
            .on_click(cx.listener(|page, _, _, cx| {
                page.cta = !page.cta;
                cx.notify();
            }));

        let mut buttons = Vec::new();
        for (index, action) in ACTIONS.iter().enumerate() {
            let active = self.active[index];
            let press = self.press(action.name, window, cx);
            let tone = hsla(action.tone);
            let hovered = window.use_keyed_state(
                ElementId::Name(format!("morphing-icon-hover-{}", action.name).into()),
                cx,
                |_, _| false,
            );
            let over = *hovered.read(cx);
            let from_color = action.from_color.map(hsla).unwrap_or(if active {
                tone
            } else if over {
                theme.text_primary
            } else {
                theme.text_muted
            });
            buttons.push(
                div()
                    .id(action.name)
                    .relative()
                    // `p-3` and the 1px border, which the ground below draws out of the flow.
                    .p(px(13.))
                    .cursor_pointer()
                    .child(
                        ground(motion::lerp(1., 0.9, press))
                            .rounded(theme.rounded_xl())
                            .border_1()
                            .map(|ground| {
                                if active {
                                    ground.bg(theme.surface_hover).border_color(theme.border).tw_shadow_xs()
                                } else if over {
                                    ground
                                        .bg(theme.surface_hover.opacity(0.6))
                                        .border_color(gpui::transparent_black())
                                } else {
                                    ground.border_color(gpui::transparent_black())
                                }
                            }),
                    )
                    // The `<button>` is an inline block: the 20px icon sits on the baseline of a line of the page's
                    // 16px text, which makes the line 26.5px tall with the icon at its top.
                    .child(
                        div().relative().h(px(26.5)).child(
                            MorphingIcon::new(
                                ElementId::Name(format!("morphing-icon-{}", action.name).into()),
                                Icon::new(action.from).size(px(20.)).color(from_color),
                                Icon::new(action.to).size(px(20.)).color(tone),
                            )
                            .active(active)
                            .size(20.),
                        ),
                    )
                    .on_hover(move |over, _, cx| {
                        hovered.update(cx, |hovered, cx| {
                            *hovered = *over;
                            cx.notify();
                        })
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |page, _, _, cx| {
                            page.pressed = Some(ACTIONS[index].name);
                            cx.notify();
                        }),
                    )
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.active[index] = !page.active[index];
                        cx.notify();
                    })),
            );
        }

        let strip = div()
            .flex()
            .items_center()
            .gap_1p5()
            .p_2()
            .rounded(theme.rounded_2xl())
            .bg(theme.surface_raised.opacity(0.9))
            .border_1()
            .border_color(theme.border)
            .tw_shadow_lg()
            .children(buttons);

        let hint = div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(px(11.))
            .font_family(theme.font_mono.clone())
            .text_color(theme.text_muted)
            .child(
                div()
                    .size_1p5()
                    .rounded_full()
                    .bg(hsla(tailwind::EMERALD_400))
                    .with_animation(
                        "morphing-icon-pulse",
                        Tween::new(2., Easing::Linear).animation().repeat(),
                        |dot, delta| dot.opacity(pulse(delta)),
                    ),
            )
            .child("Click any action to trigger spring rotation & morph");

        div().w_full().flex().justify_center().child(
            div()
                .id("morphing-icon-page")
                .py_12()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_7()
                .w_full()
                .max_w(px(448.))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|page, _, _, cx| {
                        page.pressed = None;
                        cx.notify();
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|page, _, _, cx| {
                        page.pressed = None;
                        cx.notify();
                    }),
                )
                .child(cta)
                .child(strip)
                .child(hint),
        )
    }
}
