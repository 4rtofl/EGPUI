// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, Button, ButtonSize, ButtonVariant, SignUp, SocialProvider};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};

use super::{page, row, section};
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SignUpPage::new(window, cx)).into()
}

struct SignUpPage {
    sign_up: Entity<SignUp>,
    /// What easyui.site's demo shows in an `alert()`.
    alert: Option<SharedString>,
    error: bool,
    loading: bool,
}

impl SignUpPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let page = cx.entity().downgrade();
        let alert = move |text: String| {
            let page = page.clone();
            move |cx: &mut App| {
                page.update(cx, |page, cx| {
                    page.alert = Some(text.into());
                    cx.notify();
                })
                .ok();
            }
        };
        let sign_up = cx.new(|cx| {
            let (on_submit, on_sign_in, on_social) = (alert.clone(), alert.clone(), alert);
            // easyui.site's demo (`sign-up.demo.tsx`).
            SignUp::new(window, cx)
                .on_submit(move |data, _, cx| on_submit(format!("Registration: {} ({})", data.name, data.email))(cx))
                .on_sign_in_click(move |_, cx| on_sign_in("Switch to sign in".into())(cx))
                .on_social_sign_up(move |provider, _, cx| {
                    let name = match provider {
                        SocialProvider::Github => "github",
                        _ => "google",
                    };
                    on_social(format!("Social sign up: {name}"))(cx)
                })
        });
        Self {
            sign_up,
            alert: None,
            error: false,
            loading: false,
        }
    }
}

impl Render for SignUpPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().text_secondary;
        let toggle = |id: &'static str, label: &'static str, on: bool| {
            Button::new(id).label(label).size(ButtonSize::Sm).variant(if on {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
        };
        page()
            .child(
                div()
                    .py_4()
                    .w_full()
                    .flex()
                    .justify_center()
                    .child(self.sign_up.clone()),
            )
            .children(
                self.alert
                    .clone()
                    .map(|alert| div().tw_text_sm().text_color(muted).child(format!("alert: {alert}"))),
            )
            .child(section(
                "The props the demo leaves out: error and isLoading",
                cx,
                row([
                    toggle("sign-up-error", "error", self.error).on_click(cx.listener(|this, _, _, cx| {
                        this.error = !this.error;
                        let error = this.error.then_some("An account with this email already exists.");
                        this.sign_up.update(cx, |sign_up, cx| sign_up.set_error(error, cx));
                        cx.notify();
                    })),
                    toggle("sign-up-loading", "isLoading", self.loading).on_click(cx.listener(|this, _, _, cx| {
                        this.loading = !this.loading;
                        let loading = this.loading;
                        this.sign_up
                            .update(cx, |sign_up, cx| sign_up.set_is_loading(loading, cx));
                        cx.notify();
                    })),
                ]),
            ))
    }
}
