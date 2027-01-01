// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::TailwindText;
use egpui::{
    ActiveTheme, GlitchIntensity, GlitchText, GlitchTrigger, GlitchVariant, Icon, IconName, TextInput, Theme, focus,
};
use gpui::{
    AnyView, App, Context, Div, Entity, FontWeight, Hsla, MouseButton, SharedString, Window, div, prelude::*, px, rgb,
};

use super::meteors::demo_button;
use egpui::TailwindShadow;

const VARIANTS: [(GlitchVariant, &str); 5] = [
    (GlitchVariant::RgbSplit, "rgb-split"),
    (GlitchVariant::Slice, "slice"),
    (GlitchVariant::Vhs, "vhs"),
    (GlitchVariant::Scramble, "scramble"),
    (GlitchVariant::Pulse, "pulse"),
];
const TRIGGERS: [(GlitchTrigger, &str); 3] = [
    (GlitchTrigger::Continuous, "continuous"),
    (GlitchTrigger::Hover, "hover"),
    (GlitchTrigger::Click, "click"),
];
const INTENSITIES: [(GlitchIntensity, &str); 3] = [
    (GlitchIntensity::Low, "low"),
    (GlitchIntensity::Medium, "medium"),
    (GlitchIntensity::High, "high"),
];
const TEXT: &str = "EASYUI KINETIC MOTION";

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let input = cx.new(|cx| {
            TextInput::new(window, cx)
                .default_value(TEXT)
                .placeholder("Type text to animate...")
                .placeholder_color(hex(0x737373))
        });
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        GlitchTextPage {
            variant: 0,
            trigger: 0,
            intensity: 1,
            key: 0,
            input,
        }
    })
    .into()
}

