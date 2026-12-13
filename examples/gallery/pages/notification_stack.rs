use egpui::NotificationStack;
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| NotificationStackPage).into()
}

struct NotificationStackPage;

impl Render for NotificationStackPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_6()
            .flex()
            .justify_center()
            .child(NotificationStack::new("notification-stack").max_visible(3))
    }
}
