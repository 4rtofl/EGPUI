// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Waitlist Card (<https://easyui.site/components/waitlist-card>): an early-access pass on a lanyard, with a
//! name, an email and the terms checked on submit, and a confirmation that takes the form's place.
//!
//! It is a view, as its fields are [`TextInput`]s:
//!
//! ```no_run
//! use egpui::WaitlistCard;
//! use gpui::{Context, Entity, Task, Window, prelude::*};
//!
//! struct Page {
//!     waitlist: Entity<WaitlistCard>,
//! }
//!
//! impl Page {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let waitlist = cx.new(|cx| {
//!             WaitlistCard::new(window, cx).on_submit(|values, _, _| {
//!                 println!("{} {}", values.full_name, values.email);
//!                 // Or a task that ends when the server has answered: the button spins until then.
//!                 Task::ready(Ok(()))
//!             })
//!         });
//!         Self { waitlist }
//!     }
//! }
//! # impl Render for Page {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.waitlist.clone() }
//! # }
//! ```
//!
//! # Differences from EasyUI
//!
//! - `onSubmit`'s promise is a [`Task`]: one that ends in an error shows "Something went wrong. Please try again.".
//! - The lanyard is painted from its paths. The ribbon's `filter: drop-shadow` is a picture of the blurred ribbon,
//!   which stays still while the ribbon turns by its 0.6°.
//! - The submit button's `scale` as it is pressed changes its ground and the size of its label.
//! - The page's `letter-spacing: -0.011em` is left out, so texts are a little wider (`tracking-*` is drawn).
//! - Enter clicks a button as it comes up, where a browser does as it goes down.
//! - `className`, `autoComplete`, the `aria-*` attributes and `prefers-reduced-motion` are left out.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, BoxShadow, Context, Corners, Div, ElementId, Entity, FontWeight,
    HighlightStyle, Hsla, IntoElement, KeyboardButton, MouseButton, ParentElement, Pixels, Render, RenderImage, Result,
    SharedString, Styled, StyledText, Subscription, Task, Window, black, canvas, div, percentage, point, prelude::*,
    px, relative, rgb, size, transparent_black, white,
};

use crate::auth_card::{is_email, is_sm};
use crate::canvas_2d::{clip_convex, svg_image};
use crate::focus::{self, accepts_click, clicked_by, is_focus_visible, keyed_focus, outline, outline_with_border};
use crate::form::Form;
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::pointer::Pointer;
use crate::pressable::{TAP_KEYS, child_id, key_press, scaled, track_key_press};
use crate::svg_path;
use crate::tailwind::{
    NEUTRAL_50, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_800, NEUTRAL_900, NEUTRAL_950,
    ROSE_400, ROSE_600, TailwindShadow, TailwindText,
};
use crate::text::{TrackedText, baseline};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::{ActiveTheme, shadow};
use crate::vector::{self, Affine, Linear, P, Paint};

/// Tailwind's `tracking-tight`, in em: the headings.
const TIGHT: f32 = -0.025;
/// `tracking-[-0.01em]`: the fields' labels.
const LABEL_TRACKING: f32 = -0.01;

/// What [`WaitlistCard::on_submit`] gets: the fields, trimmed, once they pass the checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitlistFormValues {
    /// The name.
    pub full_name: String,
    /// The email.
    pub email: String,
    /// The terms, always accepted when submitted.
    pub accepted_terms: bool,
}

/// Which colors a [`WaitlistCard`] uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum WaitlistCardTheme {
    /// The app's theme.
    #[default]
    Auto,
    /// Light, whatever the app's theme.
    Light,
    /// Dark, whatever the app's theme.
    Dark,
}

type SubmitHandler = Rc<dyn Fn(&WaitlistFormValues, &mut Window, &mut App) -> Task<Result<()>> + 'static>;

/// What the card holds: `AnimatePresence mode="wait"` draws one until it has left, then the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Form,
    Confirmed,
}

impl Stage {
    /// `transition={{ duration }}`, which framer-motion eases by its `easeOut` (measured frame by frame on
    /// easyui.site).
    fn transition(self) -> Tween {
        let duration = match self {
            Stage::Form => 0.18,
            Stage::Confirmed => 0.2,
        };
        Tween::new(duration, Easing::EASE_OUT)
    }

    fn name(self) -> &'static str {
        match self {
            Stage::Form => "form",
            Stage::Confirmed => "confirmed",
        }
    }
}

/// An early-access pass with a waitlist form. See the [module](self).
pub struct WaitlistCard {
    title: SharedString,
    description: SharedString,
    name_placeholder: SharedString,
    email_placeholder: SharedString,
    terms_label: SharedString,
    submit_label: SharedString,
    contact_email: SharedString,
    accent_color: Hsla,
    show_lanyard: bool,
    on_submit: Option<SubmitHandler>,
    theme: WaitlistCardTheme,