struct GlitchTextPage {
    variant: usize,
    trigger: usize,
    intensity: usize,
    key: usize,
    input: Entity<TextInput>,
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn tabs(theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .p_1()
        .rounded(theme.rounded_lg())
        .bg(hex(0x242424))
        .border_1()
        .border_color(hex(0x363636))
}

fn tag(text: String, theme: &Theme) -> Div {
    div()
        .px_2()
        .py_0p5()
        .rounded(theme.rounded())
        .bg(hex(0x202020))
        .border_1()
        .border_color(hex(0x363636))
        .text_color(theme.text_primary)
        .child(text)
}

impl Render for GlitchTextPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tab =
            |id: SharedString, label: &'static str, active: bool, upper: bool, window: &mut Window, cx: &mut App| {
                let radius = if upper { theme.rounded() } else { theme.rounded_md() };
                demo_button(id, radius, 0., window, cx)
                    .map(|tab| {
                        if upper {
                            tab.px_2().py_0p5()
                        } else {
                            tab.px_2p5().py_1()
                        }
                    })
                    .rounded(radius)
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .map(|tab| {
                        if active {
                            tab.bg(hex(0xffffff))
                                .text_color(hex(0x000000))
                                .font_weight(FontWeight::SEMIBOLD)
                                .when(!upper, |tab| tab.tw_shadow_sm())
                        } else {
                            tab.text_color(hex(0xa3a3a3)).hover(|tab| tab.text_color(hex(0xffffff)))
                        }
                    })
                    .child(if upper { label.to_uppercase() } else { label.to_string() })
            };

        let variants = tabs(&theme).children(VARIANTS.iter().enumerate().map(|(index, &(_, label))| {
            tab(
                format!("variant-{label}").into(),
                label,
                index == self.variant,
                false,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.variant = index;
                cx.notify();
            }))
        }));
        let triggers = tabs(&theme).children(TRIGGERS.iter().enumerate().map(|(index, &(_, label))| {
            tab(
                format!("trigger-{label}").into(),
                label,
                index == self.trigger,
                false,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.trigger = index;
                cx.notify();
            }))
        }));
        let intensities = tabs(&theme).children(INTENSITIES.iter().enumerate().map(|(index, &(_, label))| {
            tab(
                format!("intensity-{label}").into(),
                label,
                index == self.intensity,
                true,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.intensity = index;
                cx.notify();
            }))
        }));

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .p_3()
            .rounded(theme.rounded_xl())
            .bg(hex(0x202020))
            .border_1()
            .border_color(hex(0x363636))
            .tw_text_xs()
            .child(variants)
            .child(div().flex().items_center().gap_3().child(triggers).child(intensities));

        // A text field shows `focus-visible:ring-2 focus-visible:ring-[var(--indicator-active)]` whenever it has the
        // focus (it wins over `focus:ring-1 focus:ring-white`, which Tailwind puts first).
        let focused = self.input.read(cx).is_focused(window);
        let radius = theme.rounded_xl();
        let field = div()
            .id("text")
            .relative()
            .flex_1()
            .px_3()
            .py_2()
            .rounded(radius)
            .bg(hex(0x202020))
            .border_1()
            .border_color(hex(0x363636))
            .tw_text_sm()
            .text_color(theme.text_primary)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, {
                let input = self.input.clone();
                move |_, window, cx| input.update(cx, |input, cx| input.focus(window, cx))
            })
            .child(self.input.clone())
            .when(focused, |field| {
                field.child(focus::outline_with_border(radius, 1., 2., 0., theme.indicator_active))
            });
        let retrigger = demo_button("retrigger", radius, 1., window, cx)
            .flex()
            .flex_none()
            .items_center()
            .gap_1p5()
            .px_3()
            .py_2()
            .rounded(radius)
            .bg(hex(0x202020))
            .border_1()
            .border_color(hex(0x363636))
            .tw_text_xs()
            .text_color(hex(0xa3a3a3))
            .cursor_pointer()
            .group("retrigger")
            .hover(|button| button.text_color(hex(0xffffff)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.key += 1;
                cx.notify();
            }))
            .child(
                Icon::new(IconName::RotateCw)
                    .size(px(14.))
                    .color(hex(0xa3a3a3))
                    .group_hover_color("retrigger", hex(0xffffff)),
            )
            .child("Retrigger");
        let editor = div().flex().items_center().gap_2().child(field).child(retrigger);

        // `text || 'EASYUI KINETIC MOTION'`
        let text = match self.input.read(cx).value() {
            "" => TEXT.to_string(),
            value => value.to_string(),
        };
        let (variant, variant_name) = VARIANTS[self.variant];
        let (trigger, trigger_name) = TRIGGERS[self.trigger];
        let (intensity, intensity_name) = INTENSITIES[self.intensity];
        let hint = match trigger {
            GlitchTrigger::Hover => Some("Hover over the text to trigger glitch cycle"),
            GlitchTrigger::Click => Some("Click the text to trigger burst animation"),
            _ => None,
        };
        let showcase = div()
            .relative()
            .w_full()
            .min_h(px(280.))
            .rounded(theme.rounded_2xl())
            .overflow_hidden()
            .border_1()
            .border_color(hex(0x363636))
            .bg(theme.bg)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p_8()
            .tw_shadow_2xl()
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .max_w_full()
                    .overflow_hidden()
                    .child(
                        // EasyUI remounts the text with a key of every setting, so each change starts it again.
                        GlitchText::new(
                            SharedString::from(format!(
                                "glitch-{}-{variant_name}-{trigger_name}-{intensity_name}",
                                self.key
                            )),
                            text,
                        )
                        .variant(variant)
                        .trigger(trigger)
                        .intensity(intensity)
                        .color1(hex(0xffffff))
                        .color2(hex(0x737373))
                        // `tracking-widest`.
                        .tracking(0.1)
                        .tw_text_5xl()
                        .font_weight(FontWeight::BLACK)
                        .text_color(theme.text_primary)
                        .font_family(theme.font_mono.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .tw_text_xs()
                            .font_family(theme.font_mono.clone())
                            .child(tag(format!("variant: {variant_name}"), &theme))
                            .child(tag(format!("trigger: {trigger_name}"), &theme))
                            .child(tag(format!("intensity: {intensity_name}"), &theme)),
                    )
                    .children(hint.map(|hint| {
                        div()
                            .tw_text_xs()
                            .text_color(hex(0x737373))
                            .font_family(theme.font_mono.clone())
                            .child(hint)
                    })),
            );

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(toolbar)
            .child(editor)
            .child(showcase)
    }
}
