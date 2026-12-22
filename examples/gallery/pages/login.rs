// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{ActiveTheme, Button, ButtonSize, ButtonVariant, Login, SocialProvider};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};

use super::{page, row, section};
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| LoginPage::new(window, cx)).into()
}

struct LoginPage {
    login: Entity<Login>,
    /// What easyui.site's demo shows in an `alert()`.
    alert: Option<SharedString>,
    error: bool,
    loading: bool,
}

impl LoginPage {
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
        let login = cx.new(|cx| {
            let (on_submit, on_forgot, on_sign_up, on_social) = (alert.clone(), alert.clone(), alert.clone(), alert);
            // easyui.site's demo (`login.demo.tsx`).
            Login::new(window, cx)
                .on_submit(move |data, _, cx| {
                    on_submit(format!(
                        "Login Attempt: {{\"email\":{:?},\"password\":{:?},\"rememberMe\":{}}}",
                        data.email, data.password, data.remember_me
                    ))(cx)
                })
                .on_forgot_password(move |_, cx| on_forgot("Forgot password action".into())(cx))
                .on_sign_up_click(move |_, cx| on_sign_up("Switch to sign up".into())(cx))
                .on_social_login(move |provider, _, cx| {
                    let name = match provider {
                        SocialProvider::Github => "github",
                        SocialProvider::Google => "google",
                        _ => "apple",
                    };
                    on_social(format!("SSO provider: {name}"))(cx)
                })
        });
        Self {
            login,
            alert: None,
            error: false,
            loading: false,
        }
    }
}

impl Render for LoginPage {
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
            .child(div().py_4().w_full().flex().justify_center().child(self.login.clone()))
            .children(
                self.alert
                    .clone()
                    .map(|alert| div().tw_text_sm().text_color(muted).child(format!("alert: {alert}"))),
            )
            .child(section(
                "The props the demo leaves out: error and isLoading",
                cx,
                row([
                    toggle("login-error", "error", self.error).on_click(cx.listener(|this, _, _, cx| {
                        this.error = !this.error;
                        let error = this.error.then_some("Invalid credentials. Please try again.");
                        this.login.update(cx, |login, cx| login.set_error(error, cx));
                        cx.notify();
                    })),
                    toggle("login-loading", "isLoading", self.loading).on_click(cx.listener(|this, _, _, cx| {
                        this.loading = !this.loading;
                        let loading = this.loading;
                        this.login.update(cx, |login, cx| login.set_is_loading(loading, cx));
                        cx.notify();
                    })),
                ]),
            ))
    }
}
