use egpui::PillNavigation;
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PillNavigationPage).into()
}

struct PillNavigationPage;

impl Render for PillNavigationPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .py_12()
            .flex()
            .justify_center()
            .child(PillNavigation::new("pill-navigation"))
    }
}
