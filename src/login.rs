// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Login (<https://easyui.site/components/login>): a sign-in card with email and password checked on submit,
//! a remember-me box, social buttons, and an error banner from the server.
//!
//! It is a view, as its fields are [`TextInput`]s:
//!
//! ```no_run
//! use egpui::Login;
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Page {
//!     login: Entity<Login>,
//! }
//!
//! impl Page {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let login = cx.new(|cx| {
//!             Login::new(window, cx)
//!                 .on_submit(|data, _, _| println!("{}", data.email))
//!                 .on_forgot_password(|_, _| println!("forgot"))
//!         });
//!         Self { login }
//!     }
//! }
//! # impl Render for Page {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.login.clone() }
//! # }
//! ```
//!
//! While the parent waits for the server, it shows so with [`Login::set_is_loading`], and an answer that went wrong
//! with [`Login::set_error`].
//!
//! # Differences from EasyUI
//!
//! - `logo` is a function that builds the element ([`Login::logo`]); `logo={null}` is [`Login::without_logo`].
//! - The glow at the card's top (`blur-2xl` of a gradient) is three blurred boxes of white over each other: GPUI cannot
//!   blur an element.
//! - The social buttons' logos are painted from their SVG paths.
//! - The page's `letter-spacing: -0.011em` is left out (the title's `tracking-tight` and the divider's
//!   `tracking-widest` are drawn by `text::TrackedText`), so texts are a little wider.
//! - Enter in a field submits, and does nothing while loading, as a browser does when the submit button is disabled.
//! - `className` is left out.

use std::rc::Rc;

use gpui::{
    App, Context, ElementId, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Window,
    div, prelude::*, px,
};

pub use crate::auth_card::SocialProvider;
use crate::auth_card::{
    self, ElementBuilder, Handler, Logo, SocialHandler, card, error_banner, header, is_blank, is_email, js_length,
    secondary_action, social_buttons, submit_button, text_button,
};
use crate::form::{Checkbox, Input};
use crate::icon::{Icon, IconName};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::ActiveTheme;
use crate::{Form, FormControl, FormItem, FormLabel, FormMessage};

/// What [`Login::on_submit`] gets: the fields as they are when submitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoginFormData {
    /// The email field.
    pub email: String,
    /// The password field.
    pub password: String,
    /// The "Remember this device" box.
    pub remember_me: bool,
}

type SubmitHandler = Rc<dyn Fn(&LoginFormData, &mut Window, &mut App) + 'static>;

#[derive(Clone, Debug, Default)]
struct Errors {
    email: Option<SharedString>,
    password: Option<SharedString>,
}

/// A sign-in card. See the [module](self).
pub struct Login {
    title: SharedString,
    description: SharedString,
    logo: Logo,
    error: Option<SharedString>,
    is_loading: bool,
    on_submit: Option<SubmitHandler>,
    on_forgot_password: Option<Handler>,
    on_sign_up_click: Option<Handler>,
    show_social_logins: bool,
    on_social_login: Option<SocialHandler>,
    sign_up_text: SharedString,
    email: Entity<TextInput>,
    password: Entity<TextInput>,
    remember_me: bool,
    errors: Errors,
    _subscriptions: Vec<Subscription>,
}

