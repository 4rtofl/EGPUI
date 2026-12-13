//! The demo of easyui.site/components/advanced-data-table: a registry of 12 components, 5 to a page, with bulk
//! delete and export and a specifications drawer.

use std::sync::Arc;
use std::time::Duration;

use egpui::advanced_data_table::{AdvancedDataTable, AdvancedDataTableRow, ColumnAlign, ColumnDef, FilterOption};
use egpui::data_table::CellValue;
use egpui::{ActiveTheme, Icon, IconName, tailwind};
use gpui::{
    AnyView, App, Context, Entity, FontFeatures, FontWeight, Hsla, SharedString, Styled, Window, div, prelude::*, px,
    relative, rgb,
};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| AdvancedDataTablePage::new(window, cx)).into()
}

#[derive(Clone)]
struct ComponentRecord {
    id: &'static str,
    name: &'static str,
    category: &'static str,
    status: &'static str,
    downloads: &'static str,
    bundle_size: &'static str,
    rating: f64,
    author: &'static str,
    dependencies: &'static [&'static str],
}

impl AdvancedDataTableRow for ComponentRecord {
    fn id(&self) -> Option<SharedString> {
        Some(self.id.into())
    }

    fn value(&self, key: &str) -> CellValue {
        match key {
            "id" => self.id.into(),
            "name" => self.name.into(),
            "category" => self.category.into(),
            "status" => self.status.into(),
            "downloads" => self.downloads.into(),
            "bundleSize" => self.bundle_size.into(),
            "rating" => self.rating.into(),
            "author" => self.author.into(),
            _ => CellValue::Null,
        }
    }

    fn values(&self) -> Vec<CellValue> {
        vec![
            self.id.into(),
            self.name.into(),
            self.category.into(),
            self.status.into(),
            self.downloads.into(),
            self.bundle_size.into(),
            self.rating.into(),
            self.author.into(),
        ]
    }
}

const MOTION: &[&str] = &["framer-motion"];
const MOTION_ICONS: &[&str] = &["framer-motion", "lucide-react"];

#[allow(clippy::too_many_arguments)]
const fn record(
    id: &'static str,
    name: &'static str,
    category: &'static str,
    status: &'static str,
    downloads: &'static str,
    bundle_size: &'static str,
    rating: f64,
    author: &'static str,
    dependencies: &'static [&'static str],
) -> ComponentRecord {
    ComponentRecord {
        id,
        name,
        category,
        status,
        downloads,
        bundle_size,
        rating,
        author,
        dependencies,
    }
}

const SAMPLE_COMPONENTS_DATA: [ComponentRecord; 12] = [
    record(
        "comp_01",
        "AI Response",
        "AI",
        "New",
        "14,280",
        "3.4 KB",
        4.9,
        "EasyUI Core",
        MOTION_ICONS,
    ),
    record(
        "comp_02",
        "Advanced Data Table",
        "Interactive",
        "New",
        "18,920",
        "4.8 KB",
        5.0,
        "EasyUI Core",
        MOTION_ICONS,
    ),
    record(
        "comp_03",
        "Chat",
        "AI",
        "New",
        "12,450",
        "4.1 KB",
        4.9,
        "EasyUI Core",
        MOTION_ICONS,
    ),
    record(
        "comp_04",
        "AI Agent Activity",
        "AI",
        "New",
        "9,830",
        "3.1 KB",
        4.8,
        "EasyUI Core",
        MOTION_ICONS,
    ),
    record(
        "comp_05",
        "Magnetic Button",
        "Motion",
        "Stable",
        "42,100",
        "1.8 KB",
        4.9,
        "Design Systems Lab",
        MOTION,
    ),
    record(
        "comp_06",
        "Spotlight Card",
        "Motion",
        "Stable",
        "38,400",
        "1.5 KB",
        4.8,
        "Design Systems Lab",
        MOTION,
    ),
    record(
        "comp_07",
        "Morphing Dialog",
        "Interactive",
        "Stable",
        "29,300",
        "2.6 KB",
        4.9,
        "EasyUI Core",
        MOTION_ICONS,
    ),
    record(
        "comp_08",
        "Interactive Timeline",
        "Interactive",
        "Stable",
        "24,100",
        "3.8 KB",
        4.7,
        "DevOps Tooling",
        MOTION_ICONS,
    ),
    record(
        "comp_09",
        "Animated Tabs",
        "Layout",
        "Stable",
        "51,200",
        "1.4 KB",
        5.0,
        "EasyUI Core",
        MOTION,
    ),
    record(
        "comp_10",
        "Notification Stack",
        "Interactive",
        "Stable",
        "31,800",
        "2.9 KB",
        4.8,
        "Design Systems Lab",
        MOTION_ICONS,
    ),
    record(
        "comp_11",
        "Floating Action Dock",
        "Layout",
        "Stable",
        "22,400",
        "2.2 KB",
        4.7,
        "Apple HIG Concepts",
        MOTION,
    ),
    record(
        "comp_12",
        "Origin Dropdown",
        "Form",
        "Beta",
        "16,700",
        "2.5 KB",
        4.6,
        "Form Primitives",
        MOTION_ICONS,
    ),
];

