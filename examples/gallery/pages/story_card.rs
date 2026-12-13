use egpui::StoryCards;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| StoryCardsPage).into()
}

struct StoryCardsPage;

impl Render for StoryCardsPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .max_w(px(1024.))
            .mx_auto()
            .child(StoryCards::new("stories"))
    }
}