    full_name: Entity<TextInput>,
    email: Entity<TextInput>,
    accepted_terms: bool,
    error: Option<SharedString>,
    submitting: bool,
    submitted: Option<WaitlistFormValues>,
    /// What was submitted last, which the confirmation keeps showing while it leaves.
    confirmed: Option<WaitlistFormValues>,
    pending: Option<Task<()>>,
    /// What is drawn: the stage before the wanted one while it leaves.
    stage: Stage,
    /// Whether the stage has changed: the first one is drawn without entering (`initial={false}`).
    changed: bool,
    /// The ribbon's blurred shadow, once painted.
    ribbon_shadow: Option<Arc<RenderImage>>,
    _subscriptions: [Subscription; 2],
}

impl WaitlistCard {
    /// A card with EasyUI's texts and empty fields.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let full_name = cx.new(|cx| TextInput::new(window, cx));
        let email = cx.new(|cx| TextInput::new(window, cx));
        let subscriptions = [&full_name, &email].map(|input| {
            cx.subscribe(input, |this, _, event: &TextInputEvent, cx| {
                if *event == TextInputEvent::Change && this.error.take().is_some() {
                    cx.notify();
                }
            })
        });
        Self {
            title: "Join the waitlist".into(),
            description: "Streamline your workflow, automate repetitive tasks, and unlock early access. Join the \
                          waitlist to reserve your spot."
                .into(),
            name_placeholder: "Alex Morgan".into(),
            email_placeholder: "alex@company.com".into(),
            terms_label: "Confirm that I read and agreed to the terms and conditions".into(),
            submit_label: "Join Waitlist".into(),
            contact_email: "hello@easyui.site".into(),
            accent_color: rgb(0x2c24ff).into(),
            show_lanyard: true,
            on_submit: None,
            theme: WaitlistCardTheme::Auto,
            full_name,
            email,
            accepted_terms: false,
            error: None,
            submitting: false,
            submitted: None,
            confirmed: None,
            pending: None,
            stage: Stage::Form,
            changed: false,
            ribbon_shadow: None,
            _subscriptions: subscriptions,
        }
    }

    /// The heading (`"Join the waitlist"`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The paragraph below the heading.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// The placeholder of the name's field (`"Alex Morgan"`).
    pub fn name_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.name_placeholder = placeholder.into();
        self
    }

    /// The placeholder of the email's field (`"alex@company.com"`).
    pub fn email_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.email_placeholder = placeholder.into();
        self
    }

    /// The label of the terms' checkbox.
    pub fn terms_label(mut self, label: impl Into<SharedString>) -> Self {
        self.terms_label = label.into();
        self
    }

    /// The label of the submit button (`"Join Waitlist"`).
    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.submit_label = label.into();
        self
    }

    /// The address the footer links to (`"hello@easyui.site"`); an empty one shows no footer.
    pub fn contact_email(mut self, email: impl Into<SharedString>) -> Self {
        self.contact_email = email.into();
        self
    }

    /// The color of the lanyard, the checked box and the submit button (`#2C24FF`).
    pub fn accent_color(mut self, color: impl Into<Hsla>) -> Self {
        self.accent_color = color.into();
        self
    }

    /// Whether the lanyard and the slot it goes through show (`true`).
    pub fn show_lanyard(mut self, show: bool) -> Self {
        self.show_lanyard = show;
        self
    }

    /// Runs `handler` with the fields once they pass the checks. The button spins until its task ends: with `Ok`, the
    /// confirmation takes the form's place; with an error, the form says that something went wrong.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&WaitlistFormValues, &mut Window, &mut App) -> Task<Result<()>> + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// The colors: the app's theme ([`WaitlistCardTheme::Auto`]), or light or dark whatever it is.
    pub fn theme(mut self, theme: WaitlistCardTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The first check the fields fail, or what to submit.
    fn validate(&self, cx: &App) -> Result<WaitlistFormValues, &'static str> {
        let full_name = self.full_name.read(cx).value().trim();
        let email = self.email.read(cx).value().trim();
        if full_name.is_empty() {
            return Err("Please enter your full name.");
        }
        if !is_email(email) {
            return Err("Please enter a valid email address.");
        }
        if !self.accepted_terms {
            return Err("Please confirm that you agree to the terms and conditions.");
        }
        Ok(WaitlistFormValues {
            full_name: full_name.to_owned(),
            email: email.to_owned(),
            accepted_terms: true,
        })
    }

    /// Checks the fields and shows what is wrong, or starts submitting them. The app's handler runs outside this
    /// view's update, so that it may update the view.
    fn submit(this: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let started = this.update(cx, |this, cx| {
            if this.submitting || this.submitted.is_some() {
                return None;
            }
            cx.notify();
            match this.validate(cx) {
                Err(error) => {
                    this.error = Some(error.into());
                    None
                }
                Ok(values) => {
                    this.error = None;
                    this.submitting = true;
                    Some((values, this.on_submit.clone()))
                }
            }
        });
        let Some((values, handler)) = started else {
            return;
        };
        let Some(handler) = handler else {
            this.update(cx, |this, cx| this.finish(values, Ok(()), cx));
            return;
        };
        let task = handler(&values, window, cx);
        this.update(cx, |this, cx| {
            this.pending = Some(cx.spawn(async move |this, cx| {
                let result = task.await;
                this.update(cx, |this, cx| this.finish(values, result, cx)).ok();
            }));
        });
    }

    fn finish(&mut self, values: WaitlistFormValues, result: Result<()>, cx: &mut Context<Self>) {
        self.submitting = false;
        match result {
            Ok(()) => {
                self.confirmed = Some(values.clone());
                self.submitted = Some(values);
            }
            Err(_) => self.error = Some("Something went wrong. Please try again.".into()),
        }
        cx.notify();
    }

    /// "Register another email": back to an empty form.
    fn reset(&mut self, cx: &mut Context<Self>) {
        self.submitted = None;
        self.full_name.update(cx, |input, cx| input.clear(cx));
        self.email.update(cx, |input, cx| input.clear(cx));
        self.accepted_terms = false;
        cx.notify();
    }

    fn toggle_terms(&mut self, cx: &mut Context<Self>) {
        self.accepted_terms = !self.accepted_terms;
        self.error = None;
        cx.notify();
    }

    /// A label over the box of `input` (`mt-1.5 h-[42px] w-full rounded-[10px] border px-3.5`).
    fn field(
        label: &'static str,
        input: &Entity<TextInput>,
        placeholder: &SharedString,
        colors: &Colors,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        input.update(cx, |input, cx| {
            input.set_placeholder_color(colors.placeholder);
            if input.placeholder_text() != placeholder {
                input.set_placeholder(placeholder.clone(), cx);
            }
        });
        let id = ("waitlist-field", input.entity_id());
        let focused = input.read(cx).is_focused(window);
        // `transition-colors`.
        let bg = motion::transition_color(
            window,
            cx,
            (ElementId::from(id), "bg"),
            if focused { colors.field_focus } else { colors.field },
            Tween::TAILWIND,
        );
        let border = motion::transition_color(
            window,
            cx,
            (ElementId::from(id), "border"),
            if focused {
                colors.field_border_focus
            } else {
                colors.field_border
            },
            Tween::TAILWIND,
        );
        let (label_input, box_input) = (input.clone(), input.clone());
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(12.5))
                    .line_height(relative(1.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.label)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        window.prevent_default();
                        label_input.update(cx, |input, cx| input.focus(window, cx));
                    })
                    .child(TrackedText::new(label, LABEL_TRACKING)),
            )
            .child(
                div()
                    .id(id)
                    .relative()
                    .mt(px(6.))
                    .h(px(42.))
                    .w_full()
                    .px_3p5()
                    .flex()
                    .items_center()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_size(px(13.5))
                    .line_height(relative(1.5))
                    .text_color(colors.text)
                    .cursor_text()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        box_input.update(cx, |input, cx| input.focus(window, cx))
                    })
                    .child(div().flex_1().min_w_0().child(input.clone()))
                    .when(focused, |field| {
                        field.child(outline_with_border(px(9.), 1., 2., 0., colors.field_ring))
                    }),
            )
    }

    /// The `role="checkbox"` button and its label.
    fn terms(&self, id: &ElementId, colors: &Colors, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = child_id(id, "terms");
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let focus_shown = is_focus_visible(&focus, window, cx);
        let (bg, border) = if self.accepted_terms {
            (self.accent_color, transparent_black())
        } else {
            (colors.unchecked, colors.unchecked_border)
        };
        let bg = motion::transition_color(window, cx, child_id(&id, "bg"), bg, Tween::TAILWIND);
        let border = motion::transition_color(window, cx, child_id(&id, "border"), border, Tween::TAILWIND);
        let (click_focus, label_focus) = (focus.clone(), focus.clone());
        div()
            .mt_4()
            .w_full()
            .flex()
            .items_start()
            .gap_2p5()
            .child(
                div()
                    .id(id.clone())
                    .track_focus(&focus)
                    .relative()
                    .mt_0p5()
                    .flex_none()
                    .size_4()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, event, _, cx| {
                        if accepts_click(&click_focus, event, cx) {
                            this.toggle_terms(cx);
                        }
                    }))
                    .when(self.accepted_terms, |button| {
                        button.child(
                            Icon::new(IconName::Check)
                                .size(px(12.))
                                .stroke_width(2.5)
                                .color(white()),
                        )
                    })
                    .when(focus_shown, |button| {
                        button.child(outline_with_border(px(4.), 1., 2., 0., colors.terms_ring))
                    }),
            )
            .child(
                div()
                    .id(child_id(&id, "label"))
                    .min_w_0()
                    .flex_1()
                    .text_size(px(12.))
                    .line_height(relative(1.375))
                    .text_color(colors.muted)
                    .cursor_pointer()
                    // `<label htmlFor>`: it focuses the button and clicks it.
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.focus(&label_focus, cx);
                        this.toggle_terms(cx);
                    }))
                    .child(self.terms_label.clone()),
            )
            .into_any_element()
    }

    /// The submit button, spinning while `submitting`.
    fn submit_button(
        &self,
        id: &ElementId,
        submitting: bool,
        colors: &Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = child_id(id, "submit");
        let enabled = !submitting;
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), enabled);
        if !enabled && focus.is_focused(window) {
            focus::leave(window, cx);
        }
        let focus_shown = enabled && is_focus_visible(&focus, window, cx);
        let pointer = Pointer::of(window, cx, &id);
        let held = key_press(window, cx, &id, "held", &focus);
        let pressed = enabled && (pointer.pressed || *held.read(cx));
        let scale = motion::animate(
            window,
            cx,
            child_id(&id, "scale"),
            if pressed { 0.985 } else { 1. },
            Spring::new(400., 28., 1.),
        );
        // `transition-opacity hover:opacity-95 disabled:opacity-65`.
        let opacity = motion::animate(
            window,
            cx,
            child_id(&id, "opacity"),
            match (enabled, pointer.hovered) {
                (false, _) => 0.65,
                (true, true) => 0.95,
                (true, false) => 1.,
            },
            Tween::TAILWIND,
        );
        let radius = px(10.);
        let click_focus = focus.clone();
        let this = cx.entity();
        let button = div()
            .id(id.clone())
            .relative()
            .mt_4()
            .h(px(44.))
            .w_full()
            .px_4()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .text_size(px(13.5) * scale)
            .line_height(relative(1.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(white())
            .opacity(opacity)
            .child(
                scaled(scale)
                    .rounded(radius * scale)
                    .bg(self.accent_color)
                    .tw_shadow_sm(),
            )
            .map(|button| {
                if submitting {
                    button
                        .child(div().relative().flex_none().size_4().with_animation(
                            child_id(&id, "spin"),
                            // `animate-spin`: a turn a second.
                            Animation::new(Duration::from_secs(1)).repeat(),
                            |spinner, turn| {
                                spinner.child(
                                    Icon::new(IconName::LoaderCircle)
                                        .size(px(16.))
                                        .color(white())
                                        .rotate(percentage(turn)),
                                )
                            },
                        ))
                        .child(div().relative().child("Joining..."))
                } else {
                    button.child(div().relative().child(self.submit_label.clone()))
                }
            })
            .when(focus_shown, |button| {
                button.child(outline(radius, 2., 0., colors.submit_ring))
            });
        let button = pointer.track(button);
        if enabled {
            track_key_press(button.track_focus(&focus), &held, TAP_KEYS)
                .cursor_pointer()
                .on_click(move |event, window, cx| {
                    if accepts_click(&click_focus, event, cx) {
                        Self::submit(&this, window, cx);
                    }
                })
                .into_any_element()
        } else {
            button.cursor_not_allowed().into_any_element()
        }
    }

    /// "For inquiries, contact us at" and the address, which opens a mail to it.
    fn footer(&self, id: &ElementId, colors: &Colors, window: &mut Window, cx: &mut App) -> AnyElement {
        let id = child_id(id, "contact");
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let focus_shown = is_focus_visible(&focus, window, cx);
        let pointer = Pointer::of(window, cx, &id);
        let color = motion::transition_color(
            window,
            cx,
            child_id(&id, "color"),
            if pointer.hovered {
                colors.link_hover
            } else {
                colors.muted
            },
            Tween::TAILWIND,
        );
        let address = self.contact_email.clone();
        let click_focus = focus.clone();
        div()
            .mt_6()
            .w_full()
            .flex()
            .flex_wrap()
            .justify_center()
            .text_size(px(11.5))
            .line_height(relative(1.5))
            .text_color(colors.footer)
            .child("For inquiries, contact us at\u{a0}")
            .child(
                pointer
                    .track(div().id(id))
                    .track_focus(&focus)
                    .cursor_pointer()
                    .text_color(color)
                    .on_click(move |event, _, cx| {
                        // A browser follows a link on Enter, not on Space.
                        if clicked_by(event, KeyboardButton::Enter) && accepts_click(&click_focus, event, cx) {
                            cx.open_url(&format!("mailto:{address}"));
                        }
                    })
                    .child(underlined(self.contact_email.clone(), 11.5, 17.25, 2., color))
                    .when(focus_shown, |link| {
                        // The inline box of the text is its ascent and descent high, 15px in the line of 17.25px.
                        link.child(
                            div()
                                .absolute()
                                .top(px(1.))
                                .left_0()
                                .right_0()
                                .h(px(15.))
                                .child(outline(px(4.), 2., 0., colors.link_ring)),
                        )
                    }),
            )
            .into_any_element()
    }

    fn form(
        &self,
        id: &ElementId,
        leaving: bool,
        colors: &Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // React draws the form that leaves as it was drawn last, which is while it was submitting.
        let submitting = self.submitting || leaving;
        let this = cx.entity();
        let terms = self.terms(id, colors, window, cx);
        let submit = self.submit_button(id, submitting, colors, window, cx);
        let content = div()
            .w_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(23.))
                    .line_height(relative(1.25))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.heading)
                    .child(TrackedText::new(self.title.clone(), TIGHT).wrap()),
            )
            .child(
                div()
                    .mt_2()
                    .text_size(px(12.5))
                    .line_height(relative(1.625))
                    .text_color(colors.muted)
                    .child(self.description.clone()),
            )
            .child(Self::field("Full Name", &self.full_name, &self.name_placeholder, colors, window, cx).mt_5())
            .child(
                Self::field(
                    "Email Address",
                    &self.email,
                    &self.email_placeholder,
                    colors,
                    window,
                    cx,
                )
                .mt_4(),
            )
            .child(terms)
            .children(self.error.clone().map(|error| {
                div()
                    .mt_3()
                    .text_size(px(12.))
                    .line_height(relative(1.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.error)
                    .child(error)
            }))
            .child(submit)
            .when(!self.contact_email.is_empty(), |form| {
                form.child(self.footer(id, colors, window, cx))
            });
        // Enter in a field submits as a click on the button does, and does nothing while the button is disabled.
        Form::new(child_id(id, "form"))
            .on_submit(move |window, cx| {
                if !leaving {
                    Self::submit(&this, window, cx);
                }
            })
            .child(content)
            .into_any_element()
    }

    fn confirmation(
        &self,
        id: &ElementId,
        colors: &Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let values = self.confirmed.as_ref()?;
        let theme = cx.theme().clone();
        let id = child_id(id, "register");
        let focus = keyed_focus(window, cx, child_id(&id, "focus"), true);
        let focus_shown = is_focus_visible(&focus, window, cx);
        let click_focus = focus.clone();
        let row = |label: &'static str, value: SharedString, color: Hsla| {
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(div().text_color(colors.muted).child(label))
                .child(
                    div()
                        .min_w_0()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color)
                        .child(value),
                )
        };
        let lead = "Early access confirmation sent to ";
        let sent = format!("{lead}{}.", values.email);
        let address = lead.len()..sent.len() - 1;
        Some(
            div()
                .w_full()
                .py_4()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .size_11()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(self.accent_color)
                        .tw_shadow_sm()
                        .child(Icon::new(IconName::Check).size(px(20.)).color(white())),
                )
                .child(
                    div()
                        .mt_4()
                        .text_size(px(21.))
                        .line_height(relative(1.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.heading)
                        .child(TrackedText::new("You're on the list", TIGHT)),
                )
                .child(
                    div()
                        .mt(px(6.))
                        .w_full()
                        .text_center()
                        .text_size(px(13.))
                        .line_height(relative(1.625))
                        .text_color(colors.muted)
                        .child(StyledText::new(sent).with_highlights([(
                            address,
                            HighlightStyle {
                                color: Some(colors.label),
                                font_weight: Some(FontWeight::MEDIUM),
                                ..Default::default()
                            },
                        )])),
                )
                .child(
                    div()
                        .mt_5()
                        .w_full()
                        .rounded(theme.rounded_xl())
                        .border_1()
                        .border_color(colors.panel_border)
                        .bg(colors.panel)
                        .px_4()
                        .py_3()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .tw_text_xs()
                        .child(row("Pass Holder", values.full_name.clone().into(), colors.heading))
                        .child(row("Access Tier", "Priority Wave".into(), self.accent_color)),
                )
                .child(
                    // The button is inline in a line of the card's text, half a pixel taller than it.
                    div().mt_5().h(px(20.5)).child(
                        div()
                            .id(id)
                            .track_focus(&focus)
                            .relative()
                            .px_1()
                            .py_0p5()
                            .rounded(theme.rounded())
                            .cursor_pointer()
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(colors.muted)
                            .on_click(cx.listener(move |this, event, _, cx| {
                                if accepts_click(&click_focus, event, cx) {
                                    this.reset(cx);
                                }
                            }))
                            .child(underlined("Register another email".into(), 12., 16., 4., colors.muted))
                            .when(focus_shown, |button| {
                                button.child(outline(theme.rounded(), 2., 0., colors.link_ring))
                            }),
                    ),
                )
                .into_any_element(),
        )
    }

    /// The stage drawn now with its progress from 0 (gone) to 1 (shown), and whether it is leaving.
    fn step(&mut self, id: &ElementId, window: &mut Window, cx: &mut App) -> (Stage, f32, bool) {
        let wanted = if self.submitted.is_some() {
            Stage::Confirmed
        } else {
            Stage::Form
        };
        let mut presence = |stage: Stage, shown: bool, initial: bool| {
            let key = child_id(id, stage.name());
            motion::presence_with_initial(window, cx, key, shown, initial, stage.transition())
        };
        if self.stage != wanted {
            if let Some(progress) = presence(self.stage, false, true) {
                return (self.stage, progress, true);
            }
            self.stage = wanted;
            self.changed = true;
        }
        let progress = presence(self.stage, true, self.changed).unwrap_or(0.);
        (self.stage, progress, false)
    }
}

