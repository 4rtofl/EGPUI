//! EasyUI's AI Agent Activity (<https://easyui.site/components/ai-agent-activity>).
//!
//! ## Differences from EasyUI
//!
//! - EasyUI's compound parts (`AgentActivityHeader`, `AgentActivityTimeline` and `AgentActivityItem` under a React
//!   context, given as `children`) are not offered one by one: the card always draws its header and its timeline,
//!   as it does without `children`.
//! - `Record<string, any>` inputs and outputs are [`JsonValue`]s. They are shown as the page shows
//!   `JSON.stringify(value, null, 2)` in a `<div>`: on one line, with the line breaks and the indentation as single
//!   spaces.
//! - The indicator's `transition-all` between statuses is not drawn: it changes at once.
//! - `useReducedMotion`, `tracking-tight` and `tabular-nums` are not followed: GPUI has neither the setting nor the
//!   text features.
//! - `accentColor` is kept without being drawn, as EasyUI only stores it in a CSS variable that nothing reads.
//! - The sizes are those of `sm:` and up (a window at least 640px wide), where the gallery runs.

use std::collections::HashSet;

use gpui::{
    Animation, AnimationExt as _, App, BoxShadow, ElementId, FontWeight, Hsla, IntoElement, KeyDownEvent,
    ParentElement, Radians, RenderOnce, SharedString, Styled, Window, div, point, prelude::*, px, relative,
};

use crate::card_canvas::{flag, hex, hexa, indexed_key, key, measure};
use crate::focus::{focus_visible, is_focus_visible};
use crate::icon::{Icon, IconName};
use crate::motion::{self, Easing, Spring, Tween};
use crate::tailwind::{EMERALD_400, EMERALD_500, EMERALD_600, ROSE_500, TailwindText};
use crate::theme::{ActiveTheme, Theme};

/// What an agent's step does (`ActivityType`). EasyUI keeps it without drawing it, and so does this.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivityType {
    /// `thinking`
    #[default]
    Thinking,
    /// `searching`
    Searching,
    /// `reading`
    Reading,
    /// `writing`
    Writing,
    /// `tool_execution`
    ToolExecution,
    /// `api_request`
    ApiRequest,
    /// `database_query`
    DatabaseQuery,
    /// `code_execution`
    CodeExecution,
    /// `completed`
    Completed,
    /// `failed`
    Failed,
    /// `cancelled`
    Cancelled,
}

/// Where an agent's step is (`ActivityStatus`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivityStatus {
    /// Not started: a small dot.
    #[default]
    Pending,
    /// Running: a spinning arrow in a ringed circle.
    Running,
    /// Done: a green check.
    Success,
    /// Failed: a red alert.
    Error,
    /// Stopped: a pause mark.
    Cancelled,
}

/// A JSON value, for the `Record<string, any>` a step's input and output can be.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    /// `null`
    Null,
    /// `true` or `false`
    Bool(bool),
    /// A number; one that is not finite is written `null`, as `JSON.stringify` writes it.
    Number(f64),
    /// A string.
    String(SharedString),
    /// An array.
    Array(Vec<JsonValue>),
    /// An object, its fields in their order.
    Object(Vec<(SharedString, JsonValue)>),
}

impl JsonValue {
    /// An object with `fields` in their order.
    pub fn object<K: Into<SharedString>, V: Into<JsonValue>>(fields: impl IntoIterator<Item = (K, V)>) -> Self {
        Self::Object(fields.into_iter().map(|(k, v)| (k.into(), v.into())).collect())
    }

