// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The demo of easyui.site/components/schedule-planner: the planner on 2026-11-22, by the week, with EasyUI's demo
//! tasks, in a column at most 1024px wide (`max-w-5xl`).

use egpui::schedule_planner::{SchedulePlanner, ScheduleViewMode};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*, px};

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SchedulePlannerPage {
        planner: cx.new(|cx| {
            SchedulePlanner::new("schedule-planner", cx)
                .initial_date("2026-11-22")
                .initial_view(ScheduleViewMode::Week)
        }),
    })
    .into()
}

struct SchedulePlannerPage {
    planner: Entity<SchedulePlanner>,
}

impl Render for SchedulePlannerPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(1024.)).mx_auto().child(self.planner.clone())
    }
}
