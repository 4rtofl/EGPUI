// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The demo of easyui.site/components/ai-response: a response with its tools and sources, and buttons that put it
//! in each state or stream it in again.

use std::time::Duration;

use egpui::TailwindText;
use egpui::ai_response::{
    AIResponse, AIResponseActions, AIResponseContent, AIResponseHeader, AIResponseSource, AIResponseSources,
    AIResponseStatus, AIResponseTool, AIResponseToolsSummary,
};
use egpui::{ActiveTheme, Icon, IconName};
use gpui::{AnyView, App, Context, FontWeight, Styled, Window, div, prelude::*, px};

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| AIResponsePage {
        status: AIResponseStatus::Complete,
        content: SAMPLE_RESPONSE_MARKDOWN.to_string(),
    })
    .into()
}

const SAMPLE_RESPONSE_MARKDOWN: &str = "# Component Analysis & Optimization

Based on the verified codebase audit, here is the recommended architecture for **EasyUI** motion integration:

> All spring transitions must be imported directly from the unified motion tokens file to maintain 60fps hardware acceleration and physical consistency.

### Implementation Example

```typescript
import { motionTransitions } from '@/lib/motion-tokens';

export const cardAnimation = {
  whileHover: { scale: 1.02, y: -2 },
  transition: motionTransitions.springSnappy,
};
```

### Verification Checklist
- Respects `prefers-reduced-motion` media queries.
- Utilizes CSS variables for zero-flash dark and light theme switching.
- Standardized accessible focus-visible rings with 2px offset.

Feel free to request a custom benchmark or bundle size breakdown.";

const MODEL_NAME: &str = "Claude 3.7 Sonnet";

fn sample_sources() -> Vec<AIResponseSource> {
    vec![
        AIResponseSource::new(1, "EasyUI Motion System Documentation")
            .url("https://github.com/Surajmaurya1/easyui")
            .snippet("Specifications for springSnappy, springGentle, and hardware-accelerated physics.")
            .source_type("doc"),
        AIResponseSource::new(2, "tokens.css \u{2014} Color Token Architecture")
            .url("https://github.com/Surajmaurya1/easyui")
            .snippet("Theme-agnostic CSS variables: --bg, --surface, --border, --text-primary.")
            .source_type("github"),
        AIResponseSource::new(3, "W3C Web Content Accessibility Guidelines (WCAG 2.2)")
            .url("https://www.w3.org/WAI/standards-guidelines/wcag/")
            .snippet("Focus visible criteria, color contrast ratios, and reduced motion guidance.")
            .source_type("web"),
    ]
}

struct AIResponsePage {
    status: AIResponseStatus,
    content: String,
}

impl AIResponsePage {
    /// `simulateStream`: thinking for 600ms, then 28 more characters every 50ms.
    fn simulate_stream(&mut self, cx: &mut Context<Self>) {
        self.status = AIResponseStatus::Generating;
        self.content.clear();
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(600)).await;
            if this
                .update(cx, |page, cx| {
                    page.status = AIResponseStatus::Streaming;
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            let full = SAMPLE_RESPONSE_MARKDOWN;
            let mut length = 0;
            loop {
                cx.background_executor().timer(Duration::from_millis(50)).await;
                length += 28;
                let done = length >= full.len();
                let alive = this.update(cx, |page, cx| {
                    if done {
                        page.content = full.to_string();
                        page.status = AIResponseStatus::Complete;
                    } else {
                        page.content = full[..length].to_string();
                    }
                    cx.notify();
                });
                if done || alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn pick(&mut self, status: AIResponseStatus, cx: &mut Context<Self>) {
        if status == AIResponseStatus::Streaming {
            self.simulate_stream(cx);
            return;
        }
        self.status = status;
        if status == AIResponseStatus::Complete {
            self.content = SAMPLE_RESPONSE_MARKDOWN.to_string();
        }
        if status == AIResponseStatus::Error {
            self.content = "Rate limit exceeded: Please wait 12s before re-requesting.".to_string();
        }
        cx.notify();
    }
}

impl Render for AIResponsePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let sm = window.viewport_size().width >= px(640.);
        let states = [
            (AIResponseStatus::Complete, "Complete"),
            (AIResponseStatus::Streaming, "Streaming"),
            (AIResponseStatus::Generating, "Generating"),
            (AIResponseStatus::Error, "Error"),
        ];
        let state_buttons = states.map(|(status, label)| {
            let selected = self.status == status;
            div()
                .id(label)
                .px(px(10.))
                .py_1()
                .rounded(theme.rounded_md())
                .cursor_pointer()
                .map(|button| {
                    if selected {
                        button
                            .bg(theme.text_primary)
                            .text_color(theme.bg)
                            .font_weight(FontWeight::MEDIUM)
                    } else {
                        button
                            .text_color(theme.text_secondary)
                            .hover(|button| button.text_color(theme.text_primary).bg(theme.surface_hover))
                    }
                })
                .child(label)
                .on_click(cx.listener(move |page, _, _, cx| page.pick(status, cx)))
        });
        let deck = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(if sm { 12. } else { 10. }))
            .px(px(if sm { 20. } else { 14. }))
            .py(px(if sm { 12. } else { 10. }))
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(theme.border.opacity(0.6))
            .bg(theme.surface.opacity(0.4))
            .tw_text_xs()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().text_color(theme.text_secondary).child("State:"))
                    .children(state_buttons),
            )
            .child(
                div()
                    .id("simulate")
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px_3()
                    .py(px(6.))
                    .rounded(theme.rounded_lg())
                    .border_1()
                    .border_color(theme.border.opacity(0.7))
                    .hover(|button| button.bg(theme.surface_hover))
                    .text_color(theme.text_primary)
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .child(Icon::new(IconName::RotateCw).size(px(12.)).color(theme.text_primary))
                    .child("Simulate Stream")
                    .on_click(cx.listener(|page, _, _, cx| page.simulate_stream(cx))),
            );
        let page = cx.entity().downgrade();
        let response = AIResponse::new("ai-response")
            .status(self.status)
            .content(self.content.clone())
            .model_name(MODEL_NAME)
            .sources(sample_sources())
            .on_regenerate(move |_, cx| {
                page.update(cx, |page, cx| page.simulate_stream(cx)).ok();
            })
            .child(AIResponseHeader::new().model_badge(MODEL_NAME).timestamp("Just now"))
            .child(AIResponseToolsSummary::new(3).tools([
                AIResponseTool::new("read_codebase_tokens").duration("42ms"),
                AIResponseTool::new("verify_wcag_contrast").duration("88ms"),
                AIResponseTool::new("generate_motion_spec").duration("120ms"),
            ]))
            .child(AIResponseContent::new())
            .child(
                AIResponseSources::new()
                    .sources(sample_sources())
                    .default_expanded(true),
            )
            .child(AIResponseActions::new());
        div()
            .w_full()
            .max_w(px(672.))
            .mx_auto()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(if sm { 24. } else { 16. }))
            .py(px(if sm { 24. } else { 8. }))
            .child(deck)
            .child(response)
    }
}