    /// `JSON.stringify(value, null, 2)` as an HTML `<div>` shows it: whitespace runs collapsed to one space.
    fn shown(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Self::Number(value) if value.is_finite() => out.push_str(&value.to_string()),
            Self::Number(_) => out.push_str("null"),
            Self::String(value) => write_json_string(value, out),
            Self::Array(items) if items.is_empty() => out.push_str("[]"),
            Self::Array(items) => {
                out.push_str("[ ");
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    item.write(out);
                }
                out.push_str(" ]");
            }
            Self::Object(fields) if fields.is_empty() => out.push_str("{}"),
            Self::Object(fields) => {
                out.push_str("{ ");
                for (i, (name, value)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_json_string(name, out);
                    out.push_str(": ");
                    value.write(out);
                }
                out.push_str(" }");
            }
        }
    }
}

fn write_json_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

impl From<&str> for JsonValue {
    fn from(value: &str) -> Self {
        Self::String(SharedString::from(value.to_string()))
    }
}

impl From<String> for JsonValue {
    fn from(value: String) -> Self {
        Self::String(value.into())
    }
}

impl From<f64> for JsonValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for JsonValue {
    fn from(value: i32) -> Self {
        Self::Number(value.into())
    }
}

impl From<bool> for JsonValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

/// A step's input or output: text, or a JSON value (`string | Record<string, any>`).
#[derive(Clone, Debug, PartialEq)]
pub enum ActivityValue {
    /// Text, shown with its whitespace runs as single spaces.
    Text(SharedString),
    /// A JSON value, shown as `JSON.stringify(value, null, 2)` is in a `<div>`.
    Json(JsonValue),
}

impl ActivityValue {
    /// Whether JavaScript takes it for true: everything but empty text.
    fn is_given(&self) -> bool {
        !matches!(self, Self::Text(text) if text.is_empty())
    }

    fn shown(&self) -> String {
        match self {
            Self::Text(text) => collapse_whitespace(text),
            Self::Json(value) => value.shown(),
        }
    }
}

impl From<&str> for ActivityValue {
    fn from(value: &str) -> Self {
        Self::Text(SharedString::from(value.to_string()))
    }
}

impl From<SharedString> for ActivityValue {
    fn from(value: SharedString) -> Self {
        Self::Text(value)
    }
}

impl From<JsonValue> for ActivityValue {
    fn from(value: JsonValue) -> Self {
        Self::Json(value)
    }
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What opens under a step when it is expanded (`details`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentActivityDetails {
    input: Option<ActivityValue>,
    output: Option<ActivityValue>,
    code_snippet: Option<SharedString>,
    language: Option<SharedString>,
}

impl AgentActivityDetails {
    /// No details yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shown under "Parameters" (`input`).
    pub fn input(mut self, input: impl Into<ActivityValue>) -> Self {
        self.input = Some(input.into());
        self
    }

    /// Shown under "Output Result" (`output`).
    pub fn output(mut self, output: impl Into<ActivityValue>) -> Self {
        self.output = Some(output.into());
        self
    }

    /// Code shown as it is written, line by line (`codeSnippet`).
    pub fn code_snippet(mut self, code: impl Into<SharedString>) -> Self {
        self.code_snippet = Some(code.into());
        self
    }

    /// The label over the code; without it, "Code" (`language`).
    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = Some(language.into());
        self
    }
}

/// One step of the agent (`AgentActivityItemData`).
#[derive(Clone, Debug, PartialEq)]
pub struct AgentActivityItemData {
    id: SharedString,
    activity_type: ActivityType,
    title: SharedString,
    description: Option<SharedString>,
    status: ActivityStatus,
    duration: Option<SharedString>,
    timestamp: Option<SharedString>,
    metadata: Option<Vec<(SharedString, SharedString)>>,
    details: Option<AgentActivityDetails>,
}

impl AgentActivityItemData {
    /// A step with its id (unique in the list), its title and its status.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, status: ActivityStatus) -> Self {
        Self {
            id: id.into(),
            activity_type: ActivityType::default(),
            title: title.into(),
            description: None,
            status,
            duration: None,
            timestamp: None,
            metadata: None,
            details: None,
        }
    }

