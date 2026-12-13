use egpui::{ActiveTheme, Calendar};
use gpui::{AnyView, App, BoxShadow, Context, Window, div, hsla, point, prelude::*, px, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CalendarPage).into()
}

struct CalendarPage;

impl Render for CalendarPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.is_dark();
        div().flex().justify_center().child(
            div()
                .rounded(theme.rounded_2xl())
                .border_1()
                .border_color(if dark {
                    hsla(0., 0., 1., 0.08)
                } else {
                    hsla(0., 0., 0., 0.06)
                })
                .bg(if dark { rgb(0x121214) } else { rgb(0xffffff) })
                .shadow(vec![BoxShadow {
                    color: hsla(0., 0., 0., 0.05),
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                }])
                .overflow_hidden()
                .child(Calendar::new("calendar")),
        )
    }
}
