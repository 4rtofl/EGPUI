use egpui::MorphingBlob;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| MorphingBlobPage).into()
}

struct MorphingBlobPage;

impl Render for MorphingBlobPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(400.))
            .w_full()
            .child(MorphingBlob::new("blob").speed(10.).base_radius(180.).points(18))
    }
}
