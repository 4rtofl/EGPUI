use egpui::TailwindText;
use egpui::focus::is_focus_visible;
use egpui::theme::shadow;
use egpui::{ActiveTheme, SpotlightSearch};
use gpui::{
    AnyView, App, ClickEvent, Context, Entity, FocusHandle, KeyDownEvent, Subscription, Window, black, div, prelude::*,
    px, white,
};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SpotlightSearchPage {
        search: cx.new(|cx| SpotlightSearch::new(window, cx)),
        open_focus: cx.focus_handle().tab_stop(true),
        open_key: false,
    })
    .into()
}

struct SpotlightSearchPage {
    search: Entity<SpotlightSearch>,
    /// The demo's `<button>`, which Tab stops at.
    open_focus: FocusHandle,
    /// Whether Enter or Space went down on the button: the Enter that picks an item comes up on it, as the dialog
    /// gives it the focus back, and does not open the search again.
    open_key: bool,
}

/// easyui.site's ⌘K listener (`App.tsx`), while the page is shown: kept in the page's element state, which GPUI
/// drops when the page is not drawn.
struct Shortcut(#[allow(dead_code)] Subscription);

impl Render for SpotlightSearchPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let search = self.search.clone();
        // ⌘K toggles the search, as easyui.site's own listener toggles its Spotlight Search.
        window.use_keyed_state("spotlight-search-shortcut", cx, move |_, cx| {
            Shortcut(cx.intercept_keystrokes(move |event, window, cx| {
                let keystroke = &event.keystroke;
                if keystroke.modifiers.secondary() && keystroke.key == "k" {
                    search.update(cx, |search, cx| {
                        let open = !search.is_open();
                        search.set_open(open, window, cx);
                    });
                }
            }))
        });

        let open = cx.listener(|this, event: &ClickEvent, window, cx| {
            let from_key = std::mem::take(&mut this.open_key);
            if event.is_keyboard() && !from_key {
                return;
            }
            this.search.update(cx, |search, cx| search.set_open(true, window, cx));
        });
        let ring = is_focus_visible(&self.open_focus, window, cx);

        // `SpotlightSearchShowcase` (`spotlight-search.demo.tsx`).
        div().flex().justify_center().child(
            div()
                .py_8()
                .w_full()
                .max_w(px(448.))
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .id("open-spotlight")
                        .track_focus(&self.open_focus)
                        .relative()
                        .px_4()
                        .py_2p5()
                        .rounded(theme.rounded_xl())
                        .bg(theme.surface)
                        .border_1()
                        .border_color(theme.border)
                        .hover(|button| button.bg(theme.surface_raised).border_color(theme.border_hover))
                        .shadow(vec![
                            shadow(0., 4., 6., -1., black().opacity(0.1)),
                            shadow(0., 2., 4., -2., black().opacity(0.1)),
                        ])
                        .flex()
                        .items_center()
                        .gap_3()
                        .tw_text_xs()
                        .font_family(theme.font_mono.clone())
                        .text_color(theme.text_primary)
                        .cursor_pointer()
                        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, _| {
                            let keystroke = &event.keystroke;
                            if !keystroke.modifiers.modified() && matches!(keystroke.key.as_str(), "enter" | "space") {
                                this.open_key = true;
                            }
                        }))
                        .on_click(open)
                        .child("Press")
                        .child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded(theme.rounded())
                                .bg(theme.surface_raised)
                                .border_1()
                                .border_color(theme.border)
                                .text_color(white())
                                .child("⌘K"),
                        )
                        .child("or click to open Spotlight Search")
                        // The page's `:focus-visible` outline: 2px of `--indicator-active`, 2px out.
                        .when(ring, |button| {
                            button.child(
                                div()
                                    .absolute()
                                    .top(px(-4.))
                                    .left(px(-4.))
                                    .right(px(-4.))
                                    .bottom(px(-4.))
                                    .rounded(theme.rounded_xl() + px(4.))
                                    .border_2()
                                    .border_color(theme.indicator_active),
                            )
                        }),
                )
                .child(
                    div()
                        .tw_text_xs()
                        .font_family(theme.font_mono.clone())
                        .text_color(theme.text_subtle)
                        .child("Keyboard-driven overlay with instant fuzzy filter and smooth spring highlight"),
                )
                .child(self.search.clone()),
        )
    }
}