    /// The step's id.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// The step's status.
    pub fn status(&self) -> ActivityStatus {
        self.status
    }

    /// The same step with another status.
    pub fn with_status(mut self, status: ActivityStatus) -> Self {
        self.status = status;
        self
    }

    /// What kind of step it is (`type`).
    pub fn activity_type(mut self, activity_type: ActivityType) -> Self {
        self.activity_type = activity_type;
        self
    }

    /// The line under the title (`description`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The text at the title's right, such as `42ms` (`duration`).
    pub fn duration(mut self, duration: impl Into<SharedString>) -> Self {
        self.duration = Some(duration.into());
        self
    }

    /// When the step ran (`timestamp`). EasyUI keeps it without drawing it, and so does this.
    pub fn timestamp(mut self, timestamp: impl Into<SharedString>) -> Self {
        self.timestamp = Some(timestamp.into());
        self
    }

    /// Named values shown as badges at the bottom of the details (`metadata`). Even none makes the step expandable,
    /// as an empty object does in EasyUI.
    pub fn metadata<K: Into<SharedString>, V: Into<SharedString>>(
        mut self,
        metadata: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        self.metadata = Some(metadata.into_iter().map(|(k, v)| (k.into(), v.into())).collect());
        self
    }

    /// What opens under the step (`details`).
    pub fn details(mut self, details: AgentActivityDetails) -> Self {
        self.details = Some(details);
        self
    }

    fn has_details(&self) -> bool {
        self.details.is_some() || self.metadata.is_some()
    }
}

/// A timeline of an AI agent's steps, with their status, duration and expandable details, under a header that tells
/// whether the agent is running.
///
/// ```no_run
/// use egpui::{AIAgentActivity, ActivityStatus, AgentActivityItemData};
/// # fn view() -> impl gpui::IntoElement {
/// AIAgentActivity::new("activity")
///     .activities([AgentActivityItemData::new("search", "Search tokens", ActivityStatus::Running)])
///     .is_running(true)
/// # }
/// ```
#[derive(IntoElement)]
pub struct AIAgentActivity {
    id: ElementId,
    activities: Vec<AgentActivityItemData>,
    is_running: bool,
    title: Option<SharedString>,
    agent_name: Option<SharedString>,
    accent_color: Option<Hsla>,
    default_expanded_ids: Vec<SharedString>,
}

impl AIAgentActivity {
    /// An empty timeline. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            activities: Vec::new(),
            is_running: false,
            title: None,
            agent_name: None,
            accent_color: None,
            default_expanded_ids: Vec::new(),
        }
    }

    /// The steps, first to last (`activities`).
    pub fn activities(mut self, activities: impl IntoIterator<Item = AgentActivityItemData>) -> Self {
        self.activities = activities.into_iter().collect();
        self
    }

    /// Whether the header says "Running" instead of how many steps are done (`isRunning`).
    pub fn is_running(mut self, running: bool) -> Self {
        self.is_running = running;
        self
    }

    /// The header's title; without it, "Activity" (`title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The agent's name, after the title (`agentName`).
    pub fn agent_name(mut self, name: impl Into<SharedString>) -> Self {
        self.agent_name = Some(name.into());
        self
    }

    /// `accentColor`: kept without being drawn, as in EasyUI.
    pub fn accent_color(mut self, color: impl Into<Hsla>) -> Self {
        self.accent_color = Some(color.into());
        self
    }

    /// The steps whose details are open at first (`defaultExpandedIds`).
    pub fn default_expanded_ids<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.default_expanded_ids = ids.into_iter().map(Into::into).collect();
        self
    }
}

/// `SPRING_PHYSICS`
const SPRING: Spring = Spring::new(300., 32., 0.6);

type Expanded = gpui::Entity<HashSet<SharedString>>;

