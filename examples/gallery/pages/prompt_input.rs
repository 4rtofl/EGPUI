use std::time::Duration;

use egpui::scrollbar::{self, Scrollbar};
use egpui::tailwind::{
    NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800, NEUTRAL_900,
};
use egpui::{ActiveTheme, PromptInput, PromptSubmit};
use gpui::{
    AnyView, App, Context, Entity, Hsla, ScrollHandle, SharedString, Task, Window, div, prelude::*, px, relative, rgb,
};

const REPLY: &str = "Sure \u{2014} here's a quick take. A good composer should feel instant: the box grows as you type, sending is one keystroke, and the moment the assistant starts replying the send button turns into a stop button so you're always in control.\n\nTry attaching a file, switching models, or pressing Escape while this is streaming.";

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx: &mut Context<PromptInputPage>| {
        let page = cx.entity().downgrade();
        let stop_page = page.clone();
        let input = cx.new(|cx| {
            PromptInput::new(window, cx)
                .safe_area(true)
                .auto_focus(true)
                .on_send(move |payload, window, cx| page.update(cx, |page, cx| page.send(payload, window, cx)).is_ok())
                .on_stop(move |_, cx| {
                    stop_page.update(cx, |page, cx| page.stop(cx)).ok();
                })
        });
        PromptInputPage {
            input,
            messages: Vec::new(),
            next_id: 1,
            timer: None,
            scroll: ScrollHandle::new(),
        }
    })
    .into()
}

struct Message {
    id: usize,
    user: bool,
    text: String,
    files: Vec<SharedString>,
}

/// The page's demo (`prompt-input.demo.tsx`): a small chat that streams a reply back.
struct PromptInputPage {
    input: Entity<PromptInput>,
    messages: Vec<Message>,
    next_id: usize,
    timer: Option<Task<()>>,
    scroll: ScrollHandle,
}

impl PromptInputPage {
    fn set_streaming(&self, streaming: bool, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.set_streaming(streaming, cx));
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        self.set_streaming(false, cx);
    }

    fn send(&mut self, payload: &PromptSubmit, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.next_id;
        let reply_id = id + 1;
        self.next_id += 2;
        self.messages.push(Message {
            id,
            user: true,
            text: payload.text.clone(),
            files: payload
                .files
                .iter()
                .map(|path| {
                    path.file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default()
                        .into()
                })
                .collect(),
        });
        self.messages.push(Message {
            id: reply_id,
            user: false,
            text: String::new(),
            files: Vec::new(),
        });
        self.set_streaming(true, cx);
        let name = payload
            .model
            .as_ref()
            .map_or("Model".into(), |model| model.name().clone());
        let full: Vec<char> = format!("[{name}] {REPLY}").chars().collect();
        // Three characters every 22ms.
        self.timer = Some(cx.spawn_in(window, async move |this, cx| {
            let mut shown = 0;
            loop {
                cx.background_executor().timer(Duration::from_millis(22)).await;
                shown = (shown + 3).min(full.len());
                let text: String = full[..shown].iter().collect();
                let done = shown >= full.len();
                let alive = this
                    .update(cx, |page, cx| {
                        if let Some(message) = page.messages.iter_mut().find(|message| message.id == reply_id) {
                            message.text = text;
                        }
                        page.scroll.scroll_to_bottom();
                        if done {
                            page.timer = None;
                            page.set_streaming(false, cx);
                        }
                        cx.notify();
                    })
                    .is_ok();
                if done || !alive {
                    break;
                }
            }
        }));
        self.scroll.scroll_to_bottom();
        cx.notify();
    }
}

fn tone(dark: bool, light: u32, dark_color: impl Into<Hsla>) -> Hsla {
    if dark { dark_color.into() } else { rgb(light).into() }
}

