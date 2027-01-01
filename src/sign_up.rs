// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Sign Up (<https://easyui.site/components/sign-up>): a registration card with name, email and password
//! checked on submit, a meter of the password's strength, a second password to match, terms to accept, social
//! buttons, and an error banner from the server.
//!
//! It is a view, as its fields are [`TextInput`]s:
//!
//! ```no_run
//! use egpui::SignUp;
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Page {
//!     sign_up: Entity<SignUp>,
//! }
//!
//! impl Page {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let sign_up = cx.new(|cx| {
//!             SignUp::new(window, cx)
//!                 .on_submit(|data, _, _| println!("{} ({})", data.name, data.email))
//!                 .on_sign_in_click(|_, _| println!("sign in"))
//!         });
//!         Self { sign_up }
//!     }
//! }
//! # impl Render for Page {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.sign_up.clone() }
//! # }
//! ```
//!
//! # Differences from EasyUI
//!
//! - `logo` and `termsText` are functions that build the element ([`SignUp::logo`], [`SignUp::terms_text`]);
//!   `logo={null}` is [`SignUp::without_logo`].
//! - The default terms' two links do nothing when clicked or when Enter is pressed on them (EasyUI's go to `#terms`
//!   and `#privacy` on the page: GPUI has no page to go to), and, as links in a label do, do not toggle the box. They
//!   are underlined right below the text: GPUI has no `underline-offset`.
//! - The glow at the card's top (`blur-2xl` of a gradient) is three blurred boxes of white over each other: GPUI cannot
//!   blur an element.
//! - The social buttons' logos are painted from their SVG paths.
//! - The page's `letter-spacing: -0.011em` is left out (the title's `tracking-tight` and the divider's
//!   `tracking-widest` are drawn by `text::TrackedText`), so texts are a little wider.
//! - Enter in a field submits, and does nothing while loading, as a browser does when the submit button is disabled.
//! - `className` is left out.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, ElementId, Entity, IntoElement, MouseButton, ParentElement, Render, SharedString, Styled,
    Subscription, Window, div, prelude::*, px, rgb,
};

pub use crate::auth_card::SocialProvider;
use crate::auth_card::{
    self, ElementBuilder, Handler, Logo, SocialHandler, card, error_banner, header, is_blank, is_email, js_length,
    secondary_action, social_buttons, submit_button,
};
use crate::focus::{focus_visible, is_focus_visible, keyed_focus};
use crate::form::{Checkbox, Input};
use crate::icon::{Icon, IconName};
use crate::motion;
use crate::motion::Tween;
use crate::overlay::child_id;
use crate::tailwind::WHITE;
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::ActiveTheme;
use crate::{Form, FormControl, FormItem, FormLabel, FormMessage};

/// What [`SignUp::on_submit`] gets: the fields as they are when submitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignUpFormData {
    /// The full name.
    pub name: String,
    /// The email address.
    pub email: String,
    /// The password.
    pub password: String,
    /// The password typed again (empty without [`SignUp::require_confirm_password`]).
    pub confirm_password: String,
    /// Whether the terms are accepted.
    pub agree_to_terms: bool,
}

type SubmitHandler = Rc<dyn Fn(&SignUpFormData, &mut Window, &mut App) + 'static>;

#[derive(Clone, Debug, Default)]
struct Errors {
    name: Option<SharedString>,
    email: Option<SharedString>,
    password: Option<SharedString>,
    confirm_password: Option<SharedString>,
    terms: Option<SharedString>,
}

impl Errors {
    fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.email.is_none()
            && self.password.is_none()
            && self.confirm_password.is_none()
            && self.terms.is_none()
    }
}

/// The strength meter's labels, for a score of 1 to 4.
const STRENGTH_LABELS: [&str; 4] = ["Weak", "Fair", "Good", "Strong"];
/// The bars' colors, from the first to the fourth.
const STRENGTH_COLORS: [u32; 4] = [0xff7a7a, 0xf59e0b, 0x38bdf8, 0x6ee7b7];

/// A point each for 8 characters or more, an uppercase letter, a digit, and anything else: 0 to 4.
fn password_strength(password: &str) -> usize {
    if password.is_empty() {
        return 0;
    }
    [
        js_length(password) >= 8,
        password.chars().any(|c| c.is_ascii_uppercase()),
        password.chars().any(|c| c.is_ascii_digit()),
        password.chars().any(|c| !c.is_ascii_alphanumeric()),
    ]
    .into_iter()
    .filter(|&point| point)
    .count()
}

