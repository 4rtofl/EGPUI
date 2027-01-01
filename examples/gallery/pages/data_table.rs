// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The demo of easyui.site/components/data-table: 24 products sorted by revenue, 12 at a time.

use std::time::Duration;

use egpui::data_table::{
    CellValue, ColumnAlign, ColumnWidth, DataTable, DataTableColumn, DataTableRow, DeltaPill, RowId, Sort, Sparkline,
};
use egpui::tailwind::TailwindText;
use egpui::text::TrackedText;
use egpui::{ActiveTheme, focus, tailwind};
use gpui::{
    AnyView, App, Context, Entity, FontWeight, SharedString, Styled, Task, Window, div, prelude::*, px, relative, rgb,
};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| DataTablePage::new(window, cx)).into()
}

struct Product {
    id: i64,
    name: &'static str,
    category: &'static str,
    revenue: f64,
    orders: f64,
    conversion: f64,
    trend: Vec<f32>,
    change: f32,
}

impl DataTableRow for Product {
    fn id(&self) -> RowId {
        self.id.into()
    }

    fn value(&self, key: &str) -> CellValue {
        match key {
            "id" => self.id.into(),
            "name" => self.name.into(),
            "category" => self.category.into(),
            "revenue" => self.revenue.into(),
            "orders" => self.orders.into(),
            "conversion" => self.conversion.into(),
            // `String(row.trend)`: the numbers joined by commas, which the search matches too.
            "trend" => self
                .trend
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",")
                .into(),
            "change" => self.change.into(),
            _ => CellValue::Null,
        }
    }
}

const NAMES: [(&str, &str); 24] = [
    ("Aero Desk Lamp", "Lighting"),
    ("Linen Throw", "Textiles"),
    ("Oak Side Table", "Furniture"),
    ("Ceramic Mug Set", "Kitchen"),
    ("Studio Headphones", "Audio"),
    ("Merino Beanie", "Apparel"),
    ("Brass Planter", "Home"),
    ("Walnut Tray", "Kitchen"),
    ("Canvas Tote", "Accessories"),
    ("Pocket Notebook", "Stationery"),
    ("Noise Speaker", "Audio"),
    ("Wool Rug", "Textiles"),
    ("Pour-over Kit", "Kitchen"),
    ("Floor Lamp", "Lighting"),
    ("Leather Wallet", "Accessories"),
    ("Desk Mat", "Stationery"),
    ("Glass Carafe", "Kitchen"),
    ("Linen Shirt", "Apparel"),
    ("Wall Clock", "Home"),
    ("Bamboo Shelf", "Furniture"),
    ("Soy Candle", "Home"),
    ("Travel Mug", "Kitchen"),
    ("Camp Blanket", "Textiles"),
    ("Cork Coasters", "Home"),
];

/// The demo's `rng(seed)` (mulberry32), number for number.
fn rng(mut seed: i32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_add(0x6d2b79f5);
        let mut t = (seed ^ ((seed as u32) >> 15) as i32).wrapping_mul(1 | seed);
        t = t.wrapping_add((t ^ ((t as u32) >> 7) as i32).wrapping_mul(61 | t)) ^ t;
        ((t ^ ((t as u32) >> 14) as i32) as u32) as f64 / 4_294_967_296.
    }
}

/// JavaScript's `Math.round`.
fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn products() -> Vec<Product> {
    let mut r = rng(42);
    NAMES
        .iter()
        .enumerate()
        .map(|(i, &(name, category))| {
            let base = 800. + r() * 9200.;
            let trend: Vec<f64> = (0..14)
                .map(|k| round(base / 14. + (r() - 0.45) * (base / 22.) + k as f64 * (r() - 0.35) * 18.))
                .collect();
            let revenue = round(trend.iter().sum::<f64>() * 7.2);
            let orders = round(revenue / (28. + r() * 70.));
            let conversion = round((1.2 + r() * 5.6) * 10.) / 10.;
            let change = round((trend[13] / trend[0].max(1.) - 1.) * 1000.) / 10.;
            Product {
                id: i as i64 + 1,
                name,
                category,
                revenue,
                orders,
                conversion,
                trend: trend.iter().map(|&v| v as f32).collect(),
                change: change as f32,
            }
        })
        .collect()
}

/// `toLocaleString("en-US")` of a whole number: digits grouped by commas.
fn grouped(n: f64) -> String {
    let digits = format!("{}", n.abs() as i64);
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0. { format!("-{out}") } else { out }
}