impl Login {
    /// A card with EasyUI's texts and empty fields.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Tab goes on to the root's `focus::tab`, which shows the next stop's outline as a key moved the focus.
        let email = cx.new(|cx| {
            TextInput::new(window, cx)
                .placeholder("name@company.com")
                .tab_navigation(false)
        });
        let password = cx.new(|cx| {
            TextInput::new(window, cx)
                .placeholder("••••••••")
                .password(true)
                .tab_navigation(false)
        });
        // Typing in a field takes its error away.
        let subscriptions = vec![
            cx.subscribe(&email, |this, _, event: &TextInputEvent, cx| {
                if *event == TextInputEvent::Change && this.errors.email.take().is_some() {
                    cx.notify();
                }
            }),
            cx.subscribe(&password, |this, _, event: &TextInputEvent, cx| {
                if *event == TextInputEvent::Change && this.errors.password.take().is_some() {
                    cx.notify();
                }
            }),
        ];
        Self {
            title: "Welcome back".into(),
            description: "Sign in to access your EasyUI workspace".into(),
            logo: Logo::Default,
            error: None,
            is_loading: false,
            on_submit: None,
            on_forgot_password: None,
            on_sign_up_click: None,
            show_social_logins: true,
            on_social_login: None,
            sign_up_text: "Don't have an account? Sign up".into(),
            email,
            password,
            remember_me: false,
            errors: Errors::default(),
            _subscriptions: subscriptions,
        }
    }

    /// The title (`'Welcome back'`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The line below the title (`'Sign in to access your EasyUI workspace'`); an empty one shows none.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// The logo over the title, in place of EasyUI's Sparkles badge.
    pub fn logo(mut self, logo: impl Fn(&mut Window, &mut App) -> gpui::AnyElement + 'static) -> Self {
        self.logo = Logo::Custom(Rc::new(logo) as ElementBuilder);
        self
    }

    /// No logo (`logo={null}`).
    pub fn without_logo(mut self) -> Self {
        self.logo = Logo::None;
        self
    }

    /// The error banner's message (none at first).
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Changes the error banner's message: it opens, changes or closes.
    pub fn set_error(&mut self, error: Option<impl Into<SharedString>>, cx: &mut Context<Self>) {
        self.error = error.map(Into::into);
        cx.notify();
    }

    /// Whether it is submitting: the submit button spins and is disabled.
    pub fn is_loading(mut self, loading: bool) -> Self {
        self.is_loading = loading;
        self
    }

    /// Changes whether it is submitting.
    pub fn set_is_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.is_loading = loading;
        cx.notify();
    }

    /// Runs `handler` with the fields when they are submitted and pass the checks.
    pub fn on_submit(mut self, handler: impl Fn(&LoginFormData, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Shows "Forgot password?" beside the password's label, which runs `handler`.
    pub fn on_forgot_password(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_forgot_password = Some(Rc::new(handler));
        self
    }

    /// Shows the sign-up text under the form, which runs `handler`.
    pub fn on_sign_up_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_sign_up_click = Some(Rc::new(handler));
        self
    }

    /// Whether the GitHub and Google buttons show (`true`).
    pub fn show_social_logins(mut self, show: bool) -> Self {
        self.show_social_logins = show;
        self
    }

    /// Runs `handler` with the provider when a social button is pressed.
    pub fn on_social_login(mut self, handler: impl Fn(&SocialProvider, &mut Window, &mut App) + 'static) -> Self {
        self.on_social_login = Some(Rc::new(handler));
        self
    }

    /// The sign-up text (`"Don't have an account? Sign up"`).
    pub fn sign_up_text(mut self, text: impl Into<SharedString>) -> Self {
        self.sign_up_text = text.into();
        self
    }

    /// Checks the fields, shows their errors, and, if they pass, gives what to send to [`Login::on_submit`].
    fn validate(&mut self, cx: &mut Context<Self>) -> Option<(LoginFormData, SubmitHandler)> {
        let email = self.email.read(cx).value().to_owned();
        let password = self.password.read(cx).value().to_owned();
        let mut errors = Errors::default();
        if is_blank(&email) {
            errors.email = Some("Email is required".into());
        } else if !is_email(&email) {
            errors.email = Some("Please enter a valid email address".into());
        }
        if password.is_empty() {
            errors.password = Some("Password is required".into());
        } else if js_length(&password) < 6 {
            errors.password = Some("Password must be at least 6 characters".into());
        }
        let valid = errors.email.is_none() && errors.password.is_none();
        self.errors = errors;
        cx.notify();
        if !valid {
            return None;
        }
        let data = LoginFormData {
            email,
            password,
            remember_me: self.remember_me,
        };
        self.on_submit.clone().map(|handler| (data, handler))
    }
}

impl Render for Login {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let sm = auth_card::is_sm(window);
        let id = cx.entity_id().as_u64() as usize;
        let key = |name: &'static str| ElementId::from((name, id));

        let this = cx.entity().downgrade();
        let submit: Handler = Rc::new(move |window, cx| {
            // The handler runs after the update, so that it may update this card.
            if let Ok(Some((data, handler))) = this.update(cx, |this, cx| this.validate(cx)) {
                handler(&data, window, cx);
            }
        });
        let loading = self.is_loading;
        let form_submit = submit.clone();

        let logo = self.logo.build(window, cx);
        let banner = error_banner(window, cx, &key("login"), self.error.as_ref());
        let forgot = self.on_forgot_password.clone().map(|handler| {
            text_button(
                window,
                cx,
                key("login-forgot"),
                "Forgot password?".into(),
                11.,
                16.5,
                handler,
            )
        });
        let sign_up = self
            .on_sign_up_click
            .clone()
            .map(|handler| secondary_action(window, cx, key("login-sign-up"), self.sign_up_text.clone(), handler));
        let field_error = |error: &Option<SharedString>| error.clone().unwrap_or_default();

        card(sm, &theme)
            .child(header(logo, self.title.clone(), self.description.clone(), sm, &theme))
            .children(banner)
            .when(self.show_social_logins, |card| {
                card.child(social_buttons(
                    &key("login-social"),
                    "Or continue with",
                    self.on_social_login.clone(),
                    &theme,
                ))
            })
            .child(
                Form::new(key("login-form"))
                    .on_submit(move |window, cx| {
                        if !loading {
                            form_submit(window, cx);
                        }
                    })
                    .child(
                        FormItem::new()
                            .child(FormLabel::new("Email").required(true))
                            .child(
                                FormControl::new().child(
                                    Input::new(&self.email)
                                        .left_icon(Icon::new(IconName::Mail).size(px(14.)))
                                        .error(self.errors.email.is_some()),
                                ),
                            )
                            .child(FormMessage::new(key("login-email-message")).error(field_error(&self.errors.email))),
                    )
                    .child(
                        FormItem::new()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(FormLabel::new("Password").required(true))
                                    .children(forgot),
                            )
                            .child(
                                FormControl::new().child(
                                    Input::new(&self.password)
                                        .left_icon(Icon::new(IconName::Lock).size(px(14.)))
                                        .show_password_toggle(true)
                                        .error(self.errors.password.is_some()),
                                ),
                            )
                            .child(
                                FormMessage::new(key("login-password-message"))
                                    .error(field_error(&self.errors.password)),
                            ),
                    )
                    .child(
                        div().pt_1().child(
                            Checkbox::new(key("login-remember"))
                                .label("Remember this device")
                                .checked(self.remember_me)
                                .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                    this.remember_me = *checked;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(div().w_full().mt_2().child(submit_button(
                        key("login-submit"),
                        "Sign In",
                        "Authenticating...",
                        loading,
                        &theme,
                        submit,
                    ))),
            )
            .children(sign_up)
    }
}