/// One line of text with CSS's `underline` and `underline-offset-[<offset>px]`, which GPUI's underline has not: a
/// line of 1px, `offset` below the baseline.
fn underlined(text: SharedString, size: f32, line_height: f32, offset: f32, color: Hsla) -> Div {
    div().relative().flex_none().child(text).child(
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(baseline(size, line_height) + offset))
            .h(px(1.))
            .bg(color),
    )
}

/// The colors of the card, light or dark, and those that follow the app's theme even where [`WaitlistCard::theme`]
/// says otherwise (Tailwind's `dark:` in EasyUI's classes).
struct Colors {
    surface: Hsla,
    border: Hsla,
    shadow: Hsla,
    /// The shadow's offset and blur.
    shadow_at: (f32, f32),
    slot: Hsla,
    slot_border: Hsla,
    heading: Hsla,
    text: Hsla,
    label: Hsla,
    muted: Hsla,
    footer: Hsla,
    field: Hsla,
    field_focus: Hsla,
    field_border: Hsla,
    field_border_focus: Hsla,
    placeholder: Hsla,
    unchecked: Hsla,
    unchecked_border: Hsla,
    panel: Hsla,
    panel_border: Hsla,
    error: Hsla,
    link_hover: Hsla,
    link_ring: Hsla,
    field_ring: Hsla,
    terms_ring: Hsla,
    submit_ring: Hsla,
}

