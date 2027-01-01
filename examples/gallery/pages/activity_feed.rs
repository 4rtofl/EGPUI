// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::activity_feed::{ActivityActor, ActivityEvent, ActivityEventStatus, ActivityEventType};
use egpui::{ActiveTheme, ActivityFeed};
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};

use super::{page, section};
use egpui::TailwindText;

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| ActivityFeedPage::new(window, cx)).into()
}

/// easyui.site's demo's events (`activity-feed.demo.tsx`).
fn demo_events() -> Vec<ActivityEvent> {
    vec![
        ActivityEvent::new(
            "evt-1",
            ActivityEventType::Deploy,
            ActivityEventStatus::Success,
            "Production release v2.4.0 verified",
            "2 mins ago",
        )
        .duration("380ms")
        .trace_id("trc_98fa20")
        .description("All 32 edge clusters updated. Zero errors encountered.")
        .actor(ActivityActor::new("CI Pipeline").email("ci@easyui.dev"))
        .payload([
            ("version", "2.4.0".into()),
            ("sha", "8f3b2a".into()),
            ("regions", ["iad1", "sfo1", "fra1"].into()),
        ]),
        ActivityEvent::new(
            "evt-2",
            ActivityEventType::Security,
            ActivityEventStatus::Warning,
            "Token rotation required for API key",
            "14 mins ago",
        )
        .duration("12ms")
        .trace_id("trc_77b31c")
        .description("Secret key has exceeded 90-day recommended rotation window.")
        .actor(ActivityActor::new("Security Guard"))
        .payload([
            ("keyId", "key_prod_8819".into()),
            ("ageDays", 92.into()),
            ("action", "notify".into()),
        ]),
        ActivityEvent::new(
            "evt-3",
            ActivityEventType::Api,
            ActivityEventStatus::Success,
            "POST /v1/chat/completions 200 OK",
            "28 mins ago",
        )
        .duration("22ms")
        .trace_id("trc_55e10a")
        .description("Streaming token generation handled with 0.12s first-byte latency.")
        .actor(ActivityActor::new("External Client"))
        .payload([
            ("model", "easy-4o".into()),
            ("promptTokens", 140.into()),
            ("completionTokens", 420.into()),
        ]),
    ]
}

struct ActivityFeedPage {
    demo: Entity<ActivityFeed>,
    replay: Entity<ActivityFeed>,
    replayed: Option<SharedString>,
}

impl ActivityFeedPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let demo = cx.new(|cx| {
            ActivityFeed::new(window, cx)
                .events(demo_events())
                .enable_live_simulation(true)
        });
        let page = cx.entity().downgrade();
        let replay = cx.new(|cx| {
            ActivityFeed::new(window, cx)
                .events(demo_events())
                .enable_live_simulation(false)
                .enable_filters(false)
                .on_event_replay(move |event, _, cx| {
                    let title = event.title.clone();
                    page.update(cx, |page, cx| {
                        page.replayed = Some(title);
                        cx.notify();
                    })
                    .ok();
                })
        });
        Self {
            demo,
            replay,
            replayed: None,
        }
    }
}

impl Render for ActivityFeedPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().text_secondary;
        // The section is as wide as the page, as the demo: in a section as wide as its title, taffy lays out the
        // feed's header line at the wider width it measured first, past the card.
        page().child(div().w_full().child(self.demo.clone())).child(
            div().w_full().child(section(
                "The props the demo leaves out: onEventReplay, enableFilters={false}",
                cx,
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.replay.clone())
                    .children(
                        self.replayed
                            .clone()
                            .map(|title| div().tw_text_sm().text_color(muted).child(format!("replayed: {title}"))),
                    ),
            )),
        )
    }
}
