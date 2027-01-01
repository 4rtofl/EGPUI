// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{BatchAction, BatchGestureTray, BatchItem, Icon, IconName};
use gpui::{AnyView, App, Context, Task, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BatchGestureTrayPage).into()
}

struct BatchGestureTrayPage;

impl Render for BatchGestureTrayPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().py_6().w_full().max_w(px(512.)).mx_auto().child(
            BatchGestureTray::new("files")
                .items([
                    BatchItem::new("1", "cluster-config.prod.yaml").subtitle("Modified 3m ago by alex"),
                    BatchItem::new("2", "telemetry-collector.ts").subtitle("Modified 14m ago by sarah"),
                    BatchItem::new("3", "database-migration.sql").subtitle("Modified 1h ago by system"),
                    BatchItem::new("4", "docker-compose.edge.json").subtitle("Modified 3h ago by dev"),
                ])
                .actions([
                    BatchAction::new("export", "Export", |_, _, _| Task::ready(Ok(())))
                        .icon(Icon::new(IconName::Terminal).size(px(14.))),
                    BatchAction::new("archive", "Archive", |_, _, _| Task::ready(Ok(())))
                        .icon(Icon::new(IconName::Sparkles).size(px(14.))),
                ]),
        )
    }
}
