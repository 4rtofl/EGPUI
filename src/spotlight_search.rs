//! EasyUI's Spotlight Search (<https://easyui.site/components/spotlight-search>): a search box over the window that
//! filters EasyUI's components, docs and actions (or items of your own) as you type, and runs the one picked.
//!
//! It is a view, as its search field is a [`TextInput`]. Open it with [`SpotlightSearch::set_open`]; it closes
//! itself when it asks to close (Escape, the ESC button, a press on the backdrop, an item run) and then runs
//! [`SpotlightSearch::on_open_change`] with `false` and [`SpotlightSearch::on_close`]:
//!
//! ```no_run
//! use egpui::{SpotlightSearch, SpotlightSearchItem};
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Page {
//!     search: Entity<SpotlightSearch>,
//! }
//!
//! impl Page {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let search = cx.new(|cx| {
//!             SpotlightSearch::new(window, cx)
//!                 .items([
//!                     SpotlightSearchItem::new("new", "New file", "Actions").action(|_, _| println!("new")),
//!                     SpotlightSearchItem::new("open", "Open…", "Actions"),
//!                 ])
//!                 .on_select(|item, _, _| println!("{}", item.title()))
//!                 .enable_global_shortcut(true)
//!         });
//!         Self { search }
//!     }
//! }
//! # impl Render for Page {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.search.clone() }
//! # }
//! ```
//!
//! # EasyUI との違い
//!
//! - `open` is [`SpotlightSearch::set_open`], and the search keeps whether it is open, with or without `open` in
//!   EasyUI. When it asks to close, it closes itself before it runs `onOpenChange(false)` and `onClose`: GPUI does not
//!   let the parent change the search from inside the search's own call. It runs them once per close; EasyUI runs
//!   them twice when one of its own items is picked (from the item's `action` and after it).
//! - `enableGlobalShortcut`'s window listener is GPUI's `intercept_keystrokes`: ⌘K (Ctrl+K) toggles the search and
//!   Escape closes it, wherever the focus is.
//! - An item's `icon` is an [`IconName`], as the crate's other items take theirs. As in EasyUI, neither the icon nor
//!   the `shortcut` is drawn, and `recentSearches` is taken and not used.
//! - The `role`, `aria-*` and `id` attributes and `className` are left out. The dialog's differences are
//!   [`Dialog`]'s (no backdrop blur).
//! - As in EasyUI, the highlight under the selected row shows at once (its `motion.div` has a transition and nothing
//!   to animate), and the list does not scroll to the selected row as ↑ and ↓ move it.
//! - The panel keeps `shadow-elevated`, which easyui.site's stylesheet leaves without a shadow.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, ClickEvent, Context, ElementId, Entity, FocusHandle, FontWeight, IntoElement, ParentElement, Render,
    ScrollHandle, SharedString, Styled, Subscription, Window, div, point, prelude::*, px, relative,
};

use crate::catalog;
use crate::command_menu::GITHUB_URL;
use crate::dialog::{Dialog, DialogPlacement};
use crate::focus::{accepts_click, is_focus_visible, outline_with_border};
use crate::icon::{Icon, IconName};
use crate::motion;
use crate::motion::Tween;
use crate::scrollbar::{self, Scrollbar};
use crate::tailwind::{BREAKPOINT_SM, TailwindText};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::ActiveTheme;
use crate::truncate::TruncatedText;

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type SelectHandler = Rc<dyn Fn(&SpotlightSearchItem, &mut Window, &mut App) + 'static>;
type ComponentHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type DocsHandler = Rc<dyn Fn(Option<&str>, &mut Window, &mut App) + 'static>;

/// The most rows the list shows.
const MAX_RESULTS: usize = 20;

