// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use egpui::focus::is_focus_visible;
use egpui::motion::{Easing, Tween};
use egpui::{
    AIAgentActivity, ActiveTheme, ActivityStatus, ActivityType, AgentActivityDetails, AgentActivityItemData, Icon,
    IconName, JsonValue,
};
use gpui::{
    AnimationExt as _, AnyView, App, Context, FocusHandle, FontWeight, Task, Window, div, prelude::*, px, relative,
};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| AIAgentActivityPage {
        activities: initial_activities(),
        is_running: true,
        restart_hovered: false,
        restart_focus: cx.focus_handle().tab_stop(true),
        _timer: None,
    })
    .into()
}

fn initial_activities() -> Vec<AgentActivityItemData> {
    vec![
        AgentActivityItemData::new("act-1", "Analyze request", ActivityStatus::Success)
            .activity_type(ActivityType::Thinking)
            .description("Resolve intent, dependencies, and token references.")
            .duration("42ms")
            .details(
                AgentActivityDetails::new()
                    .input(JsonValue::object([("query", "Build a minimal agent activity timeline")]))
                    .output(JsonValue::object([
                        ("status", JsonValue::from("Verified")),
                        ("steps", 5.into()),
                    ])),
            ),
        AgentActivityItemData::new("act-2", "Search tokens", ActivityStatus::Success)
            .activity_type(ActivityType::Searching)
            .description("Resolve design tokens for border, surface, and motion.")
            .duration("94ms")
            .details(
                AgentActivityDetails::new()
                    .input("border, surface, radius, typography")
                    .output(JsonValue::object([("font", "Geist"), ("spacing", "spacious")])),
            ),
        AgentActivityItemData::new("act-3", "Check registry", ActivityStatus::Success)
            .activity_type(ActivityType::DatabaseQuery)
            .description("Verify component schema against local catalog.")
            .duration("142ms")
            .details(
                AgentActivityDetails::new()
                    .input(JsonValue::object([("table", "components"), ("id", "ai-agent-activity")]))
                    .output(JsonValue::object([
                        ("collision", JsonValue::from(false)),
                        ("status", "Ready".into()),
                    ])),
            ),
        AgentActivityItemData::new("act-4", "Type check", ActivityStatus::Success)
            .activity_type(ActivityType::CodeExecution)
            .description("Validate TypeScript types and strict null checks.")
            .duration("310ms")
            .details(
                AgentActivityDetails::new()
                    .code_snippet(
                        "export interface AgentActivityItemData {\n  id: string;\n  title: string;\n  status: 'pending' | 'running' | 'success';\n  duration?: string;\n}",
                    )
                    .language("typescript")
                    .output(JsonValue::object([("errors", 0), ("warnings", 0)])),
            ),
        AgentActivityItemData::new("act-5", "Generate output", ActivityStatus::Running)
            .activity_type(ActivityType::ToolExecution)
            .description("Format output and render interactive view.")
            .duration("Active"),
    ]
}

struct AIAgentActivityPage {
    activities: Vec<AgentActivityItemData>,
    is_running: bool,
    restart_hovered: bool,
    /// The Restart `<button>`, a tab stop.
    restart_focus: FocusHandle,
    _timer: Option<Task<()>>,
}

impl AIAgentActivityPage {
    /// EasyUI's `handleRestart`: the first step runs, then every 900ms the next one, until all have succeeded.
    fn restart(&mut self, cx: &mut Context<Self>) {
        self.is_running = true;
        self.activities = step(0);
        let total = initial_activities().len();
        self._timer = Some(cx.spawn(async move |this, cx| {
            for at in 1..=total + 1 {
                cx.background_executor().timer(Duration::from_millis(900)).await;
                let done = at > total;
                let updated = this.update(cx, |page, cx| {
                    page.activities = step(at);
                    if done {
                        page.is_running = false;
                    }
                    cx.notify();
                });
                if updated.is_err() {
                    return;
                }
            }
        }));
        cx.notify();
    }
}

/// The steps after `at` ticks: those before the running one succeeded, those after it wait.
fn step(at: usize) -> Vec<AgentActivityItemData> {
    let activities = initial_activities();
    let total = activities.len();
    activities
        .into_iter()
        .enumerate()
        .map(|(i, a)| {
            let status = if at > total || i + 1 < at.max(1) {
                ActivityStatus::Success
            } else if i + 1 == at.max(1) {
                ActivityStatus::Running
            } else {
                ActivityStatus::Pending
            };
            a.with_status(status)
        })
        .collect()
}

impl Render for AIAgentActivityPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let status = if self.is_running {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .text_color(theme.text_primary)
                .font_weight(FontWeight::MEDIUM)
                .child(
                    div()
                        .size_1p5()
                        .rounded_full()
                        .bg(gpui::rgb(egpui::tailwind::EMERALD_500))
                        .with_animation(
                            "status-pulse",
                            Tween::new(2., Easing::Linear).animation().repeat(),
                            |dot, t| {
                                let ease = Easing::CubicBezier(0.4, 0., 0.6, 1.);
                                let opacity = if t < 0.5 {
                                    1. - 0.5 * ease.apply(t / 0.5)
                                } else {
                                    0.5 + 0.5 * ease.apply((t - 0.5) / 0.5)
                                };
                                dot.opacity(opacity)
                            },
                        ),
                )
                .child("Running trace")
        } else {
            div().text_color(theme.text_secondary).child("Completed")
        };

        let restart_ring = is_focus_visible(&self.restart_focus, window, cx);
        let restart = div()
            .id("restart")
            .track_focus(&self.restart_focus)
            .relative()
            .flex()
            .items_center()
            .gap_1p5()
            .px_3()
            .py_1p5()
            .rounded(theme.rounded_lg())
            .border_1()
            .border_color(theme.border.opacity(0.7))
            .when(self.restart_hovered, |button| button.bg(theme.surface_hover))
            .text_color(theme.text_primary)
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .on_hover(cx.listener(|page, hovered: &bool, _, cx| {
                page.restart_hovered = *hovered;
                cx.notify();
            }))
            .on_click(cx.listener(|page, _, _, cx| page.restart(cx)))
            .child(Icon::new(IconName::RotateCw).size(px(12.)).color(theme.text_primary))
            .child("Restart")
            // The page's `:focus-visible` outline: 2px of `--indicator-active`, 2px out.
            .when(restart_ring, |button| {
                button.child(
                    div()
                        .absolute()
                        // From outside the button's 1px border, as CSS draws an outline.
                        .top(px(-5.))
                        .left(px(-5.))
                        .right(px(-5.))
                        .bottom(px(-5.))
                        .rounded(theme.rounded_lg() + px(4.))
                        .border_2()
                        .border_color(theme.indicator_active),
                )
            });

        div()
            .w_full()
            .max_w(px(672.))
            .mx_auto()
            .py_6()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_5()
                    .py_3()
                    .rounded(theme.rounded_xl())
                    .border_1()
                    .border_color(theme.border.opacity(0.6))
                    .bg(theme.surface.opacity(0.4))
                    .text_size(px(12.))
                    .line_height(relative(4. / 3.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_color(theme.text_secondary).child("Status:"))
                            .child(status),
                    )
                    .child(restart),
            )
            .child(
                AIAgentActivity::new("activity")
                    .activities(self.activities.clone())
                    .is_running(self.is_running)
                    .default_expanded_ids(["act-1", "act-4"]),
            )
    }
}