fn columns() -> Vec<DataTableColumn<Product>> {
    vec![
        DataTableColumn::new("name", "Product")
            .primary(true)
            .cell(|row: &Product, _, _| {
                div()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .line_height(relative(1.25))
                    .child(div().truncate().child(row.name))
                    .child(
                        div()
                            .mt(px(2.))
                            .truncate()
                            .text_size(px(12.))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(rgb(tailwind::NEUTRAL_500))
                            .child(row.category),
                    )
            }),
        DataTableColumn::new("revenue", "Revenue")
            .align(ColumnAlign::Right)
            .cell(|row: &Product, _, _| div().tw_tabular_nums().child(format!("${}", grouped(row.revenue)))),
        DataTableColumn::new("orders", "Orders")
            .align(ColumnAlign::Right)
            .cell(|row: &Product, _, _| div().tw_tabular_nums().child(grouped(row.orders))),
        DataTableColumn::new("conversion", "Conv.")
            .align(ColumnAlign::Right)
            .hide_on_mobile(true)
            .cell(|row: &Product, _, _| div().tw_tabular_nums().child(format!("{:.1}%", row.conversion))),
        DataTableColumn::new("trend", "14-day trend")
            .sortable(false)
            .width(ColumnWidth::Px(132.))
            .full_width_on_mobile(true)
            .cell(|row: &Product, _, _| Sparkline::new(("trend", row.id as u64), row.trend.clone()).width(104.)),
        DataTableColumn::new("change", "Change")
            .align(ColumnAlign::Right)
            .width(ColumnWidth::Px(96.))
            .cell(|row: &Product, _, _| DeltaPill::new(row.change)),
    ]
}

struct DataTablePage {
    table: Entity<DataTable<Product>>,
    /// What the demo's `alert` says, shown below the table for a while.
    message: Option<SharedString>,
    clear_message: Option<Task<()>>,
}

impl DataTablePage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let page = cx.entity().downgrade();
        let table = cx.new(|cx| {
            DataTable::new("top-products", products(), columns(), window, cx)
                .default_sort(Sort::desc("revenue"))
                .page_size(12)
                .bulk_actions(move |ids, window, cx| {
                    // A `<button>` with the demo's `focus` classes: a tab stop, with `focus-visible:ring-2` and the
                    // page's outline after a key moved the focus to it.
                    let focus = window
                        .use_keyed_state("export-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                        .read(cx)
                        .clone();
                    let focused = focus::is_focus_visible(&focus, window, cx);
                    let theme = cx.theme();
                    let dark = theme.is_dark();
                    let radius = theme.rounded_xl();
                    let ring = if dark {
                        gpui::white().opacity(0.4)
                    } else {
                        gpui::Hsla::from(rgb(tailwind::NEUTRAL_400)).opacity(0.7)
                    };
                    let indicator = theme.indicator_active;
                    let count = ids.len();
                    let page = page.clone();
                    let click = focus.clone();
                    div()
                        .id("export")
                        .relative()
                        .h_9()
                        .px(px(14.))
                        .flex()
                        .items_center()
                        .rounded(radius)
                        .bg(rgb(if dark { 0xffffff } else { tailwind::NEUTRAL_900 }))
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(if dark { tailwind::NEUTRAL_900 } else { 0xffffff }))
                        .cursor_pointer()
                        .track_focus(&focus)
                        .child("Export")
                        .on_click(move |event, _, cx| {
                            if focus::accepts_click(&click, event, cx) {
                                page.update(cx, |page, cx| page.say(format!("Exporting {count} products"), cx))
                                    .ok();
                            }
                        })
                        .when(focused, |button| {
                            button
                                .child(focus::outline(radius, 2., 0., ring))
                                .child(focus::focus_visible(radius, indicator))
                        })
                })
        });
        Self {
            table,
            message: None,
            clear_message: None,
        }
    }

    fn say(&mut self, message: String, cx: &mut Context<Self>) {
        self.message = Some(message.into());
        self.clear_message = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            this.update(cx, |page, cx| {
                page.message = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for DataTablePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let muted = rgb(tailwind::NEUTRAL_500);
        div()
            .w_full()
            .max_w(px(1024.))
            .min_w_0()
            .py_2()
            .child(
                div()
                    .mb_5()
                    .child(
                        div()
                            .text_size(px(20.))
                            .line_height(px(30.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if dark {
                                tailwind::NEUTRAL_50
                            } else {
                                tailwind::NEUTRAL_900
                            }))
                            // `tracking-[-0.02em]`
                            .child(TrackedText::new("Top products", -0.02)),
                    )
                    .child(
                        div()
                            .mt_1()
                            .text_size(px(13.5))
                            .line_height(px(20.25))
                            .text_color(muted)
                            .child("Sort any column, select rows, or search. On a phone it turns into cards."),
                    ),
            )
            .child(self.table.clone())
            .children(
                self.message
                    .clone()
                    .map(|message| div().mt_3().text_size(px(13.)).text_color(muted).child(message)),
            )
    }
}
