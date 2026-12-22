// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Glyph Matrix (<https://easyui.site/components/glyph-matrix>): columns of glyphs falling like digital
//! rain, each led by a glowing head and leaving a fading trail. Near the pointer the columns fall faster and their
//! glyphs brighten. It fills its parent; its children are centered over the rain.
//!
//! # Differences from EasyUI
//!
//! - The original draws characters over one another on a canvas, and every frame paints the background color at an
//!   opacity of `fadeRate`, which fades the characters of the previous frames. GPUI has no way to keep the previous
//!   frame's picture, so each cell keeps the characters drawn in it with their opacities, oldest first, and all of them
//!   are drawn every frame. To fade, the opacity of every character is multiplied by `1 - fadeRate`. When the same
//!   character is drawn in the same cell in the same color, the opacity of that one character is raised, as on the
//!   canvas.
//! - The original canvas holds its colors in 8 bits, so a faded character stops at a difference of about 8/255 from the
//!   background, and a faint trace stays without going away. Here a character that has faded to that opacity is
//!   removed. A cell keeps up to 12 characters, the newest ones.
//! - The glow of the leading character (the canvas's `shadowBlur: 8`) is drawn under the character as a blurred
//!   rectangular shadow of the character's size.
//! - As in the original, every draw fades the characters once, while the movement of the columns and the changing of
//!   the characters go by the elapsed time (up to 0.1 seconds each time). The length of the trails therefore depends on
//!   how fast the screen draws (on a 120 Hz screen they disappear in half the time they take at 60 Hz, and so does the
//!   original in Chrome).
//! - As in the original, when the props change, the characters drawn are erased and the columns are made again (this
//!   includes a change of `paused`, so when it is paused nothing is drawn).
//! - There is no `reset` or `togglePause` to call through a ref. `paused` is used to pause it.
//! - `full_page` is only accepted and does nothing (in the original too it is only in the type of the props and is not
//!   used).
//! - The colors take `Hsla` instead of CSS strings. The opacity of the falling characters' color and of the background
//!   color is not used, as with the original's `hexToRgba`.
//! - There is no IntersectionObserver to stop it when it leaves the screen, and still characters are not drawn under
//!   `prefers-reduced-motion`.

use std::{collections::HashMap, time::Instant};

use gpui::{
    AnyElement, App, Bounds, ContentMask, Corners, ElementId, FontId, GlyphId, Hsla, IntoElement, ParentElement,
    Pixels, RenderOnce, Rgba, SharedString, Styled, TextRun, Window, canvas, div, fill, font, point, prelude::*, px,
    size,
};

use crate::canvas_2d::{Rng, rgba};
use crate::theme::{self, ActiveTheme};

const DEFAULT_CHARSET: &str = "ｦｱｳｴｵｶｷｹｺｻｼｽｾｿﾀﾂﾃﾅﾆﾇﾈﾊﾋﾎﾏﾐﾑﾒﾓﾔﾕﾗﾘﾜ0123456789ABCDEF:・.\"=*+-<>¦｜XYZ";

/// How many glyphs a cell keeps, newest first.
const LAYERS_PER_CELL: usize = 12;

/// Columns of falling glyphs.
///
/// ```no_run
/// use egpui::GlyphMatrix;
/// use gpui::{ParentElement, Styled};
/// # fn view() -> impl gpui::IntoElement {
/// gpui::div().h_96().child(GlyphMatrix::new("rain").speed(1.2).child("Wake up, Neo..."))
/// # }
/// ```
#[derive(IntoElement)]
pub struct GlyphMatrix {
    id: ElementId,
    config: Config,
    opacity: f32,
    full_page: bool,
    children: Vec<AnyElement>,
}

/// What the rain is made from: the columns are made again, on a clean background, when it changes.
#[derive(Clone, PartialEq)]
struct Config {
    font_size: f32,
    color: Hsla,
    head_color: Hsla,
    background_color: Hsla,
    charset: SharedString,
    speed: f32,
    fade_rate: f32,
    interactive: bool,
    paused: bool,
}

