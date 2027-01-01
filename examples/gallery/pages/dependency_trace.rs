// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{DependencyTrace, TraceConnection, TraceNode};
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| DependencyTracePage).into()
}

struct DependencyTracePage;

impl Render for DependencyTracePage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().py_6().w_full().max_w(px(576.)).mx_auto().child(
            DependencyTrace::new("graph")
                .nodes([
                    TraceNode::new("gateway", "API Gateway").at(200., 50.),
                    TraceNode::new("auth", "Auth Svc").at(100., 140.),
                    TraceNode::new("billing", "Billing API").at(300., 140.),
                    TraceNode::new("postgres", "Postgres DB").at(100., 230.),
                    TraceNode::new("stripe", "Stripe Mesh").at(300., 230.),
                ])
                .connections([
                    TraceConnection::new("gateway", "auth"),
                    TraceConnection::new("gateway", "billing"),
                    TraceConnection::new("auth", "postgres"),
                    TraceConnection::new("billing", "stripe"),
                    TraceConnection::new("billing", "postgres"),
                ]),
        )
    }
}