fn tabular(mut element: gpui::Div) -> gpui::Div {
    element.text_style().get_or_insert_with(Default::default).font_features =
        Some(FontFeatures(Arc::new(vec![("tnum".into(), 1)])));
    element
}

fn text(value: &CellValue) -> SharedString {
    match value {
        CellValue::Text(text) => text.clone(),
        _ => SharedString::default(),
    }
}

fn columns() -> Vec<ColumnDef<ComponentRecord>> {
    vec![
        ColumnDef::new("name", "Component")
            .accessor_key("name")
            .sortable(true)
            .cell(|row: &ComponentRecord, _, _, cx| {
                let theme = cx.theme();
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_primary)
                            .child(row.name),
                    )
                    .when(row.status == "New", |cell| {
                        cell.child(
                            div()
                                .px_2()
                                .py(px(2.))
                                .text_size(px(11.))
                                .line_height(relative(4. / 3.))
                                .rounded_full()
                                .bg(theme.surface_raised.opacity(0.6))
                                .text_color(theme.text_secondary)
                                .border_1()
                                .border_color(theme.border.opacity(0.5))
                                .child("New"),
                        )
                    })
            }),
        ColumnDef::new("category", "Category")
            .accessor_key("category")
            .sortable(true)
            .filterable(true)
            .filter_options(
                ["Motion", "AI", "Interactive", "Layout", "Form"].map(|value| FilterOption::new(value, value)),
            )
            .cell(|_, value, _, cx| div().text_color(cx.theme().text_secondary).child(text(value))),
        ColumnDef::new("downloads", "Weekly Installs")
            .accessor_key("downloads")
            .sortable(true)
            .align(ColumnAlign::Right)
            .cell(|_, value, _, cx| {
                tabular(div())
                    .text_color(cx.theme().text_primary.opacity(0.85))
                    .child(text(value))
            }),
        ColumnDef::new("bundleSize", "Gzip Size")
            .accessor_key("bundleSize")
            .sortable(true)
            .align(ColumnAlign::Right)
            .cell(|_, value, _, cx| tabular(div()).text_color(cx.theme().text_secondary).child(text(value))),
        ColumnDef::new("status", "Status")
            .accessor_key("status")
            .sortable(true)
            .filterable(true)
            .filter_options(["Stable", "New", "Beta"].map(|value| FilterOption::new(value, value)))
            .cell(|_, value, _, cx| {
                let theme = cx.theme();
                let status = text(value);
                let dot: Hsla = match status.as_ref() {
                    "Stable" => rgb(tailwind::EMERALD_500).into(),
                    "New" => theme.text_primary,
                    _ => rgb(tailwind::AMBER_500).into(),
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_xs()
                    .text_color(theme.text_secondary)
                    .child(div().size(px(6.)).rounded_full().bg(dot))
                    .child(status)
            }),
    ]
}