/// EasyUI's earlier name for [`GlyphMatrix`].
pub type GlyphText = GlyphMatrix;

impl GlyphMatrix {
    /// Green (`#00FF66`) rain of katakana, digits and signs at 16px, with white heads, on `#050505`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            config: Config {
                font_size: 16.,
                color: rgba(0x00ff66, 1.).into(),
                head_color: gpui::white(),
                background_color: rgba(0x050505, 1.).into(),
                charset: DEFAULT_CHARSET.into(),
                speed: 1.,
                fade_rate: 0.06,
                interactive: true,
                paused: false,
            },
            opacity: 1.,
            full_page: false,
            children: Vec::new(),
        }
    }

    /// The size (px) of the glyphs, which is also the size of a cell of the grid.
    pub fn font_size(mut self, size: f32) -> Self {
        self.config.font_size = size;
        self
    }

    /// The color of the trails.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.config.color = color.into();
        self
    }

    /// The color of the glyph that leads each column, and of its glow.
    pub fn head_color(mut self, color: impl Into<Hsla>) -> Self {
        self.config.head_color = color.into();
        self
    }

    /// The color behind the rain, which the trails fade into.
    pub fn background_color(mut self, color: impl Into<Hsla>) -> Self {
        self.config.background_color = color.into();
        self
    }

    /// The characters the glyphs are picked from.
    pub fn charset(mut self, charset: impl Into<SharedString>) -> Self {
        self.config.charset = charset.into();
        self
    }

    /// How fast the columns fall (1 is EasyUI's pace).
    pub fn speed(mut self, speed: f32) -> Self {
        self.config.speed = speed;
        self
    }

    /// How much the trails fade each frame: lower makes longer trails.
    pub fn fade_rate(mut self, rate: f32) -> Self {
        self.config.fade_rate = rate;
        self
    }

    /// Whether the columns near the pointer fall faster and brighten.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.config.interactive = interactive;
        self
    }

    /// Stops the rain. As in EasyUI, the glyphs drawn so far are cleared.
    pub fn paused(mut self, paused: bool) -> Self {
        self.config.paused = paused;
        self
    }

    /// EasyUI's `fullPage`, which does nothing there either.
    pub fn full_page(mut self, full_page: bool) -> Self {
        self.full_page = full_page;
        self
    }

    /// The opacity of the whole rain, 0 to 1.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }
}

impl ParentElement for GlyphMatrix {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

struct Stream {
    y: f32,
    speed: f32,
    chars: Vec<char>,
    head_highlight: bool,
    next_mutation: f32,
}

/// A glyph drawn into a cell, and how opaque it still is.
#[derive(Clone, Copy)]
struct Layer {
    glyph: char,
    color: Rgba,
    alpha: f32,
    /// The color of its glow, for a column's head.
    glow: Option<Rgba>,
}

/// A glyph as the text system shapes it: the font may be a fallback, for the katakana.
struct Shaped {
    glyphs: Vec<(FontId, GlyphId, Pixels)>,
}

struct Rain {
    made_for: Option<(Config, f32, f32)>,
    streams: Vec<Stream>,
    rows: usize,
    /// `rows` cells for each column, top to bottom.
    cells: Vec<Vec<Layer>>,
    /// Where the pointer is over the rain, from its top left corner.
    pointer: Option<(f32, f32)>,
    bounds: Bounds<Pixels>,
    /// The time (ms) the steps have moved, and when the last one was.
    time: f32,
    last: Option<Instant>,
    rng: Rng,
    shaped: HashMap<char, Shaped>,
    /// The distance from the top of the em box to the baseline: canvas's `textBaseline: 'top'`.
    em_ascent: f32,
}

impl Config {
    fn charset(&self) -> Vec<char> {
        let chars: Vec<char> = self.charset.chars().collect();
        if chars.is_empty() { vec![' '] } else { chars }
    }
}

impl Rain {
    fn random_char(&mut self, charset: &[char]) -> char {
        charset[((self.rng.next() * charset.len() as f32) as usize).min(charset.len() - 1)]
    }