/// What one of EasyUI's own items does, besides closing the search.
#[derive(Clone, Debug, PartialEq)]
enum Builtin {
    Component(SharedString),
    Docs(&'static str),
    Github,
}

/// An item of a [`SpotlightSearch`] (EasyUI's `SpotlightSearchItem`).
#[derive(Clone)]
pub struct SpotlightSearchItem {
    id: SharedString,
    title: SharedString,
    category: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    shortcut: Vec<SharedString>,
    action: Option<ActionHandler>,
    builtin: Option<Builtin>,
}

impl SpotlightSearchItem {
    /// An item titled `title` in `category` (`Components`, `Documentation`, `Actions`, `Navigation` or another).
    /// `id` tells it apart from the other items.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, category: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: category.into(),
            description: None,
            icon: None,
            shortcut: Vec::new(),
            action: None,
            builtin: None,
        }
    }

    /// More text the search finds the item by (not drawn).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon (taken and not drawn, as in EasyUI).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Keys of a shortcut (taken and not drawn, as in EasyUI).
    pub fn shortcut(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.shortcut = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Runs `handler` when the item is picked, before [`SpotlightSearch::on_select`].
    pub fn action(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some(Rc::new(handler));
        self
    }

    /// The id.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// The title.
    pub fn title(&self) -> &SharedString {
        &self.title
    }

    /// The category.
    pub fn category(&self) -> &SharedString {
        &self.category
    }

    /// The description, if any.
    pub fn description_text(&self) -> Option<&SharedString> {
        self.description.as_ref()
    }

    /// The icon, if any.
    pub fn icon_name(&self) -> Option<IconName> {
        self.icon
    }

    /// The keys of the shortcut.
    pub fn shortcut_keys(&self) -> &[SharedString] {
        &self.shortcut
    }

    /// Whether `query` (in lower case) is in the title, the category or the description.
    fn matches(&self, query: &str) -> bool {
        self.title.to_lowercase().contains(query)
            || self.category.to_lowercase().contains(query)
            || self
                .description
                .as_ref()
                .is_some_and(|description| description.to_lowercase().contains(query))
    }
}

/// EasyUI's own items: the catalog's components, the docs, then the GitHub action.
fn default_items() -> Vec<SpotlightSearchItem> {
    let builtin = |id: String, title: &'static str, category: &'static str, builtin: Builtin| SpotlightSearchItem {
        builtin: Some(builtin),
        ..SpotlightSearchItem::new(id, title, category)
    };
    let mut items: Vec<SpotlightSearchItem> = catalog::entries()
        .map(|entry| {
            builtin(
                format!("comp-{}", entry.id),
                entry.name,
                "Components",
                Builtin::Component(entry.id.into()),
            )
        })
        .collect();
    items.extend(
        [
            ("doc-intro", "Introduction & Architecture", "introduction"),
            ("doc-quickstart", "Quick Start & CLI Installation", "quick-start"),
            ("doc-architecture", "Registry Engine & Sync Automation", "architecture"),
            (
                "doc-collaboration",
                "Contributing & Collaboration Guide",
                "collaboration",
            ),
        ]
        .into_iter()
        .map(|(id, title, topic)| builtin(id.into(), title, "Documentation", Builtin::Docs(topic))),
    );
    items.push(builtin(
        "action-github".into(),
        "View GitHub Repository",
        "Actions",
        Builtin::Github,
    ));
    items
}

/// The items `query` finds, at most [`MAX_RESULTS`]: the first ones when it is blank.
fn filter<'a>(items: &'a [SpotlightSearchItem], query: &str) -> Vec<&'a SpotlightSearchItem> {
    if query.trim().is_empty() {
        return items.iter().take(MAX_RESULTS).collect();
    }
    let query = query.to_lowercase();
    items
        .iter()
        .filter(|item| item.matches(&query))
        .take(MAX_RESULTS)
        .collect()
}

/// The search. See the [module](self).
pub struct SpotlightSearch {
    open: bool,
    query: Entity<TextInput>,
    selected: usize,
    custom_items: Option<Vec<SpotlightSearchItem>>,
    default_items: Vec<SpotlightSearchItem>,
    placeholder: SharedString,
    recent_searches: Vec<SharedString>,
    enable_global_shortcut: bool,
    on_open_change: Option<OpenChangeHandler>,
    on_close: Option<ActionHandler>,
    on_select: Option<SelectHandler>,
    on_select_component: Option<ComponentHandler>,
    on_navigate_docs: Option<DocsHandler>,
    esc: FocusHandle,
    esc_hovered: bool,
    scroll: ScrollHandle,
    shortcut: Option<Subscription>,
    _subscriptions: Vec<Subscription>,
}

