// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::ProfileCard;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ProfileCardPage).into()
}

struct ProfileCardPage;

impl Render for ProfileCardPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(448.)).mx_auto().child(
            ProfileCard::new("profile")
                .name("Suraj")
                .username("@surajmaurya_m")
                .description("Building EasyUI. Engineer.")
                .followers("200K")
                .posts("72")
                .website("easyui.site"),
        )
    }
}
