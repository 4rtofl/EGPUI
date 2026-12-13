use egpui::ParticleDelete;
use gpui::{AnyView, App, Context, Window, div, prelude::*};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ParticleDeletePage).into()
}

struct ParticleDeletePage;

impl Render for ParticleDeletePage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().py_2().w_full().child(ParticleDelete::new("particle-delete"))
    }
}