impl RenderOnce for AIAgentActivity {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let defaults = self.default_expanded_ids.clone();
        let expanded = window.use_keyed_state(key(&id, "expanded"), cx, |_, _| {
            defaults.into_iter().collect::<HashSet<_>>()
        });
        let _ = self.accent_color;

        let header = render_header(&self, &expanded, &theme, window, cx);
        let timeline = if self.activities.is_empty() {
            div()
                .py_12()
                .text_center()
                .tw_text_xs()
                .text_color(theme.text_secondary)
                .child("No activity recorded")
                .into_any_element()
        } else {
            let last = self.activities.len() - 1;
            let open = expanded.read(cx).clone();
            let mut items = Vec::with_capacity(self.activities.len());
            for (index, activity) in self.activities.iter().enumerate() {
                let is_expanded = open.contains(&activity.id);
                items.push(render_item(
                    &id,
                    activity,
                    index == last,
                    is_expanded,
                    &expanded,
                    &theme,
                    window,
                    cx,
                ));
            }
            div()
                .px_8()
                .py_7()
                .flex()
                .flex_col()
                .gap_2()
                .children(items)
                .into_any_element()
        };

        let surface = theme.surface.opacity(if theme.is_dark() { 0.25 } else { 0.5 });
        div()
            .id(id)
            .w_full()
            .font_family(theme.font_sans.clone())
            .line_height(relative(1.5))
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border.opacity(0.7))
            .bg(surface)
            .text_color(theme.text_primary)
            .overflow_hidden()
            .child(header)
            .child(timeline)
    }
}

fn render_header(
    activity: &AIAgentActivity,
    expanded: &Expanded,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let id = &activity.id;
    let completed = activity
        .activities
        .iter()
        .filter(|a| a.status == ActivityStatus::Success)
        .count();
    let all: Vec<SharedString> = activity.activities.iter().map(|a| a.id.clone()).collect();

    let mut name = div().flex().items_center().gap_2().min_w_0().child(
        div()
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text_primary)
            .truncate()
            .child(activity.title.clone().unwrap_or_else(|| "Activity".into())),
    );
    if let Some(agent) = &activity.agent_name {
        name = name.child(
            div()
                .tw_text_xs()
                .text_color(theme.text_secondary)
                .truncate()
                .child(format!("— {agent}")),
        );
    }

    let status = if activity.is_running {
        div()
            .flex()
            .items_center()
            .gap_1p5()
            .text_color(theme.text_primary)
            .child(pulse_dot(key(id, "pulse")))
            .child("Running")
    } else {
        div().child(format!("{completed} of {} completed", activity.activities.len()))
    };

    // `<button>`s: tab stops with the page's `:focus-visible` outline.
    let control = |name: &'static str, label: &'static str, window: &mut Window, cx: &mut App| {
        let (hovered, hover) = flag(window, cx, key(id, name));
        let light = motion::animate(
            window,
            cx,
            key(id, label),
            if hovered { 1. } else { 0. },
            Tween::TAILWIND,
        );
        let focus = window
            .use_keyed_state(indexed_key(id, name, 0), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let ring = is_focus_visible(&focus, window, cx);
        div()
            .id(key(id, name))
            .relative()
            .py_1()
            .cursor_pointer()
            .track_focus(&focus)
            .when(ring, |control| {
                control.child(focus_visible(px(0.), theme.indicator_active))
            })
            .text_color(motion::mix_css(theme.text_secondary, theme.text_primary, light))
            .on_hover(move |hovered, _, cx| hover.set(*hovered, cx))
            .child(label)
    };
    let expand_all = control("expand-all", "Expand all", window, cx).on_click({
        let expanded = expanded.clone();
        move |_, _, cx| {
            expanded.update(cx, |open, cx| {
                *open = all.iter().cloned().collect();
                cx.notify();
            })
        }
    });
    let collapse_all = control("collapse-all", "Collapse all", window, cx).on_click({
        let expanded = expanded.clone();
        move |_, _, cx| {
            expanded.update(cx, |open, cx| {
                open.clear();
                cx.notify();
            })
        }
    });

    div()
        .px_8()
        .py_5()
        .border_b_1()
        .border_color(theme.border.opacity(0.6))
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .min_w_0()
                .child(name)
                .child(div().size_1().flex_none().rounded_full().bg(theme.border))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .tw_text_xs()
                        .text_color(theme.text_secondary)
                        .child(status),
                ),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_3()
                .tw_text_xs()
                .text_color(theme.text_secondary)
                .child(expand_all)
                .child(div().text_color(theme.border.opacity(0.8)).child("/"))
                .child(collapse_all),
        )
}

