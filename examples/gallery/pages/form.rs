// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::form::{Checkbox, Input, RadioGroup, RadioOption, Select, SelectOption, Switch, Textarea};
use egpui::{
    ActiveTheme, Button, ButtonVariant, Form, FormControl, FormDescription, FormItem, FormLabel, FormMessage, Icon,
    IconName, TextInput, TextInputEvent,
};
use gpui::{
    AnyView, App, Context, Entity, Focusable, FontWeight, SharedString, Subscription, Window, div, prelude::*, px,
};

use super::{page, section};
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| FormPage::new(window, cx)).into()
}

struct FormPage {
    project: Entity<TextInput>,
    email: Entity<TextInput>,
    password: Entity<TextInput>,
    username: Entity<TextInput>,
    bio: Entity<TextInput>,
    readonly: Entity<TextInput>,
    submitted: usize,
    last_event: SharedString,
    _subscriptions: Vec<Subscription>,
}

impl FormPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut field = |make: fn(TextInput) -> TextInput| cx.new(|cx| make(TextInput::new(window, cx)));
        let project = field(|input| input.default_value("EasyUI Studio").placeholder("Enter project name"));
        let email = field(|input| input.placeholder("you@studio.dev"));
        let password = field(|input| input.placeholder("At most 32 characters").password(true).max_length(32));
        let username = field(|input| input.placeholder("Pick a username"));
        let bio = field(|input| {
            input
                .multiline(true)
                .placeholder("Tell your team about the project (Enter breaks the line)")
        });
        let readonly = field(|input| input.default_value("Managed by your organization").disabled(true));
        // Shows the events a field sends its owner.
        let subscriptions = [&email, &password, &username, &bio]
            .into_iter()
            .map(|input| {
                cx.subscribe(input, |page, _, event: &TextInputEvent, cx| {
                    page.last_event = format!("{event:?}").into();
                    cx.notify();
                })
            })
            .collect();
        Self {
            project,
            email,
            password,
            username,
            bio,
            readonly,
            submitted: 0,
            last_event: "none yet".into(),
            _subscriptions: subscriptions,
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        self.submitted += 1;
        cx.notify();
    }
}

impl Render for FormPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let page_entity = cx.entity().downgrade();
        let submit = move |_: &mut Window, cx: &mut App| {
            page_entity.update(cx, |page, cx| page.submit(cx)).ok();
        };
        let click_submit = submit.clone();
        let username_empty = self.username.read(cx).value().is_empty();
        page()
            // easyui.site's demo (`form.demo.tsx`); `alert` is the line below the card.
            .child(
                div().py_4().w_full().flex().flex_col().items_center().gap_3().child(
                    // `w-full max-w-md`, with the width given first: taffy 0.9 lays out the full-width button at the
                    // width before `max_w` narrows the card.
                    div()
                        .w(px(448.))
                        .max_w_full()
                        .p_6()
                        .rounded(theme.rounded_2xl())
                        .bg(theme.surface)
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .tw_text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .child("Interactive Form System"),
                        )
                        .child(
                            Form::new("demo-form")
                                .on_submit(submit)
                                .child(
                                    FormItem::new()
                                        .child(
                                            FormLabel::new("Project Name")
                                                .required(true)
                                                .html_for(self.project.focus_handle(cx)),
                                        )
                                        .child(FormControl::new().child(Input::new(&self.project)))
                                        .child(FormDescription::new("Visible across your team members.")),
                                )
                                .child(FormItem::new().child(FormLabel::new("Deployment Region")).child(
                                    FormControl::new().child(Select::new("region").options([
                                        SelectOption::new("us-east", "US East (N. Virginia)"),
                                        SelectOption::new("eu-central", "EU Central (Frankfurt)"),
                                        SelectOption::new("ap-southeast", "Asia Pacific (Tokyo)"),
                                    ])),
                                ))
                                .child(
                                    div()
                                        .pt_1()
                                        .border_t_1()
                                        .border_color(theme.border)
                                        .flex()
                                        .flex_col()
                                        .gap_3()
                                        .child(
                                            Checkbox::new("edge-caching")
                                                .label("Enable Edge Caching")
                                                .default_checked(true),
                                        )
                                        .child(
                                            Switch::new("tls")
                                                .label("Automatic TLS Certificates")
                                                .default_checked(true),
                                        ),
                                )
                                .child(
                                    div().mt_2().child(
                                        Button::new("save")
                                            .label("Save Configuration")
                                            .variant(ButtonVariant::Primary)
                                            .full_width(true)
                                            .on_click(move |_, window, cx| click_submit(window, cx)),
                                    ),
                                ),
                        ),
                ),
            )
            .when(self.submitted > 0, |page| {
                page.child(
                    div()
                        .tw_text_sm()
                        .text_color(theme.text_secondary)
                        .child(format!("Form submitted successfully! ({})", self.submitted)),
                )
            })
            .child(section(
                "TextInput: icons, password, max length, an error, multiline and disabled",
                cx,
                div()
                    .w(px(448.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        FormItem::new()
                            .child(FormLabel::new("Email").html_for(self.email.focus_handle(cx)))
                            .child(Input::new(&self.email).left_icon(Icon::new(IconName::Mail).size(px(14.)))),
                    )
                    .child(
                        FormItem::new()
                            .child(FormLabel::new("Password"))
                            .child(
                                Input::new(&self.password)
                                    .left_icon(Icon::new(IconName::Lock).size(px(14.)))
                                    .show_password_toggle(true),
                            )
                            .child(FormDescription::new("Cut at 32 characters, typed or pasted.")),
                    )
                    .child(
                        FormItem::new()
                            .child(FormLabel::new("Username").required(true))
                            .child(Input::new(&self.username).error(username_empty))
                            .child(FormMessage::new("username-message").error(if username_empty {
                                "A username is required."
                            } else {
                                ""
                            })),
                    )
                    .child(
                        FormItem::new()
                            .child(FormLabel::new("About"))
                            .child(Textarea::new(&self.bio)),
                    )
                    .child(
                        FormItem::new()
                            .child(FormLabel::new("Organization"))
                            .child(Input::new(&self.readonly)),
                    )
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(theme.text_muted)
                            .child(format!("Last TextInputEvent: {}", self.last_event)),
                    ),
            ))
            .child(section(
                "RadioGroup, and Select, Checkbox and Switch disabled",
                cx,
                div()
                    .w(px(448.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        RadioGroup::new("plan").default_value("pro").options([
                            RadioOption::new("hobby", "Hobby").description("For side projects."),
                            RadioOption::new("pro", "Pro").description("For teams shipping every week."),
                            RadioOption::new("enterprise", "Enterprise")
                                .description("Talk to sales first.")
                                .disabled(true),
                        ]),
                    )
                    .child(
                        Select::new("disabled-region")
                            .options([SelectOption::new("us-east", "US East (N. Virginia)")])
                            .disabled(true),
                    )
                    .child(
                        Checkbox::new("disabled-checkbox")
                            .label("Locked option")
                            .description("Your plan includes it.")
                            .default_checked(true)
                            .disabled(true),
                    )
                    .child(Switch::new("disabled-switch").label("Read-only mode").disabled(true)),
            ))
    }
}
