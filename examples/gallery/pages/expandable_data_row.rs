use egpui::ExpandableDataRow;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ExpandableDataRowPage).into()
}

struct ExpandableDataRowPage;

impl Render for ExpandableDataRowPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().py_4().w_full().max_w(px(672.)).mx_auto().child(
            ExpandableDataRow::new("accounts")
                .allow_multiple(false)
                .default_expanded_ids(["usr_01"]),
        )
    }
}