/// A 6px emerald dot with Tailwind's `animate-pulse`: down to half opacity and back every 2s.
fn pulse_dot(id: ElementId) -> impl IntoElement {
    div()
        .size_1p5()
        .flex_none()
        .rounded_full()
        .bg(hex(EMERALD_500))
        .with_animation(id, Tween::new(2., Easing::Linear).animation().repeat(), |dot, t| {
            dot.opacity(pulse(t))
        })
}

/// `@keyframes pulse { 50% { opacity: .5 } }` with `cubic-bezier(0.4, 0, 0.6, 1)` in each half.
fn pulse(t: f32) -> f32 {
    motion::keyframes(&[1., 0.5, 1.], t, Easing::CubicBezier(0.4, 0., 0.6, 1.))
}

#[allow(clippy::too_many_arguments)]
fn render_item(
    id: &ElementId,
    activity: &AgentActivityItemData,
    is_last: bool,
    is_expanded: bool,
    expanded: &Expanded,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let item_id = ElementId::NamedChild(Box::new(id.clone()), activity.id.clone());
    let item_key = |name: &'static str| key(&item_id, name);
    let has_details = activity.has_details();
    let (hovered, hover) = flag(window, cx, item_key("hover"));
    let row_hover = hovered && has_details;
    let light = motion::animate(
        window,
        cx,
        item_key("light"),
        if row_hover { 1. } else { 0. },
        Tween::TAILWIND,
    );
    let chevron_turn = motion::animate(
        window,
        cx,
        item_key("chevron"),
        if is_expanded { 180. } else { 0. },
        SPRING,
    );
    // `role="button"` with `tabIndex={0}` when it has details: a tab stop with the page's `:focus-visible` outline.
    let focus = window
        .use_keyed_state(item_key("focus"), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ring = has_details && is_focus_visible(&focus, window, cx);

    let running = activity.status == ActivityStatus::Running;
    let title_color = if running {
        theme.text_primary
    } else {
        motion::mix_css(theme.text_primary.opacity(0.9), theme.text_primary, light)
    };

    let mut meta = div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .tw_text_xs()
        .text_color(theme.text_secondary);
    if let Some(duration) = &activity.duration {
        meta = meta.child(duration.clone());
    }
    if has_details {
        meta = meta.child(
            Icon::new(IconName::ChevronDown)
                .size(px(14.))
                .color(motion::mix_css(
                    theme.text_secondary.opacity(0.6),
                    theme.text_primary,
                    light,
                ))
                .rotate(Radians(chevron_turn.to_radians())),
        );
    }

    let mut row = div()
        .id(item_key("row"))
        .relative()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div().flex().items_center().gap_2().min_w_0().child(
                        div()
                            .tw_text_sm()
                            .font_weight(if running {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(title_color)
                            .truncate()
                            .child(activity.title.clone()),
                    ),
                )
                .child(meta),
        )
        .on_hover(move |hovered, _, cx| hover.set(*hovered, cx));
    if let Some(description) = &activity.description {
        row = row.child(
            div()
                .mt_1()
                .text_size(px(12.))
                .line_height(relative(1.625))
                .text_color(theme.text_secondary)
                .child(description.clone()),
        );
    }
    if has_details {
        let toggle = {
            let expanded = expanded.clone();
            let item = activity.id.clone();
            move |cx: &mut App| {
                expanded.update(cx, |open, cx| {
                    if !open.remove(&item) {
                        open.insert(item.clone());
                    }
                    cx.notify();
                })
            }
        };
        let on_key = toggle.clone();
        row = row
            .cursor_pointer()
            .track_focus(&focus)
            // Enter and Space act on key down, as EasyUI's `onKeyDown` does, so the click GPUI sends on their key up
            // is left alone.
            .on_click(move |event, _, cx| {
                if !event.is_keyboard() {
                    toggle(cx)
                }
            })
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") && !event.keystroke.modifiers.modified() {
                    on_key(cx);
                    cx.stop_propagation();
                }
            })
            .when(ring, |row| row.child(focus_visible(px(0.), theme.indicator_active)));
    }

    let mut body = div().flex_1().min_w_0().pb_5().child(row);
    let drawer = motion::presence(window, cx, item_key("drawer"), has_details && is_expanded, SPRING);
    if let Some(progress) = drawer {
        body = body.child(render_drawer(
            &item_key("drawer-size"),
            activity,
            progress,
            theme,
            window,
            cx,
        ));
    }

    let mut item = div().relative().flex().items_start().gap_4();
    if !is_last {
        item = item.child(
            div()
                .absolute()
                .left(px(11.))
                .top_6()
                .bottom(px(-20.))
                .w(px(1.))
                .bg(theme.border.opacity(0.5)),
        );
    }
    item.child(
        div()
            .relative()
            .size_6()
            .flex_none()
            .mt_0p5()
            .flex()
            .items_center()
            .justify_center()
            .child(indicator(&item_key("spin"), activity.status, theme)),
    )
    .child(body)
    .into_any_element()
}

