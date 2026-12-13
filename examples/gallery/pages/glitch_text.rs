use egpui::TailwindText;
use egpui::{ActiveTheme, GlitchIntensity, GlitchText, GlitchTrigger, GlitchVariant, Icon, IconName, Theme};
use gpui::{AnyView, App, Context, Div, FontWeight, Hsla, SharedString, Window, div, prelude::*, px, rgb};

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
// EasyUI's demo lets the text be edited; text input belongs to another group of components, so it is fixed here.
const TEXT: &str = "EASYUI KINETIC MOTION";

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| GlitchTextPage {
        variant: 0,
        trigger: 0,
        intensity: 1,
        key: 0,
    })
    .into()
}

struct GlitchTextPage {
    variant: usize,
    trigger: usize,
    intensity: usize,
    key: usize,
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tab = |id: SharedString, label: &'static str, active: bool, upper: bool| {
            div()
                .id(id)
                .map(|tab| {
                    if upper {
                        tab.px_2().py_0p5()
                    } else {
                        tab.px_2p5().py_1()
                    }
                })
                .rounded(if upper { theme.rounded() } else { theme.rounded_md() })
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .cursor_pointer()
                .map(|tab| {
                    if active {
                        tab.bg(hex(0xffffff))
                            .text_color(hex(0x000000))
                            .font_weight(FontWeight::SEMIBOLD)
                            .when(!upper, |tab| tab.shadow_sm())
                    } else {
                        tab.text_color(hex(0xa3a3a3)).hover(|tab| tab.text_color(hex(0xffffff)))
                    }
                })
                .child(if upper { label.to_uppercase() } else { label.to_string() })
        };

        let variants = tabs(&theme).children(VARIANTS.iter().enumerate().map(|(index, &(_, label))| {
            tab(format!("variant-{label}").into(), label, index == self.variant, false).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.variant = index;
                    cx.notify();
                },
            ))
        }));
        let triggers = tabs(&theme).children(TRIGGERS.iter().enumerate().map(|(index, &(_, label))| {
            tab(format!("trigger-{label}").into(), label, index == self.trigger, false).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.trigger = index;
                    cx.notify();
                },
            ))
        }));
        let intensities = tabs(&theme).children(INTENSITIES.iter().enumerate().map(|(index, &(_, label))| {
            tab(
                format!("intensity-{label}").into(),
                label,
                index == self.intensity,
                true,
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

        let editor = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .px_3()
                    .py_2()
                    .rounded(theme.rounded_xl())
                    .bg(hex(0x202020))
                    .border_1()
                    .border_color(hex(0x363636))
                    .tw_text_sm()
                    .text_color(theme.text_primary)
                    .child(TEXT),
            )
            .child(
                div()
                    .id("retrigger")
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1p5()
                    .px_3()
                    .py_2()
                    .rounded(theme.rounded_xl())
                    .bg(hex(0x202020))
                    .border_1()
                    .border_color(hex(0x363636))
                    .tw_text_xs()
                    .text_color(hex(0xa3a3a3))
                    .cursor_pointer()
                    .hover(|button| button.text_color(hex(0xffffff)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.key += 1;
                        cx.notify();
                    }))
                    .child(Icon::new(IconName::RotateCw).size(px(14.)).color(hex(0xa3a3a3)))
                    .child("Retrigger"),
            );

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
            .shadow_2xl()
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
                            TEXT,
                        )
                        .variant(variant)
                        .trigger(trigger)
                        .intensity(intensity)
                        .color1(hex(0xffffff))
                        .color2(hex(0x737373))
                        .text_size(gpui::rems(3.))
                        .line_height(gpui::relative(1.))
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
