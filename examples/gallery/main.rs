//! Every component in each of its looks, in a window: `cargo run --example gallery`. Pick a component on the left;
//! `cargo run --example gallery -- <name>` opens one by its name (`smooth-accordion`). `EGPUI_THEME=light`
//! (or `dark`) opens it in that theme; `EGPUI_SHOT` and `EGPUI_SCRIPT` are in
//! [`shot`].

mod http;
mod pages;
mod shot;

use egpui::TailwindText;
use egpui::{ActiveTheme, Appearance, Button, ButtonSize, ButtonVariant, Theme};
use gpui::{
    AnyView, App, Application, Bounds, Context, FocusHandle, FontWeight, SharedString, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, relative, size,
};

struct Gallery {
    selected: usize,
    views: Vec<Option<AnyView>>,
    focus: FocusHandle,
}

impl Gallery {
    fn new(selected: usize, window: &mut Window, cx: &mut App) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus);
        Self {
            selected,
            views: vec![None; pages::PAGES.len()],
            focus,
        }
    }

    fn view(&mut self, window: &mut Window, cx: &mut App) -> AnyView {
        let page = &pages::PAGES[self.selected];
        self.views[self.selected]
            .get_or_insert_with(|| (page.build)(window, cx))
            .clone()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page = &pages::PAGES[self.selected];
        let view = self.view(window, cx);
        let other = match theme.appearance {
            Appearance::Dark => "Light",
            Appearance::Light => "Dark",
        };

        let root = div()
            .size_full()
            .flex()
            .bg(theme.bg)
            .text_color(theme.text_primary)
            .font_family(theme.font_sans.clone())
            .line_height(relative(1.5));
        egpui::focus::root(root, &self.focus, cx)
            .child(
                div()
                    .id("pages")
                    .w(px(220.))
                    .h_full()
                    .flex_none()
                    .overflow_y_scroll()
                    .border_r_1()
                    .border_color(theme.border)
                    .bg(theme.surface)
                    .p_2()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .children(pages::PAGES.iter().enumerate().map(|(index, page)| {
                        let selected = index == self.selected;
                        div()
                            .id(SharedString::from(page.slug))
                            .px_2()
                            .py_1()
                            .rounded(theme.rounded_md())
                            .tw_text_sm()
                            .cursor_pointer()
                            .text_color(if selected {
                                theme.text_primary
                            } else {
                                theme.text_secondary
                            })
                            .when(selected, |item| item.bg(theme.surface_hover))
                            .hover(|item| item.bg(theme.surface_hover).text_color(theme.text_primary))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected = index;
                                cx.notify();
                            }))
                            .child(page.name)
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_between()
                            .px_8()
                            .py_4()
                            .border_b_1()
                            .border_color(theme.border)
                            .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child(page.name))
                            .child(
                                Button::new("appearance")
                                    .label(other)
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(|_, window, cx| {
                                        let next = match cx.theme().appearance {
                                            Appearance::Dark => Theme::light(),
                                            Appearance::Light => Theme::dark(),
                                        };
                                        cx.set_global(next);
                                        window.refresh();
                                    }),
                            ),
                    )
                    .child(
                        // A definite width: taffy 0.9 lays out the items of a flex container whose width is not known at
                        // the width it may take, before its `max_w` narrows it, and caches the height it found then (a
                        // `max_w` page's wrapped rows would be cut).
                        // The ground of easyui.site's Preview panel (`bg-[#F1F1F2] dark:bg-[#18181B]`), which the demos
                        // sit on there.
                        div()
                            .id("page")
                            .w_full()
                            .flex_1()
                            .bg(match theme.appearance {
                                Appearance::Dark => gpui::rgb(0x18181b),
                                Appearance::Light => gpui::rgb(0xf1f1f2),
                            })
                            .min_h_0()
                            .overflow_y_scroll()
                            .p_8()
                            .child(view),
                    ),
            )
    }
}

fn main() {
    let wanted = std::env::args().nth(1);
    let shot = std::env::var_os("EGPUI_SHOT").map(std::path::PathBuf::from);
    let theme = std::env::var("EGPUI_THEME").ok();
    let selected = wanted
        .and_then(|slug| pages::PAGES.iter().position(|page| page.slug == slug))
        .unwrap_or(0);
    Application::new()
        .with_assets(egpui::Assets)
        .with_http_client(std::sync::Arc::new(http::Curl))
        .run(move |cx: &mut App| {
            egpui::init(cx);
            match theme.as_deref() {
                Some("light") => cx.set_global(Theme::light()),
                Some("dark") => cx.set_global(Theme::dark()),
                _ => {}
            }
            let bounds = Bounds::centered(None, size(px(1200.), px(800.)), cx);
            let window = cx
                .open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    },
                    move |window, cx| cx.new(|cx| Gallery::new(selected, window, cx)),
                )
                .expect("open the window");
            if let Ok(steps) = std::env::var("EGPUI_SCRIPT") {
                shot::script(window.into(), &steps, cx);
            } else if let Some(path) = shot.clone() {
                shot::after_delay(window.into(), path, cx);
            }
            cx.activate(true);
        });
}