/// The round mark of a step's status.
fn indicator(id: &ElementId, status: ActivityStatus, theme: &Theme) -> impl IntoElement + use<> {
    let dark = theme.is_dark();
    let ring = div().size_5().rounded_full().flex().items_center().justify_center();
    match status {
        ActivityStatus::Running => ring
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .shadow(vec![BoxShadow {
                color: hexa(EMERALD_500, 0.2),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(2.),
            }])
            .child(
                Icon::new(IconName::RotateCw)
                    .size(px(12.))
                    .color(theme.text_primary)
                    .with_animation(
                        id.clone(),
                        Animation::new(std::time::Duration::from_secs(1)).repeat(),
                        |icon, t| icon.rotate(Radians(t * std::f32::consts::TAU)),
                    ),
            ),
        ActivityStatus::Success => ring.bg(hexa(EMERALD_500, if dark { 0.15 } else { 0.1 })).child(
            Icon::new(IconName::Check)
                .size(px(12.))
                .stroke_width(2.5)
                .color(hex(if dark { EMERALD_400 } else { EMERALD_600 })),
        ),
        ActivityStatus::Error => ring
            .bg(hexa(ROSE_500, if dark { 0.2 } else { 0.1 }))
            .child(Icon::new(IconName::CircleAlert).size(px(14.)).color(hex(ROSE_500))),
        ActivityStatus::Cancelled => ring
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border.opacity(0.8))
            .child(Icon::new(IconName::Pause).size(px(12.)).color(theme.text_secondary)),
        _ => ring
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border.opacity(0.8))
            .child(div().size_1p5().rounded_full().bg(theme.border)),
    }
}

