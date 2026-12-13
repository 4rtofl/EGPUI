use egpui::RocketPartyPopper;
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RocketPartyPopperPage).into()
}

struct RocketPartyPopperPage;

impl Render for RocketPartyPopperPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().py_8().flex().justify_center().child(
            RocketPartyPopper::new("rocket-party-popper")
                .title("Mission Accomplished")
                .description("All registry sync, lint, and SEO checks passed.")
                .metric("58 Components Live"),
        )
    }
}
