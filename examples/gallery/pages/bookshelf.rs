// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

use egpui::{BookItem, BookTypeface, Bookshelf};
use gpui::{AnyView, App, Context, Window, div, prelude::*, rgb};

pub fn build(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| BookshelfPage).into()
}

struct BookshelfPage;

impl Render for BookshelfPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let book = |id: &'static str,
                    title: &'static str,
                    author: &'static str,
                    year: &'static str,
                    color: u32,
                    pages: u32,
                    rating: f32,
                    tags: &[&'static str],
                    typeface: BookTypeface,
                    description: &'static str| {
            BookItem::new(id, title, author, rgb(color))
                .year(year)
                .pages(pages)
                .rating(rating)
                .tags(tags.iter().copied())
                .typeface(typeface)
                .description(description)
        };
        let books = [
            book(
                "gatsby",
                "The Great Gatsby",
                "F. Scott Fitzgerald",
                "1925",
                0x1f3d36,
                280,
                4.3,
                &["Classic", "Fiction"],
                BookTypeface::Serif,
                "A summer of parties on Long Island, and the quiet ache behind all that light.",
            ),
            book(
                "pride",
                "Pride and Prejudice",
                "Jane Austen",
                "1813",
                0xe8dcc3,
                410,
                4.6,
                &["Romance", "Classic"],
                BookTypeface::Serif,
                "Wit, misjudgement, and manners: a love story about learning to see people clearly.",
            ),
            book(
                "moby",
                "Moby-Dick",
                "Herman Melville",
                "1851",
                0x1d2b4a,
                580,
                4.0,
                &["Adventure"],
                BookTypeface::Serif,
                "A whaling voyage that becomes an obsession, and a long argument with the sea.",
            ),
            book(
                "frankenstein",
                "Frankenstein",
                "Mary Shelley",
                "1818",
                0x4a2a45,
                300,
                4.2,
                &["Gothic", "Sci-fi"],
                BookTypeface::Serif,
                "A scientist makes a creature, then refuses to take responsibility for it.",
            ),
            book(
                "walden",
                "Walden",
                "Henry David Thoreau",
                "1854",
                0x7a8f78,
                340,
                4.1,
                &["Nature", "Essays"],
                BookTypeface::Sans,
                "Two years in a small cabin, and a case for living deliberately.",
            ),
        ];
        div().w_full().py_12().child(Bookshelf::new("featured-books", books))
    }
}