/// A registration card. See the [module](self).
pub struct SignUp {
    title: SharedString,
    description: SharedString,
    logo: Logo,
    error: Option<SharedString>,
    is_loading: bool,
    on_submit: Option<SubmitHandler>,
    on_sign_in_click: Option<Handler>,
    show_social_sign_up: bool,
    on_social_sign_up: Option<SocialHandler>,
    require_confirm_password: bool,
    terms_text: Option<ElementBuilder>,
    sign_in_text: SharedString,
    name: Entity<TextInput>,
    email: Entity<TextInput>,
    password: Entity<TextInput>,
    confirm_password: Entity<TextInput>,
    agree_to_terms: bool,
    errors: Errors,
    _subscriptions: Vec<Subscription>,
}

impl SignUp {
    /// A card with EasyUI's texts and empty fields.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut field = |placeholder: &'static str, password: bool| {
            // Tab goes on to the root's `focus::tab`, which shows the next stop's outline as a key moved the focus.
            cx.new(|cx| {
                TextInput::new(window, cx)
                    .placeholder(placeholder)
                    .password(password)
                    .tab_navigation(false)
            })
        };
        let name = field("Jane Doe", false);
        let email = field("name@company.com", false);
        let password = field("At least 8 characters", true);
        let confirm_password = field("Re-enter your password", true);
        // Typing in a field takes its error away; the password's strength follows each change.
        let clear = |error: fn(&mut Errors) -> &mut Option<SharedString>| {
            move |this: &mut Self, _: Entity<TextInput>, event: &TextInputEvent, cx: &mut Context<Self>| {
                if *event == TextInputEvent::Change {
                    error(&mut this.errors).take();
                    cx.notify();
                }
            }
        };
        let subscriptions = vec![
            cx.subscribe(&name, clear(|errors| &mut errors.name)),
            cx.subscribe(&email, clear(|errors| &mut errors.email)),
            cx.subscribe(&password, clear(|errors| &mut errors.password)),
            cx.subscribe(&confirm_password, clear(|errors| &mut errors.confirm_password)),
        ];
        Self {
            title: "Create an account".into(),
            description: "Join EasyUI to access components and templates".into(),
            logo: Logo::Default,
            error: None,
            is_loading: false,
            on_submit: None,
            on_sign_in_click: None,
            show_social_sign_up: true,
            on_social_sign_up: None,
            require_confirm_password: true,
            terms_text: None,
            sign_in_text: "Already have an account? Sign in".into(),
            name,
            email,
            password,
            confirm_password,
            agree_to_terms: false,
            errors: Errors::default(),
            _subscriptions: subscriptions,
        }
    }

    /// The title (`'Create an account'`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The line below the title (`'Join EasyUI to access components and templates'`); an empty one shows none.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// The logo over the title, in place of EasyUI's Sparkles badge.
    pub fn logo(mut self, logo: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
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
    pub fn on_submit(mut self, handler: impl Fn(&SignUpFormData, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Shows the sign-in text under the form, which runs `handler`.
    pub fn on_sign_in_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_sign_in_click = Some(Rc::new(handler));
        self
    }

    /// Whether the GitHub and Google buttons show (`true`).
    pub fn show_social_sign_up(mut self, show: bool) -> Self {
        self.show_social_sign_up = show;
        self
    }

    /// Runs `handler` with the provider when a social button is pressed.
    pub fn on_social_sign_up(mut self, handler: impl Fn(&SocialProvider, &mut Window, &mut App) + 'static) -> Self {
        self.on_social_sign_up = Some(Rc::new(handler));
        self
    }

    /// Whether the password is typed twice and the two must match (`true`).
    pub fn require_confirm_password(mut self, require: bool) -> Self {
        self.require_confirm_password = require;
        self
    }

    /// The label of the terms' box, in place of EasyUI's text with its two links.
    pub fn terms_text(mut self, text: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.terms_text = Some(Rc::new(text));
        self
    }

    /// The sign-in text (`'Already have an account? Sign in'`).
    pub fn sign_in_text(mut self, text: impl Into<SharedString>) -> Self {
        self.sign_in_text = text.into();
        self
    }

    /// Checks the fields, shows their errors, and, if they pass, gives what to send to [`SignUp::on_submit`].
    fn validate(&mut self, cx: &mut Context<Self>) -> Option<(SignUpFormData, SubmitHandler)> {
        let value = |input: &Entity<TextInput>| input.read(cx).value().to_owned();
        let (name, email) = (value(&self.name), value(&self.email));
        let (password, confirm_password) = (value(&self.password), value(&self.confirm_password));
        let mut errors = Errors::default();
        let message = |text: &'static str| Some(SharedString::from(text));
        if is_blank(&name) {
            errors.name = message("Full name is required");
        }
        if is_blank(&email) {
            errors.email = message("Email address is required");
        } else if !is_email(&email) {
            errors.email = message("Please enter a valid email address");
        }
        if password.is_empty() {
            errors.password = message("Password is required");
        } else if js_length(&password) < 8 {
            errors.password = message("Password must be at least 8 characters");
        }
        if self.require_confirm_password {
            if confirm_password.is_empty() {
                errors.confirm_password = message("Please confirm your password");
            } else if confirm_password != password {
                errors.confirm_password = message("Passwords do not match");
            }
        }
        if !self.agree_to_terms {
            errors.terms = message("You must accept the terms and conditions");
        }
        let valid = errors.is_empty();
        self.errors = errors;
        cx.notify();
        if !valid {
            return None;
        }
        let data = SignUpFormData {
            name,
            email,
            password,
            confirm_password,
            agree_to_terms: self.agree_to_terms,
        };
        self.on_submit.clone().map(|handler| (data, handler))
    }
}

/// `space-y-1` below `pt-1.5`: four bars filled up to the score (`h-1`, each `transition-colors duration-200`), and the
/// score's label.
fn strength_meter(window: &mut Window, cx: &mut App, id: &ElementId, strength: usize) -> impl IntoElement {
    let theme = cx.theme().clone();
    let bars: Vec<_> = (1..=4)
        .map(|step| {
            let fill = motion::animate(
                window,
                cx,
                ElementId::NamedChild(Arc::new(id.clone()), format!("bar-{step}").into()),
                if strength >= step { 1. } else { 0. },
                Tween::tailwind(0.2),
            );
            div().flex_1().rounded_full().bg(motion::mix_css(
                theme.surface_hover,
                rgb(STRENGTH_COLORS[step - 1]),
                fill,
            ))
        })
        .collect();
    let label = strength
        .checked_sub(1)
        .and_then(|index| STRENGTH_LABELS.get(index))
        .copied()
        .unwrap_or("Weak");
    div()
        .pt(px(6.))
        .flex()
        .flex_col()
        .gap_1()
        .child(div().flex().gap_1().h_1().children(bars))
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .text_size(px(10.))
                .line_height(px(15.))
                .font_family(theme.font_mono.clone())
                .text_color(theme.text_subtle)
                .child("Strength")
                .child(div().text_color(theme.text_secondary).child(label)),
        )
}

