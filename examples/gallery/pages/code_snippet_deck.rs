// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{CodeSnippetDeck, SnippetItem, SnippetParameter};
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| CodeSnippetDeckPage {
        deck: cx.new(|cx| {
            CodeSnippetDeck::new(window, cx)
                .snippets([
                    SnippetItem::new("typescript", "TypeScript", "")
                        .filename("client.ts")
                        .highlight_lines([4, 5])
                        .code_with(|p| {
                            format!(
                                r#"import {{ EasyClient }} from "@easyui/sdk";

// Initialize resilient client
const client = new EasyClient({{
  apiKey: "{}",
  environment: "{}",
  streaming: {},
}});

// Stream AI generation with zero layout shift
const completion = await client.completions.create({{
  model: "easy-4o",
  prompt: "Synthesize dark UI telemetry dashboard",
}});"#,
                                p.text("apiKey").unwrap_or("sk_live_9981"),
                                p.text("env").unwrap_or("production"),
                                p.flag("stream"),
                            )
                        }),
                    SnippetItem::new("curl", "cURL", "")
                        .filename("stream.sh")
                        .highlight_lines([2])
                        .code_with(|p| {
                            format!(
                                r#"curl -X POST https://api.easyui.dev/v1/completions \
  -H "Authorization: Bearer {}" \
  -H "Content-Type: application/json" \
  -d '{{
  "model": "easy-4o",
  "environment": "{}",
  "stream": {}
  }}'"#,
                                p.text("apiKey").unwrap_or("sk_live_9981"),
                                p.text("env").unwrap_or("production"),
                                p.flag("stream"),
                            )
                        }),
                ])
                .parameters([
                    SnippetParameter::boolean("stream", "Stream response", true),
                    SnippetParameter::select(
                        "env",
                        "Environment",
                        "production",
                        ["production", "staging", "development"],
                    ),
                ])
                .default_language("typescript")
        }),
    })
    .into()
}

struct CodeSnippetDeckPage {
    deck: Entity<CodeSnippetDeck>,
}

impl Render for CodeSnippetDeckPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The page's demo (`code-snippet-deck.demo.tsx`): `w-full`.
        div().w_full().child(self.deck.clone())
    }
}