/// The opened details, `progress` of the way between closed (0) and open (1).
fn render_drawer(
    size_key: &ElementId,
    activity: &AgentActivityItemData,
    progress: f32,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let (bounds, probe) = measure(window, cx, size_key.clone());
    let content_h = bounds.map_or(0., |b| f32::from(b.size.height));
    // `height` runs from 0 to `auto`, but the box keeps its 12px of top padding (`box-sizing: border-box`).
    let height = motion::lerp(0., 12. + content_h, progress).max(12.);

    let raised = theme.surface_raised.opacity(if theme.is_dark() { 0.2 } else { 0.5 });
    let section = |label: SharedString, body: gpui::AnyElement| {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_secondary)
                    .child(label),
            )
            .child(body)
    };
    let boxed = |text_color: Hsla| {
        div()
            .p_3()
            .rounded(theme.rounded_lg())
            .bg(raised)
            .border_1()
            .border_color(theme.border.opacity(0.4))
            .text_color(text_color)
            .text_size(px(12.))
            .line_height(relative(1.625))
    };

    let mut content = div().relative().flex().flex_col().gap_3().child(probe);
    let details = activity.details.clone().unwrap_or_default();
    if let Some(input) = details.input.filter(ActivityValue::is_given) {
        content = content.child(section(
            "Parameters".into(),
            boxed(theme.text_primary).child(input.shown()).into_any_element(),
        ));
    }
    if let Some(code) = details.code_snippet.filter(|code| !code.is_empty()) {
        let label = details
            .language
            .filter(|language| !language.is_empty())
            .unwrap_or_else(|| "Code".into());
        content = content.child(section(
            label,
            boxed(theme.text_primary)
                .id(indexed_key(size_key, "code", 0))
                .overflow_x_scroll()
                .whitespace_nowrap()
                .child(code)
                .into_any_element(),
        ));
    }
    if let Some(output) = details.output.filter(ActivityValue::is_given) {
        content = content.child(section(
            "Output Result".into(),
            boxed(theme.text_secondary).child(output.shown()).into_any_element(),
        ));
    }
    if let Some(metadata) = activity.metadata.clone().filter(|m| !m.is_empty()) {
        content = content.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .pt_1()
                .tw_text_xs()
                .text_color(theme.text_secondary)
                .children(metadata.into_iter().map(|(name, value)| {
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_2()
                        .py_0p5()
                        .rounded(theme.rounded_md())
                        .bg(theme.surface_raised.opacity(0.5))
                        .border_1()
                        .border_color(theme.border.opacity(0.4))
                        .text_size(px(11.))
                        .child(div().text_color(theme.text_secondary).child(format!("{name}:")))
                        .child(
                            div()
                                .text_color(theme.text_primary)
                                .font_weight(FontWeight::MEDIUM)
                                .child(value),
                        )
                })),
        );
    }

    div()
        .mt_3()
        .pt_3()
        .pl(px(14.))
        .h(px(height))
        .overflow_hidden()
        .opacity(progress.clamp(0., 1.))
        .border_l_1()
        .border_color(theme.border.opacity(0.6))
        .font_family(theme.font_sans.clone())
        .tw_text_xs()
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objects_show_as_collapsed_json() {
        let value = JsonValue::object([
            ("status", JsonValue::from("Verified")),
            ("steps", 5.into()),
            ("ok", false.into()),
            ("list", JsonValue::Array(vec![1.into(), 0.5.into()])),
            ("empty", JsonValue::object(Vec::<(&str, JsonValue)>::new())),
        ]);
        assert_eq!(
            value.shown(),
            r#"{ "status": "Verified", "steps": 5, "ok": false, "list": [ 1, 0.5 ], "empty": {} }"#
        );
        assert_eq!(JsonValue::from("a \"q\"").shown(), r#""a \"q\"""#);
    }

    #[test]
    fn text_collapses_its_whitespace() {
        assert_eq!(ActivityValue::from("  a\n  b ").shown(), "a b");
        assert!(!ActivityValue::from("").is_given());
    }

    #[test]
    fn pulse_dims_to_half_at_the_middle() {
        assert_eq!(pulse(0.), 1.);
        assert!((pulse(0.5) - 0.5).abs() < 1e-4);
        assert!((pulse(1.) - 1.).abs() < 1e-4);
    }
}