/// EasyUI's `termsText`: "I agree to the Terms of Service and Privacy Policy", the two names links
/// (`text-text-primary underline underline-offset-2 hover:text-white`).
fn default_terms(window: &mut Window, cx: &mut App, id: &ElementId) -> AnyElement {
    let theme = cx.theme().clone();
    let mut link = |name: &'static str, text: &'static str| {
        // An `<a href>`: a tab stop, with the page's `:focus-visible` outline.
        let id = child_id(id, name);
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let focus_shown = is_focus_visible(&focus, window, cx);
        div()
            .id(id)
            .track_focus(&focus)
            .relative()
            .text_color(theme.text_primary)
            .underline()
            .cursor_pointer()
            .hover(|link| link.text_color(rgb(WHITE)))
            // A link in a label does not toggle its box; it takes the focus, which stopping the press keeps from it.
            .on_mouse_down(MouseButton::Left, {
                let focus = focus.clone();
                move |_, window, cx| {
                    window.focus(&focus, cx);
                    cx.stop_propagation();
                }
            })
            .child(text)
            .when(focus_shown, |link| {
                link.child(focus_visible(px(0.), theme.indicator_active))
            })
    };
    div()
        .flex()
        .flex_wrap()
        .child("I agree to the\u{a0}")
        .child(link("terms", "Terms of Service"))
        .child("\u{a0}and\u{a0}")
        .child(link("privacy", "Privacy Policy"))
        .into_any_element()
}