impl Colors {
    fn new(theme: WaitlistCardTheme, app_dark: bool) -> Self {
        let hex = |color: u32| -> Hsla { rgb(color).into() };
        let ring = |light: f32, dark: f32| {
            if app_dark {
                white().opacity(dark)
            } else {
                hex(NEUTRAL_400).opacity(light)
            }
        };
        let dark = match theme {
            WaitlistCardTheme::Auto => app_dark,
            WaitlistCardTheme::Light => false,
            WaitlistCardTheme::Dark => true,
        };
        let pick = |light: Hsla, on_dark: Hsla| if dark { on_dark } else { light };
        let app = |light: u32, on_dark: u32| hex(if app_dark { on_dark } else { light });
        Self {
            surface: pick(white(), hex(0x161618)),
            border: pick(hex(NEUTRAL_200).opacity(0.9), white().opacity(0.08)),
            shadow: black().opacity(if dark { 0.72 } else { 0.14 }),
            shadow_at: if dark { (22., 48.) } else { (14., 36.) },
            slot: pick(hex(NEUTRAL_100), hex(0x09090b)),
            slot_border: pick(hex(NEUTRAL_200), white().opacity(0.08)),
            heading: pick(hex(NEUTRAL_950), white()),
            text: pick(hex(NEUTRAL_900), hex(NEUTRAL_100)),
            label: pick(hex(NEUTRAL_800), hex(NEUTRAL_200)),
            muted: pick(hex(NEUTRAL_500), hex(NEUTRAL_400)),
            footer: pick(hex(NEUTRAL_400), hex(NEUTRAL_500)),
            field: pick(hex(NEUTRAL_50), hex(0x222225)),
            field_focus: pick(white(), hex(0x27272b)),
            field_border: pick(hex(NEUTRAL_200), white().opacity(0.07)),
            field_border_focus: pick(hex(NEUTRAL_400), white().opacity(0.18)),
            placeholder: pick(hex(NEUTRAL_400), hex(NEUTRAL_500)),
            unchecked: pick(hex(NEUTRAL_100), hex(0x222226)),
            unchecked_border: pick(hex(NEUTRAL_300), white().opacity(0.14)),
            panel: pick(hex(NEUTRAL_50), white().opacity(0.03)),
            panel_border: pick(hex(NEUTRAL_200), white().opacity(0.08)),
            error: app(ROSE_600, ROSE_400),
            link_hover: app(NEUTRAL_800, NEUTRAL_200),
            link_ring: hex(NEUTRAL_400).opacity(0.7),
            field_ring: ring(0.6, 0.3),
            terms_ring: ring(0.7, 0.4),
            submit_ring: ring(0.8, 0.6),
        }
    }
}