    fn stream(&mut self, config: &Config, charset: &[char], y: f32) -> Stream {
        let length = (self.rng.next() * 18. + 8.) as usize;
        let speed = (self.rng.next() * 0.7 + 0.6) * config.speed;
        Stream {
            y,
            speed,
            chars: (0..length).map(|_| self.random_char(charset)).collect(),
            head_highlight: self.rng.next() > 0.15,
            next_mutation: 0.,
        }
    }

    fn make(&mut self, config: &Config, width: f32, height: f32) {
        let charset = config.charset();
        let columns = (width / config.font_size).floor().max(0.) as usize;
        self.streams = (0..columns)
            .map(|_| {
                let y = self.rng.next() * -100.;
                self.stream(config, &charset, y)
            })
            .collect();
        self.rows = (height / config.font_size).floor() as usize + 1;
        self.cells = vec![Vec::new(); columns * self.rows];
        self.time = 0.;
        self.last = None;
    }

    /// Draws `glyph` into a cell as canvas does over what is there.
    fn draw(&mut self, column: usize, row: usize, layer: Layer) {
        let cell = &mut self.cells[column * self.rows + row];
        if let Some(top) = cell.last_mut()
            && top.glyph == layer.glyph
            && top.color == layer.color
            && top.glow == layer.glow
        {
            top.alpha = layer.alpha + (1. - layer.alpha) * top.alpha;
            return;
        }
        cell.push(layer);
        if cell.len() > LAYERS_PER_CELL {
            cell.remove(0);
        }
    }

    /// One frame of the original's render loop, `delta` seconds after the last: canvas fades the trails once a
    /// frame, and moves the columns and changes their glyphs by the time.
    fn step(&mut self, config: &Config, charset: &[char], height: f32, delta: f32) {
        self.time += delta * 1000.;
        let background: Rgba = config.background_color.into();
        let keep = 1. - config.fade_rate.clamp(0., 1.);
        for cell in &mut self.cells {
            for layer in cell.iter_mut() {
                layer.alpha *= keep;
            }
            // An 8-bit canvas stops fading a pixel once a fade step would change it by less than half a level.
            cell.retain(|layer| {
                if config.fade_rate <= 0. {
                    return true;
                }
                let gap = (layer.color.r - background.r)
                    .abs()
                    .max((layer.color.g - background.g).abs())
                    .max((layer.color.b - background.b).abs());
                layer.alpha * gap * 255. * config.fade_rate > 0.5
            });
        }

        let font_size = config.font_size;
        let pointer = self.pointer.filter(|_| config.interactive);
        let pointer_cell = pointer.map(|(x, y)| ((x / font_size).floor(), (y / font_size).floor()));
        let trail: Rgba = config.color.into();
        let head: Rgba = config.head_color.into();
        for i in 0..self.streams.len() {
            let near = pointer_cell.filter(|(column, _)| (column - i as f32).abs() <= 2.);
            let stream = &mut self.streams[i];
            let speed = if near.is_some() {
                stream.speed * 2.2
            } else {
                stream.speed
            };
            stream.y += speed * 22. * delta;
            if self.time > stream.next_mutation {
                let at = ((self.rng.next() * stream.chars.len() as f32) as usize).min(stream.chars.len() - 1);
                let glyph = charset[((self.rng.next() * charset.len() as f32) as usize).min(charset.len() - 1)];
                let stream = &mut self.streams[i];
                stream.chars[at] = glyph;
                stream.next_mutation = self.time + self.rng.next() * 120. + 40.;
            }

            let stream = &self.streams[i];
            let head_y = stream.y.floor() as i64;
            let length = stream.chars.len();
            let draws: Vec<(usize, Layer)> = (0..length)
                .filter_map(|j| {
                    let row = head_y - j as i64;
                    if row < 0 || row as f32 * font_size > height || row as usize >= self.rows {
                        return None;
                    }
                    let glyph = stream.chars[j];
                    let layer = if j == 0 && stream.head_highlight {
                        let color = if near.is_some() { rgba(0xffffff, 1.) } else { head };
                        Layer {
                            glyph,
                            color: Rgba { a: 1., ..color },
                            alpha: color.a,
                            glow: Some(head),
                        }
                    } else {
                        let mut alpha = (1. - j as f32 / length as f32).max(0.08);
                        if near.is_some_and(|(_, pointer_row)| (pointer_row - row as f32).abs() <= 3.) {
                            alpha = (alpha + 0.5).min(1.);
                        }
                        Layer {
                            glyph,
                            color: Rgba { a: 1., ..trail },
                            alpha,
                            glow: None,
                        }
                    };
                    Some((row as usize, layer))
                })
                .collect();
            for (row, layer) in draws {
                self.draw(i, row, layer);
            }

            if (head_y - length as i64) as f32 * font_size > height {
                let y = self.rng.next() * -30.;
                self.streams[i] = self.stream(config, charset, y);
            }
        }
    }

