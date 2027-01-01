// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::ModelPicker;
use egpui::model_picker::demo_models;
use gpui::{AnyView, App, Context, Entity, Window, div, prelude::*};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| ModelPickerPage {
        picker: cx.new(|cx| {
            // `ModelPickerDemo`: `value={id} onChange={setId}`.
            let this = cx.entity().downgrade();
            ModelPicker::new(window, cx)
                .models(demo_models())
                .value("claude")
                .on_change(move |id, _, _, cx| {
                    this.update(cx, |picker, cx| picker.set_value(id.clone(), cx)).ok();
                })
        }),
    })
    .into()
}

struct ModelPickerPage {
    picker: Entity<ModelPicker>,
}

impl Render for ModelPickerPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // `ModelPickerDemo`: `flex justify-center px-5 py-8`.
        div().flex().justify_center().px_5().py_8().child(self.picker.clone())
    }
}
