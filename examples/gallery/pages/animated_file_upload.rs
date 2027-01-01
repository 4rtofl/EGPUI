// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use egpui::ActiveTheme;
use egpui::AnimatedFileUpload;
use egpui::animated_file_upload::{FileUploadStatus, FileUploadVariant, UploadFileItem};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*, px};

use super::{page, section};
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| AnimatedFileUploadPage::new(window, cx)).into()
}

struct AnimatedFileUploadPage {
    demo: Entity<AnimatedFileUpload>,
    compact: Entity<AnimatedFileUpload>,
    failing: Entity<AnimatedFileUpload>,
    disabled: Entity<AnimatedFileUpload>,
    /// What easyui.site's demo writes with `console.log`.
    log: Vec<SharedString>,
}

impl AnimatedFileUploadPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let page = cx.entity().downgrade();
        let log = move |line: String| {
            let page = page.clone();
            move |cx: &mut App| {
                page.update(cx, |page, cx| {
                    page.log.push(line.into());
                    cx.notify();
                })
                .ok();
            }
        };
        let (on_selected, on_uploaded) = (log.clone(), log);
        // easyui.site's demo (`animated-file-upload.demo.tsx`).
        let demo = cx.new(|cx| {
            AnimatedFileUpload::new(window, cx)
                .multiple(true)
                .accept("image/*,application/pdf")
                .max_size(15 * 1024 * 1024)
                .on_files_selected(move |files, _, cx| {
                    let names: Vec<_> = files
                        .iter()
                        .filter_map(|path| path.file_name())
                        .map(|name| name.to_string_lossy().into_owned())
                        .collect();
                    on_selected(format!("Selected: [{}]", names.join(", ")))(cx)
                })
                .on_upload_complete(move |file, _, cx| on_uploaded(format!("Uploaded: {}", file.name))(cx))
        });
        let compact = cx.new(|cx| {
            AnimatedFileUpload::new(window, cx)
                .variant(FileUploadVariant::Compact)
                .initial_files([
                    UploadFileItem::new("brand-guide", "brand-guide.pdf", 2_457_600)
                        .file_type("application/pdf")
                        .progress(100.)
                        .status(FileUploadStatus::Complete),
                    UploadFileItem::new("hero", "hero-shot.png", 4_404_019)
                        .file_type("image/png")
                        .progress(45.),
                    UploadFileItem::new("demo-reel", "demo-reel.mp4", 9_961_472)
                        .file_type("video/mp4")
                        .progress(92.)
                        .status(FileUploadStatus::Processing),
                    UploadFileItem::new("archive", "assets.zip", 41_943_040)
                        .file_type("application/zip")
                        .status(FileUploadStatus::Error)
                        .error_message("File exceeds maximum allowed size (25 MB)"),
                ])
        });
        // Fails after a second, at half way: the error shows the task's message, and retry runs it again.
        let failing = cx.new(|cx| {
            AnimatedFileUpload::new(window, cx)
                .variant(FileUploadVariant::Compact)
                .drop_title("Uploads fail here")
                .upload_handler(|_, progress, _, cx| {
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(Duration::from_millis(500)).await;
                        cx.update(|cx| progress.report(50., cx));
                        cx.background_executor().timer(Duration::from_millis(500)).await;
                        Err("Server rejected the file".into())
                    })
                })
        });
        let disabled = cx.new(|cx| {
            AnimatedFileUpload::new(window, cx)
                .variant(FileUploadVariant::Compact)
                .disabled(true)
        });
        Self {
            demo,
            compact,
            failing,
            disabled,
            log: Vec::new(),
        }
    }
}

impl Render for AnimatedFileUploadPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().text_secondary;
        // `w-full max-w-lg` as a width of its own: in a section as wide as its content, `w_full` leaves taffy to
        // center the section at a width it measured first, right of the middle.
        let narrow = |child: Entity<AnimatedFileUpload>| div().w(px(512.)).max_w_full().child(child);
        page()
            .child(
                div()
                    .py_4()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(narrow(self.demo.clone()))
                    .children(self.log.iter().rev().take(4).map(|line| {
                        div()
                            .tw_text_sm()
                            .text_color(muted)
                            .child(format!("console.log: {line}"))
                    })),
            )
            .child(section(
                "The props the demo leaves out: variant=\"compact\" and initialFiles",
                cx,
                narrow(self.compact.clone()),
            ))
            .child(section("uploadHandler that fails", cx, narrow(self.failing.clone())))
            .child(section("disabled", cx, narrow(self.disabled.clone())))
    }
}
