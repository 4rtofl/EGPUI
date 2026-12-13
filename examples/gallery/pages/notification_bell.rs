use std::time::{SystemTime, UNIX_EPOCH};

use egpui::TailwindText;
use egpui::notification_bell::Notification;
use egpui::{ActiveTheme, NotificationBell};
use gpui::{AnyView, App, Context, FontWeight, SharedString, Window, div, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| NotificationBellPage {
        notifications: vec![
            Notification::new("1", "Edge worker deployed to global clusters.", "Just now"),
            Notification::new("2", "Memory consumption decreased by 14.8%.", "12m ago"),
            Notification::new("3", "Database backup verified successfully.", "1h ago").read(true),
        ],
    })
    .into()
}

struct NotificationBellPage {
    notifications: Vec<Notification>,
}

impl NotificationBellPage {
    fn add(&mut self, cx: &mut Context<Self>) {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|time| time.as_millis())
            .unwrap_or_default()
            .to_string();
        let message = format!("New telemetry event emitted (#{})", &id[id.len().saturating_sub(4)..]);
        self.notifications
            .insert(0, Notification::new(SharedString::from(id), message, "Just now"));
        cx.notify();
    }
}

impl Render for NotificationBellPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let this = cx.entity();
        let all = cx.entity();
        div()
            .py_12()
            .px_2()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .child(
                div()
                    .relative()
                    .w_full()
                    .max_w(px(384.))
                    .p_8()
                    .rounded(theme.rounded_2xl())
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .shadow_md()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_6()
                    .child(
                        NotificationBell::new("bell")
                            .notifications(self.notifications.clone())
                            .on_mark_as_read(move |id, _, cx| {
                                let id = id.clone();
                                this.update(cx, |this, cx| {
                                    for item in &mut this.notifications {
                                        if item.id == id {
                                            item.read = true;
                                        }
                                    }
                                    cx.notify();
                                })
                            })
                            .on_mark_all_as_read(move |_, cx| {
                                all.update(cx, |this, cx| {
                                    for item in &mut this.notifications {
                                        item.read = true;
                                    }
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        div()
                            .id("trigger-alert")
                            .px_3()
                            .py_1p5()
                            .rounded(theme.rounded_lg())
                            .bg(theme.surface_raised)
                            .border_1()
                            .border_color(theme.border)
                            .hover(|style| style.bg(theme.surface).border_color(theme.border_hover))
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.add(cx)))
                            .child("+ Trigger Alert (Shake Test)"),
                    ),
            )
    }
}