/// The strap behind the card, in the lanyard's 160px wide box.
const STRAP: &str = "M 80 -6 L 116 -6 L 101 58 L 69 58 Z";
/// The ribbon in front of the card, down into the slot.
const RIBBON: &str = "M 46 -6 L 84 -6 L 99 71 C 99 72.8, 61 72.8, 61 71 Z";
/// The bottom of [`RIBBON`]'s bounding box, which its gradients span: its curve's lowest point.
const RIBBON_BOTTOM: f32 = 72.35;
/// What [`ribbon_shadow`]'s picture covers: the ribbon, and three standard deviations of the blur around it.
const SHADOW_BOX: (f32, f32, f32, f32) = (16., -30., 113., 139.);

fn outline_of(path: &str) -> Vec<P> {
    svg_path::contours(path)
        .into_iter()
        .next()
        .map(|contour| contour.points)
        .unwrap_or_default()
}

/// `drop-shadow(0 6px 10px rgba(0, 0, 0, 0.3))` of the ribbon.
fn ribbon_shadow(cx: &App) -> Option<Arc<RenderImage>> {
    let (x, y, w, h) = SHADOW_BOX;
    svg_image(
        &format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}"><filter id="b" filterUnits="userSpaceOnUse" x="{x}" y="{y}" width="{w}" height="{h}"><feGaussianBlur stdDeviation="10"/></filter><g filter="url(#b)"><path transform="translate(0 6)" fill="black" fill-opacity="0.3" d="{RIBBON}"/></g></svg>"#
        ),
        cx,
    )
}

