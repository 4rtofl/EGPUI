//! A page for each component. Each page is a view of its own, built the first time it is picked, so a page keeps
//! its state (an open accordion, a typed text) while another is shown.
//!
//! To add one: put `<module>.rs` here with `pub fn build(window: &mut Window, cx: &mut App) -> AnyView`, declare it
//! below, and add it to [`PAGES`] where its name falls in alphabetical order.

use egpui::{ActiveTheme, Theme};
use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div};

mod ai_agent_activity;
mod bookshelf;
mod button;
mod calendar;
mod date_picker;
mod mac_os_folder_cards;
mod package_box;
mod photo_box;
mod profile_card;
mod reveal_card;
mod spotlight_card;
mod stacked_cards;
mod story_card;

/// A page: EasyUI's name of the component, its slug (easyui.site/components/<slug>), and how to build it.
pub struct Page {
    pub name: &'static str,
    pub slug: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The pages, in the order of EasyUI's names.
pub const PAGES: &[Page] = &[
    Page {
        name: "AI Agent Activity",
        slug: "ai-agent-activity",
        build: ai_agent_activity::build,
    },
    Page {
        name: "Bookshelf",
        slug: "bookshelf",
        build: bookshelf::build,
    },
    Page {
        name: "Button",
        slug: "button",
        build: button::build,
    },
    Page {
        name: "Calendar",
        slug: "calendar",
        build: calendar::build,
    },
    Page {
        name: "Date Picker",
        slug: "date-picker",
        build: date_picker::build,
    },
    Page {
        name: "macOS Folder Cards",
        slug: "mac-os-folder-cards",
        build: mac_os_folder_cards::build,
    },
    Page {
        name: "Package Box",
        slug: "package-box",
        build: package_box::build,
    },
    Page {
        name: "Photo Box",
        slug: "photo-box",
        build: photo_box::build,
    },
    Page {
        name: "Profile Card",
        slug: "profile-card",
        build: profile_card::build,
    },
    Page {
        name: "Reveal Card",
        slug: "reveal-card",
        build: reveal_card::build,
    },
    Page {
        name: "Spotlight Card",
        slug: "spotlight-card",
        build: spotlight_card::build,
    },
    Page {
        name: "Stacked Cards",
        slug: "stacked-cards",
        build: stacked_cards::build,
    },
    Page {
        name: "Story Cards",
        slug: "story-card",
        build: story_card::build,
    },
];

/// A titled part of a page.
pub fn section(title: &'static str, cx: &App, content: impl IntoElement) -> impl IntoElement {
    let theme: &Theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().text_sm().text_color(theme.text_muted).child(title))
        .child(content)
}

/// Things in a row that wraps.
pub fn row(items: impl IntoIterator<Item = impl IntoElement>) -> impl IntoElement {
    div().flex().flex_wrap().items_center().gap_3().children(items)
}

/// The column the sections of a page stack in.
pub fn page() -> gpui::Div {
    div().flex().flex_col().gap_8()
}