impl Render for PromptInputPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let wide = f32::from(window.viewport_size().width) >= 640.;
        let side = if wide { 24. } else { 12. };
        let bar_id = gpui::ElementId::from("prompt-input-messages-scrollbar");
        let bar_shown = Scrollbar::shown(&self.scroll, true);
        let messages = self.messages.iter().map(|message| {
            if message.user {
                div()
                    .ml_auto()
                    .flex()
                    .max_w(relative(0.85))
                    .flex_col()
                    .items_end()
                    .gap_1p5()
                    .when(!message.files.is_empty(), |bubble| {
                        bubble.child(div().flex().flex_wrap().justify_end().gap_1p5().children(
                            message.files.iter().map(|file| {
                                div()
                                    .rounded(theme.rounded_lg())
                                    .bg(if dark {
                                        gpui::white().opacity(0.08)
                                    } else {
                                        gpui::black().opacity(0.06)
                                    })
                                    .px_2()
                                    .py_1()
                                    .text_size(px(12.))
                                    .text_color(tone(dark, NEUTRAL_600, rgb(NEUTRAL_300)))
                                    .child(file.clone())
                            }),
                        ))
                    })
                    .when(!message.text.is_empty(), |bubble| {
                        bubble.child(
                            div()
                                .rounded_tl(theme.rounded_2xl())
                                .rounded_tr(theme.rounded_2xl())
                                .rounded_bl(theme.rounded_2xl())
                                .rounded_br(theme.rounded_md())
                                .bg(tone(dark, NEUTRAL_900, gpui::white()))
                                .px_3p5()
                                .py_2()
                                .text_size(px(14.5))
                                .line_height(relative(1.625))
                                .text_color(tone(dark, 0xffffff, rgb(NEUTRAL_900)))
                                .child(message.text.clone()),
                        )
                    })
                    .into_any_element()
            } else {
                div()
                    .max_w(relative(0.92))
                    .text_size(px(14.5))
                    .line_height(relative(1.7))
                    .map(|reply| {
                        if message.text.is_empty() {
                            reply.text_color(rgb(NEUTRAL_400)).child("Thinking\u{2026}")
                        } else {
                            reply.child(message.text.clone())
                        }
                    })
                    .into_any_element()
            }
        });

        div().flex().justify_center().child(
            div()
                .flex()
                .h(px(520.))
                .w_full()
                .max_w(px(768.))
                .flex_col()
                .overflow_hidden()
                .rounded(px(24.))
                .border_1()
                .border_color(if dark {
                    gpui::white().opacity(0.08)
                } else {
                    gpui::black().opacity(0.06)
                })
                .bg(tone(dark, NEUTRAL_100, gpui::black()))
                .text_color(tone(dark, NEUTRAL_800, rgb(NEUTRAL_200)))
                .child(
                    div()
                        .relative()
                        .min_h_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .id("prompt-input-messages")
                                .min_h_0()
                                .flex_1()
                                .overflow_y_scroll()
                                .track_scroll(&self.scroll)
                                .px(px(side))
                                // Chrome takes the page's 6px scrollbar from the list's content.
                                .when(bar_shown, |list| list.pr(px(side + scrollbar::WIDTH)))
                                .pt_6()
                                .child(
                                    div()
                                        .mx_auto()
                                        .flex()
                                        .max_w(px(768.))
                                        .flex_col()
                                        .gap_5()
                                        .pb_6()
                                        .when(self.messages.is_empty(), |list| {
                                            list.child(
                                                div()
                                                    .py_16()
                                                    .flex()
                                                    .justify_center()
                                                    .text_size(px(14.))
                                                    .text_color(rgb(NEUTRAL_500))
                                                    .child(
                                                        "Say something to start. Your message streams back a reply.",
                                                    ),
                                            )
                                        })
                                        .children(messages),
                                ),
                        )
                        // The card's `overflow-hidden` cuts the bar by its top corner inside the border.
                        .when(bar_shown, |list| {
                            list.child(Scrollbar::new(bar_id.clone(), &self.scroll, true).corner(px(23.)))
                        })
                        .child(scrollbar::watch_overflow(
                            bar_id,
                            &self.scroll,
                            true,
                            bar_shown,
                            window,
                            cx,
                        )),
                )
                .child(
                    div()
                        .px(px(if wide { 24. } else { 12. }))
                        .pb_3()
                        .pt_1()
                        .child(div().mx_auto().max_w(px(768.)).child(self.input.clone())),
                ),
        )
    }
}