fn paint_strap(window: &mut Window, origin: P, accent: Hsla) {
    let shape = outline_of(STRAP);
    let at = Affine::translate(origin.0, origin.1);
    // Black at these opacities over the accent, mixed beforehand: bands of an opaque gradient join without a seam.
    let shade = [(0., 0.62), (0.55, 0.32), (1., 0.48)]
        .map(|(t, alpha)| (t, motion::mix(accent, black().opacity(accent.a), alpha)));
    let gradient = Linear {
        from: (0., -6.),
        to: (0., 58.),
        stops: &shade,
    };
    vector::fill_linear(window, &shape, gradient, &at, 1.);
}

/// The ribbon turned by `degrees` about the slot (`transformOrigin: 80px 72px`).
fn paint_ribbon(window: &mut Window, origin: P, accent: Hsla, degrees: f32) {
    let shape = outline_of(RIBBON);
    let at = Affine::rotate_about(degrees, 80., 72.).then(Affine::translate(origin.0, origin.1));
    vector::fill_contours(window, &[at.apply_all(&shape)], Paint::Solid(accent), 1.);
    let across = [
        (0., black().opacity(0.28)),
        (0.28, white().opacity(0.08)),
        (0.72, black().opacity(0.1)),
        (1., black().opacity(0.3)),
    ];
    let gradient = Linear {
        from: (46., 0.),
        to: (99., 0.),
        stops: &across,
    };
    vector::fill_linear(window, &shape, gradient, &at, 1.);
    // The weave: a line of 1px every 3px.
    let weave: Vec<Vec<P>> = (-2..=24)
        .map(|row| {
            let y = row as f32 * 3.;
            let line = [(40., y), (105., y), (105., y + 1.), (40., y + 1.)];
            at.apply_all(&clip_convex(&line, &shape))
        })
        .filter(|line| line.len() >= 3)
        .collect();
    vector::fill_contours(window, &weave, Paint::Solid(white().opacity(0.08)), 1.);
    let down = [
        (0., black().opacity(0.58)),
        (0.45, black().opacity(0.16)),
        (0.82, white().opacity(0.06)),
        (1., black().opacity(0.28)),
    ];
    let gradient = Linear {
        from: (0., -6.),
        to: (0., RIBBON_BOTTOM),
        stops: &down,
    };
    vector::fill_linear(window, &shape, gradient, &at, 1.);
}

