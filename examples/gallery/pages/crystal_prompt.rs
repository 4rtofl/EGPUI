// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::tailwind::{NEUTRAL_200, NEUTRAL_400, NEUTRAL_500, NEUTRAL_800, TailwindText};
use egpui::{ActiveTheme, CrystalPrompt, CrystalPromptSubmit};
use gpui::{
    AnyView, App, Context, Entity, FontWeight, HighlightStyle, StyledText, Task, Window, div, prelude::*, px, rgb,
};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| CrystalPromptPage::new(window, cx)).into()
}

/// easyui.site's demo (`crystal-prompt.demo.tsx`).
struct CrystalPromptPage {
    prompt: Entity<CrystalPrompt>,
    last_submitted: Option<CrystalPromptSubmit>,
}

impl CrystalPromptPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (submitted, dismissed) = (cx.weak_entity(), cx.weak_entity());
        let prompt = cx.new(|cx| {
            CrystalPrompt::new(window, cx)
                .on_submit(move |submit, _, cx| {
                    submitted
                        .update(cx, |this, cx| {
                            this.last_submitted = Some(submit.clone());
                            cx.notify();
                        })
                        .ok();
                    Task::ready(Ok(()))
                })
                .on_dismiss(move |_, cx| {
                    dismissed
                        .update(cx, |this, cx| {
                            this.last_submitted = None;
                            cx.notify();
                        })
                        .ok();
                })
        });
        Self {
            prompt,
            last_submitted: None,
        }
    }
}

impl Render for CrystalPromptPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let sent = self.last_submitted.as_ref().map(|submit| {
            let model = submit
                .model
                .as_ref()
                .map_or_else(|| "Auto".into(), |model| model.name.clone());
            let mut line = format!("Sent via {model}");
            let name = "Sent via ".len()..line.len();
            if !submit.text.is_empty() {
                line += &format!(": \u{201c}{}\u{201d}", submit.text);
            }
            match submit.files.len() {
                0 => {}
                1 => line += " (1 file)",
                files => line += &format!(" ({files} files)"),
            }
            let strong = HighlightStyle {
                color: Some(rgb(if dark { NEUTRAL_200 } else { NEUTRAL_800 }).into()),
                font_weight: Some(FontWeight::MEDIUM),
                ..Default::default()
            };
            div()
                .max_w_full()
                .text_center()
                .tw_text_xs()
                .text_color(rgb(if dark { NEUTRAL_400 } else { NEUTRAL_500 }))
                .child(StyledText::new(line).with_highlights([(name, strong)]))
        });
        // `mx-auto flex w-full max-w-2xl flex-col items-center gap-3 px-4 py-12`
        div()
            .w(px(672.))
            .max_w_full()
            .px_4()
            .py_12()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(self.prompt.clone())
            .children(sent)
    }
}