    fn shape(&mut self, glyph: char, config: &Config, family: &SharedString, window: &mut Window) {
        if self.shaped.contains_key(&glyph) {
            return;
        }
        let text: SharedString = glyph.to_string().into();
        let run = TextRun {
            len: text.len(),
            font: font(family.clone()),
            color: gpui::white(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window
            .text_system()
            .shape_line(text, px(config.font_size), &[run], None);
        let shaped = Shaped {
            glyphs: line
                .runs
                .iter()
                .flat_map(|run| run.glyphs.iter().map(|glyph| (run.font_id, glyph.id, glyph.position.x)))
                .collect(),
        };
        if self.em_ascent == 0. {
            let (ascent, descent) = (f32::from(line.ascent), f32::from(line.descent).abs());
            self.em_ascent = if ascent + descent > 0. {
                ascent * config.font_size / (ascent + descent)
            } else {
                config.font_size * 0.8
            };
        }
        self.shaped.insert(glyph, shaped);
    }

    fn paint(&mut self, config: &Config, family: &SharedString, bounds: Bounds<Pixels>, window: &mut Window) {
        let background: Rgba = config.background_color.into();
        window.paint_quad(fill(bounds, Hsla::from(background)));
        let font_size = config.font_size;
        let origin = bounds.origin;
        // The glows first, all under the glyphs: one batch of shadows, then one of glyphs.
        for column in 0..self.streams.len() {
            for row in 0..self.rows {
                for layer in &self.cells[column * self.rows + row] {
                    let Some(glow) = layer.glow else { continue };
                    let (w, h) = (font_size * 0.6, font_size * 0.72);
                    let x = column as f32 * font_size + font_size * 0.3 - w / 2.;
                    let top = row as f32 * font_size + self.em_ascent_or(font_size) - h;
                    window.paint_drop_shadows(
                        Bounds::new(point(origin.x + px(x), origin.y + px(top)), size(px(w), px(h))),
                        Corners::all(px(2.)),
                        // A canvas's `shadowBlur` blurs as CSS's `box-shadow` does: by half of it. The shadow is the
                        // glyph's alpha times `shadowColor`'s (`opacity` multiplies the color's alpha by it).
                        &[theme::shadow(
                            0.,
                            0.,
                            8.,
                            0.,
                            Hsla::from(glow).opacity(layer.alpha * 0.35),
                        )],
                    );
                }
            }
        }
        // Shape the glyphs seen for the first time, so that the cells can then be painted from the cache alone.
        let missing: Vec<char> = self
            .cells
            .iter()
            .flatten()
            .map(|layer| layer.glyph)
            .filter(|glyph| !self.shaped.contains_key(glyph))
            .collect();
        for glyph in missing {
            self.shape(glyph, config, family, window);
        }
        let size = px(font_size);
        let em_ascent = self.em_ascent;
        let columns = self.streams.len();
        for (index, cell) in self.cells.iter().enumerate().take(columns * self.rows) {
            let (column, row) = (index / self.rows, index % self.rows);
            let x = origin.x + px(column as f32 * font_size);
            let y = origin.y + px(row as f32 * font_size + em_ascent);
            for layer in cell {
                let Some(shaped) = self.shaped.get(&layer.glyph) else {
                    continue;
                };
                let color = Hsla::from(Rgba {
                    a: layer.alpha,
                    ..layer.color
                });
                for &(font_id, glyph_id, offset) in &shaped.glyphs {
                    window
                        .paint_glyph(point(x + offset, y), font_id, glyph_id, size, color)
                        .ok();
                }
            }
        }
    }

    fn em_ascent_or(&self, font_size: f32) -> f32 {
        if self.em_ascent > 0. {
            self.em_ascent
        } else {
            font_size * 0.8
        }
    }
}

impl RenderOnce for GlyphMatrix {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rain = window.use_keyed_state(self.id.clone(), cx, |_, _| Rain {
            made_for: None,
            streams: Vec::new(),
            rows: 0,
            cells: Vec::new(),
            pointer: None,
            bounds: Bounds::default(),
            time: 0.,
            last: None,
            rng: Rng::new(),
            shaped: HashMap::new(),
            em_ascent: 0.,
        });
        let family = cx.theme().font_mono.clone();
        let config = self.config;
        let interactive = config.interactive;
        let _ = self.full_page;

        let drawing = canvas(|_, _, _| {}, {
            let rain = rain.clone();
            move |bounds, _, window, cx| {
                let width = f32::from(bounds.size.width).floor().max(1.);
                let height = f32::from(bounds.size.height).floor().max(1.);
                rain.update(cx, |rain, _| {
                    rain.bounds = bounds;
                    let made_for = (config.clone(), width, height);
                    if rain.made_for.as_ref() != Some(&made_for) {
                        if rain
                            .made_for
                            .as_ref()
                            .is_none_or(|(old, _, _)| old.font_size != config.font_size)
                        {
                            rain.shaped.clear();
                            rain.em_ascent = 0.;
                        }
                        rain.make(&config, width, height);
                        rain.made_for = Some(made_for);
                    }
                    if !config.paused {
                        let charset = config.charset();
                        let now = Instant::now();
                        let delta = rain
                            .last
                            .replace(now)
                            .map_or(0., |last| now.saturating_duration_since(last).as_secs_f32().min(0.1));
                        rain.step(&config, &charset, height, delta);
                    }
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        rain.paint(&config, &family, bounds, window)
                    });
                });
                if !config.paused {
                    window.request_animation_frame();
                }
            }
        })
        .absolute()
        .inset_0()
        .size_full();

        div()
            .id(self.id)
            .relative()
            .size_full()
            .min_h(px(200.))
            .overflow_hidden()
            .opacity(self.opacity)
            .when(interactive, |root| {
                root.on_mouse_move({
                    let rain = rain.clone();
                    move |event, _, cx| {
                        rain.update(cx, |rain, _| {
                            let at = event.position - rain.bounds.origin;
                            rain.pointer = Some((f32::from(at.x), f32::from(at.y)));
                        });
                    }
                })
                .on_hover(move |hovered, _, cx| {
                    if !hovered {
                        rain.update(cx, |rain, _| rain.pointer = None);
                    }
                })
            })
            .child(drawing)
            .when(!self.children.is_empty(), |root| {
                root.child(
                    div()
                        .relative()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(self.children),
                )
            })
    }
}