/// `renderSubComponent`: the specifications of a component.
fn specifications(row: &ComponentRecord, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let sm = window.viewport_size().width >= px(640.);
    let tile = |label: &'static str| {
        div()
            .min_w_0()
            .p_3()
            .rounded(theme.rounded_lg())
            .bg(theme.surface.opacity(0.4))
            .border_1()
            .border_color(theme.border.opacity(0.4))
            .child(
                div()
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.text_secondary)
                    .child(label),
            )
    };
    let strong = |value: &'static str| {
        div()
            .mt_1()
            .text_sm()
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text_primary)
            .child(value)
    };
    div()
        .p_4()
        .rounded(theme.rounded_xl())
        .border_1()
        .border_color(theme.border.opacity(0.5))
        .bg(theme.surface_raised.opacity(0.2))
        .flex()
        .flex_col()
        .gap_3()
        .text_xs()
        .line_height(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(theme.border.opacity(0.4))
                .pb(px(10.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_primary)
                        .child(format!("{} Specifications", row.name)),
                )
                .child(
                    div()
                        .text_color(theme.text_secondary)
                        .child(format!("Author: {}", row.author)),
                ),
        )
        .child(
            div()
                .grid()
                .grid_cols(if sm { 3 } else { 1 })
                .gap_3()
                .pt_1()
                .child(tile("Tree-shake efficiency").child(tabular(strong("99.4%"))))
                .child(
                    tile("Dependencies").child(
                        div()
                            .mt_1()
                            .truncate()
                            .text_color(theme.text_primary.opacity(0.8))
                            .child(row.dependencies.join(", ")),
                    ),
                )
                .child(tile("Verification").child(strong("100% Verified"))),
        )
}

struct AdvancedDataTablePage {
    data: Vec<ComponentRecord>,
    table: Entity<AdvancedDataTable<ComponentRecord>>,
    /// `actionMessage`.
    message: Option<SharedString>,
}

impl AdvancedDataTablePage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let data = SAMPLE_COMPONENTS_DATA.to_vec();
        let delete = cx.entity().downgrade();
        let export = delete.clone();
        let table = cx.new(|cx| {
            AdvancedDataTable::new("component-registry", data.clone(), columns(), window, cx)
                .title("Component Registry")
                .default_page_size(5)
                .on_bulk_delete(move |ids, _, cx| {
                    let ids: Vec<SharedString> = ids.to_vec();
                    delete
                        .update(cx, |page, cx| {
                            page.data.retain(|item| !ids.iter().any(|id| id.as_ref() == item.id));
                            let data = page.data.clone();
                            page.table.update(cx, |table, cx| table.set_data(data, cx));
                            page.say(format!("Removed {} selected record(s) from table.", ids.len()), cx);
                        })
                        .ok();
                })
                .on_bulk_export(move |ids, _, cx| {
                    export
                        .update(cx, |page, cx| {
                            let selected = page
                                .data
                                .iter()
                                .filter(|item| ids.iter().any(|id| id.as_ref() == item.id))
                                .count();
                            page.say(format!("Exported {selected} records as JSON payload."), cx);
                        })
                        .ok();
                })
                .render_sub_component(specifications)
        });
        Self {
            data,
            table,
            message: None,
        }
    }

    /// `setActionMessage(message)`, and `setTimeout(() => setActionMessage(null), 3000)`.
    fn say(&mut self, message: String, cx: &mut Context<Self>) {
        self.message = Some(message.into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            this.update(cx, |page, cx| {
                page.message = None;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for AdvancedDataTablePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let sm = window.viewport_size().width >= px(640.);
        div()
            .w_full()
            .max_w(px(896.))
            .min_w_0()
            .py(px(if sm { 24. } else { 8. }))
            .flex()
            .flex_col()
            .gap(px(if sm { 16. } else { 12. }))
            .children(self.message.clone().map(|message| {
                div()
                    .p_3()
                    .rounded(theme.rounded_lg())
                    .border_1()
                    .border_color(theme.border.opacity(0.6))
                    .bg(theme.surface.opacity(0.5))
                    .text_xs()
                    .line_height(px(16.))
                    .text_color(theme.text_primary)
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Icon::new(IconName::Check)
                            .size(px(14.))
                            .color(rgb(tailwind::EMERALD_500)),
                    )
                    .child(message)
            }))
            .child(self.table.clone())
    }
}