impl SpotlightSearch {
    /// A closed search over EasyUI's own items.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder: SharedString = "Search components, guides, documentation...".into();
        // Tab goes on to the dialog, which keeps the focus inside it.
        let query = cx.new(|cx| {
            TextInput::new(window, cx)
                .placeholder(placeholder.clone())
                .tab_navigation(false)
        });
        let esc = cx.focus_handle().tab_stop(true);
        let subscriptions = vec![
            cx.subscribe_in(&query, window, Self::on_query),
            cx.on_focus(&esc, window, |_, _, cx| cx.notify()),
            cx.on_blur(&esc, window, |_, _, cx| cx.notify()),
        ];
        Self {
            open: false,
            query,
            selected: 0,
            custom_items: None,
            default_items: default_items(),
            placeholder,
            recent_searches: Vec::new(),
            enable_global_shortcut: false,
            on_open_change: None,
            on_close: None,
            on_select: None,
            on_select_component: None,
            on_navigate_docs: None,
            esc,
            esc_hovered: false,
            scroll: ScrollHandle::new(),
            shortcut: None,
            _subscriptions: subscriptions,
        }
    }

    /// The items to search, in place of EasyUI's own (`items`).
    pub fn items(mut self, items: impl IntoIterator<Item = SpotlightSearchItem>) -> Self {
        self.custom_items = Some(items.into_iter().collect());
        self
    }

    /// The search field's placeholder.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Recent searches (taken and not used, as in EasyUI).
    pub fn recent_searches(mut self, searches: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.recent_searches = searches.into_iter().map(Into::into).collect();
        self
    }

    /// Whether ⌘K (Ctrl+K) toggles the search and Escape closes it, wherever the focus is (`false`).
    pub fn enable_global_shortcut(mut self, enable: bool) -> Self {
        self.enable_global_shortcut = enable;
        self
    }

    /// Runs `handler` with whether the search is open, each time it opens or closes itself.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` each time the search closes itself.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the item picked, after its own action.
    pub fn on_select(mut self, handler: impl Fn(&SpotlightSearchItem, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with a component's id (its slug) when one of EasyUI's component items is picked.
    pub fn on_select_component(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select_component = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with a docs topic when one of EasyUI's docs items is picked.
    pub fn on_navigate_docs(mut self, handler: impl Fn(Option<&str>, &mut Window, &mut App) + 'static) -> Self {
        self.on_navigate_docs = Some(Rc::new(handler));
        self
    }

    /// The recent searches given.
    pub fn recent(&self) -> &[SharedString] {
        &self.recent_searches
    }

    /// Whether the search is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the search (`open`), running no handler. Opening empties the query and focuses the field
    /// 30ms later. Call it from a click or a key, not while drawing.
    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open == self.open {
            return;
        }
        self.open = open;
        if open {
            self.query.update(cx, |query, cx| query.clear(cx));
            self.selected = 0;
            self.scroll.set_offset(point(px(0.), px(0.)));
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(Duration::from_millis(30)).await;
                this.update_in(cx, |this, window, cx| {
                    if this.open {
                        this.query.update(cx, |input, cx| input.focus(window, cx));
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// `handleOpen`: opens the search and runs `onOpenChange(true)`.
    fn open_from_shortcut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_open(true, window, cx);
        if let Some(handler) = self.on_open_change.clone() {
            handler(&true, window, cx);
        }
    }

    /// `handleClose`: closes the search and runs `onOpenChange(false)` and `onClose`.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.set_open(false, window, cx);
        if let Some(handler) = self.on_open_change.clone() {
            handler(&false, window, cx);
        }
        if let Some(handler) = self.on_close.clone() {
            handler(window, cx);
        }
    }

    fn items_list(&self) -> &[SpotlightSearchItem] {
        self.custom_items.as_deref().unwrap_or(&self.default_items)
    }

    fn filtered_len(&self, cx: &App) -> usize {
        filter(self.items_list(), self.query.read(cx).value()).len()
    }

    /// Runs the item at `index` of the results: its action, `onSelect`, then closes.
    fn pick(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = filter(self.items_list(), self.query.read(cx).value())
            .get(index)
            .map(|item| (*item).clone())
        else {
            return;
        };
        if let Some(action) = item.action.clone() {
            action(window, cx);
        }
        match &item.builtin {
            Some(Builtin::Component(id)) => {
                if let Some(handler) = self.on_select_component.clone() {
                    handler(id, window, cx);
                }
            }
            Some(Builtin::Docs(topic)) => {
                if let Some(handler) = self.on_navigate_docs.clone() {
                    handler(Some(topic), window, cx);
                }
            }
            Some(Builtin::Github) => cx.open_url(GITHUB_URL),
            None => {}
        }
        if let Some(handler) = self.on_select.clone() {
            handler(&item, window, cx);
        }
        self.close(window, cx);
    }

    fn on_query(&mut self, _: &Entity<TextInput>, event: &TextInputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            TextInputEvent::Change => {
                self.selected = 0;
                cx.notify();
            }
            TextInputEvent::Escape => self.close(window, cx),
            TextInputEvent::Down | TextInputEvent::Up => {
                let len = self.filtered_len(cx);
                if len > 0 {
                    let step = if *event == TextInputEvent::Down { 1 } else { -1 };
                    self.selected = (self.selected as isize + step).rem_euclid(len as isize) as usize;
                    cx.notify();
                }
            }
            TextInputEvent::Enter => self.pick(self.selected, window, cx),
            _ => {}
        }
    }

    /// Registers or drops the window's ⌘K listener, as `enableGlobalShortcut` says.
    fn sync_shortcut(&mut self, cx: &mut Context<Self>) {
        if !self.enable_global_shortcut {
            self.shortcut = None;
            return;
        }
        if self.shortcut.is_some() {
            return;
        }
        let this = cx.entity().downgrade();
        self.shortcut = Some(cx.intercept_keystrokes(move |event, window, cx| {
            let keystroke = &event.keystroke;
            let toggle = keystroke.modifiers.secondary(cx) && keystroke.key == "k";
            let escape = keystroke.key == "escape" && !keystroke.modifiers.modified();
            if !toggle && !escape {
                return;
            }
            this.update(cx, |this, cx| {
                if toggle {
                    if this.open {
                        this.close(window, cx);
                    } else {
                        this.open_from_shortcut(window, cx);
                    }
                    cx.stop_propagation();
                } else if this.open {
                    this.close(window, cx);
                }
            })
            .ok();
        }));
    }
}

impl Render for SpotlightSearch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_shortcut(cx);
        let theme = cx.theme().clone();
        let id = cx.entity_id().as_u64() as usize;
        let placeholder = self.placeholder.clone();
        self.query.update(cx, |query, cx| {
            if query.placeholder_text() != &placeholder {
                query.set_placeholder(placeholder, cx);
            }
            query.set_placeholder_color(theme.text_muted);
        });
        let query_text = SharedString::from(self.query.read(cx).value().to_owned());
        let wide = window.viewport_size().width >= BREAKPOINT_SM;

        let esc_ring = is_focus_visible(&self.esc, window, cx);
        let esc_lit = motion::animate(
            window,
            cx,
            ("spotlight-esc", id),
            if self.esc_hovered { 1. } else { 0. },
            Tween::TAILWIND,
        );
        let esc = div()
            .id(("spotlight-esc-button", id))
            .track_focus(&self.esc)
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .px_1p5()
            .py_0p5()
            .rounded(theme.rounded())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .font_family(theme.font_mono.clone())
            .text_size(px(10.))
            .text_color(motion::mix_css(theme.text_muted, theme.text_primary, esc_lit))
            .cursor_pointer()
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.esc_hovered = *hovered;
                cx.notify();
            }))
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                if accepts_click(&this.esc, event, cx) {
                    this.close(window, cx);
                }
            }))
            .child("ESC")
            // `.focus-ring:focus-visible`.
            .when(esc_ring, |button| {
                button.child(outline_with_border(theme.rounded(), 1., 1., 1., theme.accent_ring))
            });

        let search = div()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(theme.border)
            .child(Icon::new(IconName::Search).size(px(16.)).color(theme.text_subtle))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(16.))
                    .text_color(theme.text_primary)
                    .child(self.query.clone()),
            )
            .child(esc);

        let items: Vec<SpotlightSearchItem> = filter(self.items_list(), &query_text).into_iter().cloned().collect();
        let selected = self.selected;
        let list = if items.is_empty() {
            div()
                .py_10()
                .flex()
                .justify_center()
                .tw_text_xs()
                .text_color(theme.text_muted)
                .child("No results found for ")
                .child(div().text_color(theme.text_primary).child(format!("\"{query_text}\"")))
                .into_any_element()
        } else {
            let rows = items.iter().enumerate().map(|(index, item)| {
                let is_selected = index == selected;
                let lit = motion::animate(
                    window,
                    cx,
                    (ElementId::from(("spotlight-row", id)), item.id.clone()),
                    if is_selected { 1. } else { 0. },
                    Tween::TAILWIND,
                );
                div()
                    .id(("spotlight-option", index))
                    .relative()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3p5()
                    .py_2p5()
                    .rounded(theme.rounded_xl())
                    .tw_text_sm()
                    .text_color(motion::mix_css(theme.text_secondary, theme.text_primary, lit))
                    .cursor_pointer()
                    .when(!is_selected, |row| row.hover(|row| row.text_color(theme.text_primary)))
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if *hovered && this.selected != index {
                            this.selected = index;
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| this.pick(index, window, cx)))
                    // The highlight pill.
                    .when(is_selected, |row| {
                        row.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(theme.rounded_xl())
                                .bg(theme.surface_hover)
                                .border_1()
                                .border_color(theme.border_hover),
                        )
                    })
                    .child(
                        div()
                            .relative()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(TruncatedText::new(item.title.clone())),
                    )
            });
            div().flex().flex_col().gap_0p5().children(rows).into_any_element()
        };

        let bar_id = ElementId::from(("spotlight-scrollbar", id));
        let shown = Scrollbar::shown(&self.scroll, true);
        Dialog::new(("spotlight-search", id))
            .open(self.open)
            .on_open_change(cx.listener(|this, open: &bool, window, cx| {
                if !*open {
                    this.close(window, cx);
                }
            }))
            .placement(DialogPlacement::Top {
                top: px(if wide { 96. } else { 64. }),
                side: px(16.),
            })
            .w_full()
            .max_w(px(512.))
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface_raised)
            .shadow(theme.shadow_elevated.clone())
            .overflow_hidden()
            .font_family(theme.font_sans.clone())
            .line_height(relative(1.5))
            .child(search)
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .id(("spotlight-list", id))
                            .max_h(px(340.))
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .p_1p5()
                            // Chrome takes the scrollbar's width from the list's content.
                            .when(shown, |list| list.pr(px(6. + scrollbar::WIDTH)))
                            .child(list),
                    )
                    // The list is the panel's last box: its `overflow-hidden` cuts the bar by the corner inside its
                    // border.
                    .when(shown, |parent| {
                        parent.child(
                            Scrollbar::new(bar_id.clone(), &self.scroll, true).end_corner(theme.rounded_2xl() - px(1.)),
                        )
                    })
                    .child(scrollbar::watch_overflow(bar_id, &self.scroll, true, shown, window, cx)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A blank query lists the first items, a query at most twenty: both easy to break unseen.
    #[test]
    fn a_blank_query_lists_the_first_twenty_and_a_query_filters_up_to_twenty() {
        let items = default_items();
        let first: Vec<_> = filter(&items, "   ").iter().map(|item| item.id.clone()).collect();
        assert_eq!(first.len(), MAX_RESULTS);
        assert_eq!(first[0], "comp-activity-feed");
        assert_eq!(filter(&items, "documentation").len(), 4);
        assert_eq!(filter(&items, "COMPONENTS").len(), MAX_RESULTS);
        assert!(filter(&items, "zzzz").is_empty());
    }
}