/// A 160px wide box at the top center of the card's box, painted by `paint` with its top left corner.
fn lanyard(paint: impl FnOnce(P, &mut Window, &mut App) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, cx| {
            let left = f32::from(bounds.origin.x) + (f32::from(bounds.size.width) - 160.) / 2.;
            paint((left, f32::from(bounds.origin.y)), window, cx)
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .right_0()
    .h(px(76.))
}

impl Render for WaitlistCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = ElementId::from(("waitlist-card", cx.entity_id()));
        let colors = Colors::new(self.theme, cx.theme().is_dark());
        let sm = is_sm(window);
        let show_lanyard = self.show_lanyard;
        let accent = self.accent_color;

        let hover = window.use_keyed_state(child_id(&id, "hovered"), cx, |_, _| false);
        let hovered = *hover.read(cx);
        let degrees = motion::animate(
            window,
            cx,
            child_id(&id, "sway"),
            if hovered { 0.6 } else { 0. },
            Spring::new(280., 24., 1.),
        );
        let drop = motion::animate(
            window,
            cx,
            child_id(&id, "drop"),
            if hovered && show_lanyard { 1. } else { 0. },
            Spring::new(300., 26., 1.),
        );

        let (stage, progress, leaving) = self.step(&id, window, cx);
        let content = match stage {
            Stage::Form => Some(self.form(&id, leaving, &colors, window, cx)),
            Stage::Confirmed => self.confirmation(&id, &colors, window, cx),
        };
        // `opacity: 0, y: 6` in, `opacity: 0, y: -6` out.
        let y = if leaving { -6. } else { 6. } * (1. - progress);

        if show_lanyard && self.ribbon_shadow.is_none() {
            self.ribbon_shadow = ribbon_shadow(cx);
        }
        let picture = self.ribbon_shadow.clone();

        let (shadow_y, shadow_blur) = colors.shadow_at;
        div()
            .id(id)
            .relative()
            .mx_auto()
            .w_full()
            .max_w(px(380.))
            .on_hover(move |over, _, cx| {
                hover.update(cx, |hovered, cx| {
                    *hovered = *over;
                    cx.notify();
                })
            })
            .when(show_lanyard, |card| {
                card.pt_12()
                    .child(lanyard(move |origin, window, _| paint_strap(window, origin, accent)))
            })
            .child(
                div()
                    .relative()
                    .top(px(drop))
                    .w_full()
                    .rounded(px(18.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .shadow(vec![shadow(0., shadow_y, shadow_blur, -18., colors.shadow)])
                    .text_color(colors.text)
                    .px(px(if sm { 24. } else { 20. }))
                    .pb(px(if sm { 28. } else { 24. }))
                    .pt(px(if show_lanyard { 18. } else { 24. }))
                    .flex()
                    .flex_col()
                    .when(show_lanyard, |card| {
                        card.child(
                            div().mb_6().flex().justify_center().child(
                                div()
                                    .h(px(12.))
                                    .w(px(62.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(colors.slot_border)
                                    .bg(colors.slot)
                                    // `shadow-inner`
                                    .shadow(vec![BoxShadow {
                                        inset: true,
                                        ..shadow(0., 2., 4., 0., black().opacity(0.05))
                                    }]),
                            ),
                        )
                    })
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .top(px(y))
                            .opacity(progress.clamp(0., 1.))
                            .children(content),
                    ),
            )
            .when(show_lanyard, |card| {
                card.child(lanyard(move |(x, y), window, _| {
                    if let Some(picture) = picture {
                        let (left, top, width, height) = SHADOW_BOX;
                        let bounds = Bounds::new(point(px(x + left), px(y + top)), size(px(width), px(height)));
                        window
                            .paint_image(bounds, bounds, Corners::default(), picture, 0, false)
                            .ok();
                    }
                    paint_ribbon(window, (x, y), accent, degrees);
                }))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The gradients of the ribbon span its bounding box, which ends where its bottom curve is lowest.
    #[test]
    fn the_ribbon_ends_where_its_gradients_do() {
        let bottom = outline_of(RIBBON).iter().map(|&(_, y)| y).fold(f32::MIN, f32::max);
        assert!((bottom - RIBBON_BOTTOM).abs() < 0.01, "{bottom}");
    }
}
