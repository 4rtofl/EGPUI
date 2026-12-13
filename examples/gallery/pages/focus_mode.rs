use egpui::FocusMode;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| FocusModePage).into()
}

struct FocusModePage;

impl Render for FocusModePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // EasyUI's three cards are the default.
        div()
            .py_4()
            .w_full()
            .max_w(px(672.))
            .mx_auto()
            .child(FocusMode::new("focus-mode"))
    }
}