impl Render for SignUp {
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
        let banner = error_banner(window, cx, &key("sign-up"), self.error.as_ref());
        let password = self.password.read(cx).value().to_owned();
        let meter = if password.is_empty() {
            None
        } else {
            let strength = password_strength(&password);
            Some(strength_meter(window, cx, &key("sign-up-strength"), strength).into_any_element())
        };
        let terms = match &self.terms_text {
            Some(build) => build(window, cx),
            None => default_terms(window, cx, &key("sign-up-terms")),
        };
        let sign_in = self
            .on_sign_in_click
            .clone()
            .map(|handler| secondary_action(window, cx, key("sign-up-sign-in"), self.sign_in_text.clone(), handler));
        let field_error = |error: &Option<SharedString>| error.clone().unwrap_or_default();
        let item = |label: &'static str,
                    input: &Entity<TextInput>,
                    icon: IconName,
                    toggle: bool,
                    error: &Option<SharedString>,
                    message: &'static str,
                    meter: Option<AnyElement>| {
            FormItem::new()
                .child(FormLabel::new(label).required(true))
                .child(
                    FormControl::new().child(
                        Input::new(input)
                            .left_icon(Icon::new(icon).size(px(14.)))
                            .show_password_toggle(toggle)
                            .error(error.is_some()),
                    ),
                )
                .children(meter)
                .child(FormMessage::new(key(message)).error(field_error(error)))
        };

        let fields = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(item(
                "Full Name",
                &self.name,
                IconName::User,
                false,
                &self.errors.name,
                "sign-up-name-message",
                None,
            ))
            .child(item(
                "Email Address",
                &self.email,
                IconName::Mail,
                false,
                &self.errors.email,
                "sign-up-email-message",
                None,
            ))
            .child(item(
                "Password",
                &self.password,
                IconName::Lock,
                true,
                &self.errors.password,
                "sign-up-password-message",
                meter,
            ))
            .when(self.require_confirm_password, |fields| {
                fields.child(item(
                    "Confirm Password",
                    &self.confirm_password,
                    IconName::Lock,
                    true,
                    &self.errors.confirm_password,
                    "sign-up-confirm-message",
                    None,
                ))
            })
            .child(
                div()
                    .pt_1()
                    .flex()
                    .flex_col()
                    .child(
                        Checkbox::new(key("sign-up-terms-box"))
                            .label(terms)
                            .checked(self.agree_to_terms)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.agree_to_terms = *checked;
                                this.errors.terms = None;
                                cx.notify();
                            })),
                    )
                    .child(FormMessage::new(key("sign-up-terms-message")).error(field_error(&self.errors.terms))),
            )
            .child(div().w_full().mt_3().child(submit_button(
                key("sign-up-submit"),
                "Create Account",
                "Creating account...",
                loading,
                &theme,
                submit,
            )));

        card(sm, &theme)
            .child(header(logo, self.title.clone(), self.description.clone(), sm, &theme))
            .children(banner)
            .when(self.show_social_sign_up, |card| {
                card.child(social_buttons(
                    &key("sign-up-social"),
                    "Or sign up with email",
                    self.on_social_sign_up.clone(),
                    &theme,
                ))
            })
            .child(
                // `space-y-3.5`: one child, so that the form's own 16px gap does not apply.
                Form::new(key("sign-up-form"))
                    .on_submit(move |window, cx| {
                        if !loading {
                            form_submit(window, cx);
                        }
                    })
                    .child(fields),
            )
            .children(sign_in)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_strength_counts_its_four_points() {
        assert_eq!(password_strength(""), 0);
        assert_eq!(password_strength("abc"), 0);
        assert_eq!(password_strength("abcdefgh"), 1);
        assert_eq!(password_strength("Abcdefg1"), 3);
        assert_eq!(password_strength("Abcdef1!"), 4);
        // `[^A-Za-z0-9]` is anything but ASCII letters and digits.
        assert_eq!(password_strength("é"), 1);
    }
}
