// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Lookbook Folder (<https://easyui.site/components/lookbook-folder>).
//!
//! ## Differences from EasyUI
//!
//! - The cover, the back folder and the ruled page are pictures: SVG documents with the gradients, blurs and shadows
//!   of EasyUI's CSS, rasterized once for each size of the folder on background threads. The folder appears when they
//!   are done, a fraction of a second after its first frame.
//! - While the cover turns, its picture is drawn in narrow upright strips, each as tall as `rotateY` and the
//!   `perspective` of 1400px make it there. While it rests at its tilt under the pointer, it is one picture, turned
//!   pixel by pixel. Its text is drawn letter by letter: a letter gets smaller and moves with the cover, and is not
//!   squeezed sideways. The back of the cover, seen faintly at the end of its turn, has no text.
//! - What `backdrop-filter: blur(9px)` shows through the closed cover is part of the cover's picture, so it moves with
//!   the cover's tilt on hover. As in a browser, the back folder is seen sharp once the cover starts to fade.
//! - The sizes are those of `sm:` and up (a window at least 640px wide), where the gallery runs.
//! - The page's close button is a tab stop only while the folder is open. In EasyUI, Tab also reaches it while it
//!   cannot be seen.
//! - The message cannot be selected (`select-text`): GPUI has no selectable text. The labels, `aria-expanded` and
//!   `aria-label` are not set.
//! - `prefers-reduced-motion`, which only fades the cover, is not followed: GPUI has no such setting. `className` is
//!   not offered.

mod art;

use std::rc::Rc;

use gpui::{
    AnyElement, App, AsyncWindowContext, Bounds, Corners, Div, ElementId, FontWeight, HoverListenerMode, Hsla,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, RenderOnce, SharedString, Styled, SvgRenderer, Task,
    TextRun, Window, canvas, div, point, prelude::*, px, relative, size,
};

use self::art::{COVER_RADII, Picture, Sheet, tilted};
use crate::card_canvas::{
    Camera, P2, Transform3, fill, fill_even_odd, hex, hexa, key, paint_linear_gradient, rounded_rect, soft_shadow,
    turned_rounded_rect, v3,
};
use crate::focus::{is_focus_visible, keyed_focus, outline};
use crate::icon::{Icon, IconName};
use crate::layout::Measured;
use crate::motion::{self, Spring, Tween};
use crate::pointer::{Hover, Pointer};
use crate::tailwind::{CYAN_400, SLATE_900, TEAL_700, TEAL_900};
use crate::text::{TrackedLine, TrackedText};
use crate::theme::ActiveTheme;

type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type SetOpen = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A folder of frosted plastic with a paperclip, a binder clip and papers peeking out: a click turns its cover open on
/// the spine and shows a ruled page with a message.
///
/// ```no_run
/// use egpui::LookbookFolder;
/// # fn view() -> impl gpui::IntoElement {
/// LookbookFolder::new("lookbook")
///     .title("DROP 02")
///     .message("See you in Tokyo.")
///     .on_open_change(|open, _, _| println!("{open}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct LookbookFolder {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    location_line: SharedString,
    tagline: SharedString,
    message: SharedString,
    signature: Option<SharedString>,
    child: Option<AnyElement>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenHandler>,
}

impl LookbookFolder {
    /// EasyUI's own folder, closed, keeping whether it is open. `id` tells it apart from the other elements of its
    /// parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: "DROP 01".into(),
            subtitle: "UNISEX CLOTHING COLLECTION".into(),
            location_line: "NEW YORK · 2026".into(),
            tagline: "MADE TO MOVE FREELY".into(),
            message: "Welcome to EasyUI".into(),
            signature: None,
            child: None,
            open: None,
            default_open: false,
            on_open_change: None,
        }
    }

    /// The title on the cover and at the top of the page.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// The cover's second line under the title: a place and a year (`locationLine`).
    pub fn location_line(mut self, line: impl Into<SharedString>) -> Self {
        self.location_line = line.into();
        self
    }

    /// The small line at the bottom left of the cover.
    pub fn tagline(mut self, tagline: impl Into<SharedString>) -> Self {
        self.tagline = tagline.into();
        self
    }

    /// The message on the page; `\n` starts a new line.
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    /// The small line at the bottom left of the page, which is the tagline when not given.
    pub fn signature(mut self, signature: impl Into<SharedString>) -> Self {
        self.signature = Some(signature.into());
        self
    }

    /// An element under the message (`children`).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    /// Whether the folder is open, kept by the parent: change it in [`LookbookFolder::on_open_change`] (`open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether a folder that keeps this itself starts open: its cover turns open as it first appears (`defaultOpen`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Runs `handler` when the user opens or closes the folder (`onOpenChange`).
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// The cover's spring, for its turn and for its opacity.
const HINGE: Spring = Spring::new(220., 26., 0.9);
/// `perspective`
const PERSPECTIVE: f32 = 1400.;

/// The box of the "Out of Order" lettering, on the cover and (before `scale-75`) on the page.
const LETTERING: (f32, f32) = (30. * 210. / 52., 30.);

/// The cover's angle under the pointer.
const TILT: f32 = -4.;
/// The cover's angle while the folder is open.
const OPEN: f32 = -104.;

/// The pictures of one size of the folder.
struct Pictures {
    sheet: Sheet,
    base: Option<Picture>,
    page: Option<Picture>,
    backdrop: Option<Picture>,
    cover: Option<Picture>,
    /// The closed cover at [`TILT`], made after the others.
    tilted: Option<Picture>,
}

#[derive(Default)]
struct Studio {
    /// The size the pictures were last asked for.
    asked: Option<Sheet>,
    made: Option<Rc<Pictures>>,
    _making: Option<Task<()>>,
}

/// The pictures for `sheet`. While they are made on background threads, the ones of the size before, or none.
fn pictures(id: &ElementId, sheet: Sheet, window: &mut Window, cx: &mut App) -> Option<Rc<Pictures>> {
    let studio = window.use_keyed_state(key(id, "pictures"), cx, |_, _| Studio::default());
    if studio.read(cx).asked != Some(sheet) {
        let (threads, renderer) = (cx.background_executor().clone(), cx.svg_renderer());
        let draw = |draw: fn(&Sheet, &SvgRenderer) -> Option<Picture>| {
            let renderer = renderer.clone();
            threads.spawn(async move { draw(&sheet, &renderer) })
        };
        let (base, page) = (draw(Sheet::base), draw(Sheet::paper));
        let (backdrop, cover) = (draw(Sheet::backdrop), draw(Sheet::cover));
        let weak = studio.downgrade();
        let making = window.spawn(cx, async move |cx| {
            let (base, page, backdrop, cover) = (base.await, page.await, backdrop.await, cover.await);
            let put = |tilted: Option<Picture>, cx: &mut AsyncWindowContext| {
                let made = Pictures {
                    sheet,
                    base: base.clone(),
                    page: page.clone(),
                    backdrop: backdrop.clone(),
                    cover: cover.clone(),
                    tilted,
                };
                weak.update_in(cx, |studio, window, cx| {
                    let before = studio.made.replace(Rc::new(made));
                    // The pictures of the size before are not drawn again.
                    if let Some(before) = before.filter(|before| before.sheet != sheet) {
                        let Pictures {
                            base,
                            page,
                            backdrop,
                            cover,
                            tilted,
                            ..
                        } = &*before;
                        for picture in [base, page, backdrop, cover, tilted].into_iter().flatten() {
                            window.drop_image(picture.image.clone()).ok();
                        }
                    }
                    cx.notify();
                })
                .ok();
            };
            put(None, cx);
            if let (Some(cover), Some(backdrop)) = (cover.clone(), backdrop.clone()) {
                let tilt = cx.background_executor().spawn(async move {
                    let turned = turned(sheet, (0., 0.), TILT);
                    tilted(&cover, &backdrop, sheet.h / 2., |x| turned.seen_at(x))
                });
                let tilt = tilt.await;
                put(tilt, cx);
            }
        });
        studio.update(cx, |studio, _| {
            studio.asked = Some(sheet);
            studio._making = Some(making);
        });
    }
    studio.read(cx).made.clone()
}

impl RenderOnce for LookbookFolder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let own = window.use_keyed_state(key(&id, "open"), cx, |_, _| self.default_open);
        let open = self.open.unwrap_or(*own.read(cx));
        let set_open: SetOpen = {
            let (controlled, on_open_change) = (self.open.is_some(), self.on_open_change);
            Rc::new(move |next, window, cx| {
                if !controlled {
                    own.update(cx, |own, cx| {
                        *own = next;
                        cx.notify();
                    });
                }
                if let Some(on_open_change) = &on_open_change {
                    on_open_change(&next, window, cx);
                }
            })
        };

        let measured = Measured::new(window, cx, key(&id, "box"));
        let scale = window.scale_factor();
        let mut sheet = Sheet {
            w: 0.,
            h: 0.,
            scale,
            wordmark: 0.,
            pushed: 0.,
        };
        let width = measured.width(cx, 304.).max(120.);
        sheet.w = sheet.snap(width);
        sheet.h = sheet.snap(width * 4. / 3.);
        let family = cx.theme().font_sans.clone();
        let mut lines = Vec::new();
        cover_text(
            &mut lines,
            &mut sheet,
            [&self.title, &self.subtitle, &self.location_line, &self.tagline],
            &family,
            window,
        );

        // The page's caption (`gap-2`, then the lettering's box) shrinks no further than its longest word.
        let caption = self.signature.unwrap_or(self.tagline);
        let word = longest_word(window, &caption, letters(&family, 6., FontWeight::MEDIUM, 0.14));
        sheet.pushed = (word + 8. + LETTERING.0 - (sheet.page().2 - 2. - 34. - 16.)).max(0.);

        let hover = Pointer::new(window, cx, key(&id, "hover"));
        let target = match (open, hover.hovered) {
            (true, _) => OPEN,
            (false, true) => TILT,
            (false, false) => 0.,
        };
        let turn = motion::animate_from(window, cx, key(&id, "turn"), 0., target, HINGE);
        let shown =
            motion::animate_from(window, cx, key(&id, "shown"), 1., if open { 0. } else { 1. }, HINGE).clamp(0., 1.);
        // `transition-opacity duration-200` and `transition-transform duration-300`
        let opened = if open { 1. } else { 0. };
        let page_opacity = motion::animate(window, cx, key(&id, "page"), opened, Tween::tailwind(0.2));
        let settle = motion::animate(window, cx, key(&id, "papers"), opened, Tween::tailwind(0.3));

        let made = pictures(&id, sheet, window, cx);
        let edge = if cx.theme().is_dark() {
            hexa(0xffffff, 0.15)
        } else {
            hexa(SLATE_900, 0.12)
        };
        let back = made.clone().map(|made| {
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let origin = pixel_origin(bounds, window);
                    paint_tab(window, made.sheet, origin);
                    paint_papers(window, made.sheet, origin, settle, edge);
                    if let Some(base) = &made.base {
                        paint_picture(window, base, origin);
                    }
                },
            )
            .absolute()
            .inset_0()
        });

        let focus = keyed_focus(window, cx, key(&id, "focus"), !open);
        let ring = is_focus_visible(&focus, window, cx);
        // A browser blurs what is behind the cover only while nothing around the blurred box is see-through.
        let frosted = shown >= 1.;
        let cover = made.clone().filter(|_| shown > 0.).map(|made| {
            div().absolute().inset_0().opacity(shown).child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let turned = turned(made.sheet, pixel_origin(bounds, window), turn);
                        if ring {
                            // `focus-visible:ring-2`
                            let around = |out: f32| {
                                let (w, h) = (made.sheet.w + 2. * out, made.sheet.h + 2. * out);
                                turned.outline(&rounded_rect(-out, -out, w, h, COVER_RADII.map(|r| r + out)))
                            };
                            fill_even_odd(window, &[around(2.), around(0.)], hexa(CYAN_400, 0.7));
                        }
                        let resting = made.tilted.as_ref().filter(|_| frosted && turn == TILT);
                        if let Some(tilted) = resting {
                            paint_picture(window, tilted, turned.camera.offset);
                        } else {
                            let backdrop = made.backdrop.as_ref().filter(|_| frosted);
                            for picture in backdrop.into_iter().chain(&made.cover) {
                                turned.paint(window, picture);
                            }
                        }
                        for line in &lines {
                            turned.write(window, line);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
        });
        // It keeps the focus while the folder is open, as EasyUI's button does, so that Shift-Tab goes to the page.
        let press = div()
            .id(key(&id, "cover"))
            .track_focus(&focus)
            .absolute()
            .inset_0()
            .when(!open, |press| {
                let set_open = set_open.clone();
                press
                    .cursor_pointer()
                    // `event.preventDefault()`: a press does not move the focus.
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(move |_, window, cx| set_open(true, window, cx))
            });

        let page = (page_opacity > 0.).then(|| {
            let content = PageContent {
                title: self.title,
                subtitle: self.subtitle,
                message: self.message,
                caption,
                child: self.child,
            };
            let content = content.build(&id, open, set_open, window, cx);
            let (left, top, w, h) = sheet.page();
            div()
                .absolute()
                .left(px(sheet.snap(left)))
                .top(px(top))
                .w(px(w))
                .h(px(h))
                .opacity(page_opacity)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            if let Some(page) = made.as_ref().and_then(|made| made.page.as_ref()) {
                                paint_picture(window, page, pixel_origin(bounds, window));
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(content)
        });

        let mut folder = div().id(key(&id, "folder")).relative().w_full();
        folder.style().aspect_ratio = Some(3. / 4.);
        div()
            .id(id)
            .relative()
            .w_full()
            .max_w(px(336.))
            .mx_auto()
            .p_4()
            .font_family(family)
            .child(
                folder
                    .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .on_hover(hover.hover_listener())
                    .child(measured.probe())
                    .children(back)
                    .children(page)
                    .children(cover)
                    .child(press),
            )
    }
}

/// The top left of `bounds` at the nearest pixel, where GPUI draws a picture.
fn pixel_origin(bounds: Bounds<Pixels>, window: &Window) -> P2 {
    let scale = window.scale_factor();
    let at = |x: Pixels| (f32::from(x) * scale).round() / scale;
    (at(bounds.left()), at(bounds.top()))
}

/// Paints `picture`, whose box is counted from `origin`.
fn paint_picture(window: &mut Window, picture: &Picture, origin: P2) {
    let (x, y, w, h) = picture.area;
    let bounds = Bounds::new(point(px(origin.0 + x), px(origin.1 + y)), size(px(w), px(h)));
    let _ = window.paint_image(bounds, bounds, Corners::default(), picture.image.clone(), 0, false);
}

/// The tab at the right of the folder, under its papers.
fn paint_tab(window: &mut Window, sheet: Sheet, origin: P2) {
    let (x, y) = (origin.0 + sheet.w + 11. - 24., origin.1 + 0.56 * sheet.h);
    let (w, h) = (24., 0.38 * sheet.h);
    let shape = |grow: f32| {
        let radius = 7. + grow;
        rounded_rect(
            x - grow,
            y - grow,
            w + 2. * grow,
            h + 2. * grow,
            [0., radius, radius, 0.].map(|radius: f32| radius.max(0.)),
        )
    };
    // `shadow-md`
    for (y, blur, spread) in [(2., 4., -2.), (4., 6., -1.)] {
        soft_shadow(window, shape, (0., y), (blur, spread), hexa(0x000000, 0.1), None);
    }
    paint_linear_gradient(
        window,
        &shape(0.),
        (x, y, w, h),
        160.,
        &[(0., hex(0x5aa6b0)), (0.55, hex(0x245a62)), (1., hex(0x4b98a2))],
    );
    fill_even_odd(window, &[shape(0.), shape(-1.)], hexa(0xffffff, 0.15));
}

/// The two papers behind the folder, which straighten up as it opens (`opened` from 0 to 1).
fn paint_papers(window: &mut Window, sheet: Sheet, origin: P2, opened: f32, edge: Hsla) {
    let papers = [
        // `inset-x-[6%] top-[-11px] bottom-[-6px]`
        (
            [0.06 * sheet.w, -11., 0.94 * sheet.w, sheet.h + 6.],
            motion::lerp(-1.8, -0.5, opened),
            0xdce6f0,
        ),
        // `left-[12%] right-[-9px] top-[-7px] bottom-[-4px]`
        (
            [0.12 * sheet.w, -7., sheet.w + 9., sheet.h + 4.],
            motion::lerp(1.4, 0.4, opened),
            0xe9f0f6,
        ),
    ];
    for ([left, top, right, bottom], turn, color) in papers {
        let center = (origin.0 + (left + right) / 2., origin.1 + (top + bottom) / 2.);
        let shape = |grow: f32| {
            turned_rounded_rect(
                center,
                right - left + 2. * grow,
                bottom - top + 2. * grow,
                (4. + grow).max(0.),
                turn.to_radians(),
            )
        };
        // `shadow-sm`
        for (blur, spread) in [(2., -1.), (3., 0.)] {
            soft_shadow(window, shape, (0., 1.), (blur, spread), hexa(0x000000, 0.1), None);
        }
        fill(window, &shape(0.), hex(color));
        fill_even_odd(window, &[shape(0.), shape(-1.)], edge);
    }
}

/* ------------------------------------- The cover ------------------------------------ */

/// The cover turned `rotateY(angle)` on its left edge, seen through the folder's `perspective`.
struct Turned {
    sheet: Sheet,
    angle: f32,
    transform: Transform3,
    camera: Camera,
}

fn turned(sheet: Sheet, origin: P2, angle: f32) -> Turned {
    Turned {
        sheet,
        angle,
        transform: Transform3::IDENTITY.rotate_y(angle),
        camera: Camera {
            offset: origin,
            origin: (sheet.w / 2., sheet.h / 2.),
            distance: PERSPECTIVE,
        },
    }
}

impl Turned {
    /// Where the point (`x`, `y`) of the cover is drawn.
    fn at(&self, x: f32, y: f32) -> P2 {
        self.camera.project(self.transform.apply(v3(x, y, 0.)))
    }

    fn outline(&self, points: &[P2]) -> Vec<P2> {
        points.iter().map(|&(x, y)| self.at(x, y)).collect()
    }

    /// Whether the cover has turned past the viewer's eye.
    fn shows_back(&self) -> bool {
        self.at(self.sheet.w, 0.).0 < self.at(0., 0.).0
    }

    /// The `x` of the cover drawn at `x` of the folder, and how much larger the cover is drawn there.
    fn seen_at(&self, x: f32) -> (f32, f32) {
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let (distance, middle) = (PERSPECTIVE, self.sheet.w / 2.);
        let x = distance * x / (cos * distance - (x - middle) * sin);
        (x, distance / (distance + sin * x))
    }

    /// Paints a picture of the cover in upright strips.
    fn paint(&self, window: &mut Window, picture: &Picture) {
        /// How wide a strip of the cover is, in px. From behind, where a strip would be mirrored, it is drawn at most
        /// a fourth as wide, and is painted as it is.
        const STRIP: f32 = 4.;
        if self.angle == 0. {
            paint_picture(window, picture, self.camera.offset);
            return;
        }
        let (width, _) = picture.pixels();
        let (x, y, w, h) = picture.area;
        let across = w / width as f32;
        let strip = ((STRIP / across).round() as u32).max(1);
        let scale = window.scale_factor();
        // The strips share their edges, each at a whole pixel of the screen, so no gap shows between them.
        let edge = |pixel: u32| (self.at(x + pixel as f32 * across, 0.).0 * scale).round() / scale;
        let mut from = 0;
        while from < width {
            let to = (from + strip).min(width);
            let (a, b) = (edge(from), edge(to));
            let (left, right) = (a.min(b), a.max(b));
            if right > left {
                let middle = x + (from + to) as f32 / 2. * across;
                let (top, bottom) = (self.at(middle, y).1, self.at(middle, y + h).1);
                let stretch = (right - left) / (to - from) as f32;
                let strip = Bounds::new(point(px(left), px(top)), size(px(right - left), px(bottom - top)));
                let whole = Bounds::new(
                    point(px(left - from as f32 * stretch), px(top)),
                    size(px(width as f32 * stretch), px(bottom - top)),
                );
                let _ = window.paint_image(strip, whole, Corners::default(), picture.image.clone(), 0, false);
            }
            from = to;
        }
    }

    /// Paints a line of the cover's text, each letter where the cover has it.
    fn write(&self, window: &mut Window, text: &CoverLine) {
        if self.shows_back() {
            return;
        }
        for glyph in &text.line.glyphs {
            let x = text.x + f32::from(glyph.position.x);
            let y = text.baseline + f32::from(glyph.position.y);
            let (from, across, down) = (self.at(x, y), self.at(x + 1., y), self.at(x, y + 1.));
            let shrink = (across.0 - from.0).min(down.1 - from.1);
            // In quarters of a pixel, so that a moving cover does not ask for a new size of every letter each frame.
            let size = px((f32::from(text.line.font_size) * shrink * 4.).round() / 4.);
            if size < px(1.) {
                continue;
            }
            let at = point(px(from.0), px(from.1));
            let _ = if glyph.is_emoji {
                window.paint_emoji(at, glyph.font_id, glyph.id, size)
            } else {
                window.paint_glyph(at, glyph.font_id, glyph.id, size, text.color)
            };
        }
    }
}

/// A line of the cover's text and where it starts, from the cover's top left.
struct CoverLine {
    line: TrackedLine,
    x: f32,
    baseline: f32,
    color: Hsla,
}

/// Lays out the cover's title, subtitle, place and tagline, and fits the lettering beside the tagline into `sheet`.
fn cover_text(
    out: &mut Vec<CoverLine>,
    sheet: &mut Sheet,
    [title, subtitle, place, tagline]: [&SharedString; 4],
    family: &SharedString,
    window: &mut Window,
) {
    // `py-[10.5%] pl-[23%] pr-[8.5%]` in the cover's border, and `mt-[27%]` of what is left of its width.
    let inside = sheet.w - 2.;
    let left = 1. + 0.23 * inside;
    let width = (1. - 0.23 - 0.085) * inside;
    let mut top = 1. + 0.105 * inside + 0.27 * width;

    let set = |size: f32, weight: FontWeight, em: f32| letters(family, size, weight, em);
    let mut put = |line: TrackedLine, top: f32, height: f32, alpha: f32| {
        let baseline = top + f32::from(line.baseline_in(px(height)));
        out.push(CoverLine {
            line,
            x: left,
            baseline,
            color: hexa(0xffffff, alpha),
        });
    };

    for line in wrap(window, title, width, set(12., FontWeight::SEMIBOLD, 0.16)) {
        put(line, top, 18., 0.95);
        top += 18.;
    }
    for (gap, text) in [(6., subtitle), (2., place)] {
        top += gap;
        for line in wrap(window, text, width, set(7.5, FontWeight::MEDIUM, 0.16)) {
            put(line, top, 7.5 * 1.45, 0.75);
            top += 7.5 * 1.45;
        }
    }

    // The tagline and the lettering shrink in the same proportion to fit beside each other (`flex` with `gap-2`),
    // the tagline to its longest word.
    let small = set(6.5, FontWeight::MEDIUM, 0.14);
    let whole = f32::from(small(window, tagline.to_uppercase()).width);
    let longest = longest_word(window, tagline, &small);
    let (room, lettering) = (width - 8., LETTERING.0);
    let shrink = (room / (whole + lettering)).min(1.);
    let tag_width = (whole * shrink).max(longest);
    let lettering = (lettering * shrink).min(room - tag_width).max(0.);
    // A hundredth more, for the rounding of the widths.
    let lines = wrap(window, tagline, tag_width + 0.01, small);
    let bottom = sheet.h - 1. - 0.105 * inside - 2.;
    let mut top = bottom - 4. - 9.75 * lines.len() as f32;
    for line in lines {
        put(line, top, 9.75, 0.7);
        top += 9.75;
    }
    sheet.wordmark = lettering;
}

/// Shapes text of `size` and `weight`, its letters `em` apart.
fn letters(
    family: &SharedString,
    size: f32,
    weight: FontWeight,
    em: f32,
) -> impl Fn(&mut Window, String) -> TrackedLine + use<> {
    let font = gpui::Font {
        weight,
        ..gpui::font(family.clone())
    };
    move |window, text| {
        let run = TextRun {
            len: text.len(),
            font: font.clone(),
            color: hex(0xffffff),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        TrackedLine::shape(window, text.into(), px(size), run, px(size * em))
    }
}

/// The width of the longest word of `text` in capitals.
fn longest_word(window: &mut Window, text: &str, shape: impl Fn(&mut Window, String) -> TrackedLine) -> f32 {
    text.to_uppercase()
        .split_whitespace()
        .map(|word| f32::from(shape(window, word.to_string()).width))
        .fold(0., f32::max)
}

/// `text` in capitals, broken after its words into lines no wider than `width`.
fn wrap(
    window: &mut Window,
    text: &str,
    width: f32,
    shape: impl Fn(&mut Window, String) -> TrackedLine,
) -> Vec<TrackedLine> {
    let mut lines = Vec::new();
    let mut kept: Option<(String, TrackedLine)> = None;
    for word in text.to_uppercase().split_whitespace() {
        let longer = match &kept {
            Some((line, _)) => format!("{line} {word}"),
            None => word.to_string(),
        };
        let shaped = shape(window, longer.clone());
        match kept.take() {
            Some((_, line)) if shaped.width > px(width) => {
                lines.push(line);
                kept = Some((word.to_string(), shape(window, word.to_string())));
            }
            _ => kept = Some((longer, shaped)),
        }
    }
    lines.extend(kept.map(|(_, line)| line));
    lines
}

/* -------------------------------------- The page ------------------------------------- */

struct PageContent {
    title: SharedString,
    subtitle: SharedString,
    message: SharedString,
    /// The small line at the bottom left.
    caption: SharedString,
    child: Option<AnyElement>,
}

impl PageContent {
    fn build(self, id: &ElementId, open: bool, set_open: SetOpen, window: &mut Window, cx: &mut App) -> Div {
        let (dark, gray) = (hex(0x113a42), hex(0x45727b));
        let heading = div()
            .min_w_0()
            .child(
                div()
                    .text_size(px(10.))
                    .line_height(relative(1.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(dark)
                    .child(TrackedText::new(self.title.to_uppercase(), 0.16).wrap()),
            )
            .child(
                div()
                    .mt_0p5()
                    .text_size(px(6.5))
                    .line_height(relative(1.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(gray)
                    .child(TrackedText::new(self.subtitle.to_uppercase(), 0.15).truncate()),
            );
        // `whitespace-pre-line` keeps the line breaks and joins the spaces.
        let message: Vec<String> = self
            .message
            .split('\n')
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        let close = close_button(id, open, set_open.clone(), window, cx);
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded(px(4.))
            // The border is part of the page's picture.
            .p(px(1.))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .pl(px(34.))
                    .pr_3()
                    .pt(px(14.))
                    .child(heading)
                    .child(close),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .justify_between()
                    .pb_3()
                    .pl(px(34.))
                    .pr_4()
                    .pt_3()
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" {
                            set_open(false, window, cx);
                        }
                    })
                    .child(
                        div()
                            .child(
                                div()
                                    .text_size(px(14.5))
                                    .line_height(px(28.))
                                    .text_color(hex(0x0b2930))
                                    .child(TrackedText::new(message.join("\n"), -0.01).wrap()),
                            )
                            .children(self.child.map(|child| {
                                div()
                                    .mt(px(28.))
                                    .text_size(px(13.))
                                    .line_height(px(28.))
                                    .text_color(hex(0x28535c))
                                    .child(child)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .pb_0p5()
                                    .text_size(px(6.))
                                    .line_height(relative(1.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(gray)
                                    .child(TrackedText::new(self.caption.to_uppercase(), 0.14).wrap()),
                            )
                            // The lettering is part of the page's picture; its box is as large as before `scale-75`.
                            .child(div().flex_none().w(px(LETTERING.0)).h(px(LETTERING.1))),
                    ),
            )
    }
}

fn close_button(id: &ElementId, open: bool, set_open: SetOpen, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let id = key(id, "close");
    let focus = keyed_focus(window, cx, key(&id, "focus"), open);
    let ring = is_focus_visible(&focus, window, cx);
    // `transition-colors`
    let hover = Hover::colors(window, cx, key(&id, "hover"));
    div()
        .id(id)
        .track_focus(&focus)
        .relative()
        .flex()
        .flex_none()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(hover.mix(hexa(0x000000, 0.), hexa(TEAL_900, 0.1)))
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(hover.listener())
        .when(open, |button| {
            button
                .cursor_pointer()
                .on_click(move |_, window, cx| set_open(false, window, cx))
        })
        .child(
            Icon::new(IconName::X)
                .size(px(14.))
                .color(hover.mix(hex(0x45727b), hex(0x0b2930))),
        )
        .when(ring, |button| {
            button.child(outline(px(12.), 2., 0., hexa(TEAL_700, 0.5)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> Sheet {
        Sheet {
            w: 304.,
            h: 405.5,
            scale: 2.,
            wordmark: 114.,
            pushed: 0.,
        }
    }

    #[test]
    fn the_cover_turns_toward_the_viewer_on_its_left_edge() {
        let tilted = turned(sheet(), (0., 0.), -4.);
        // The spine stays where it is, and the right edge comes nearer: taller than the folder at both ends.
        assert_eq!(tilted.at(0., 0.), (0., 0.));
        let (top, bottom) = (tilted.at(304., 0.), tilted.at(304., 405.5));
        assert!(top.1 < -3. && bottom.1 > 408.5, "{top:?} {bottom:?}");
        assert!(!tilted.shows_back());
        assert!(turned(sheet(), (0., 0.), -104.).shows_back());
        // What is seen at a place is what is drawn there.
        for x in [-80., 0., 100., 304.] {
            let (seen, scale) = tilted.seen_at(tilted.at(x, 0.).0);
            assert!((seen - x).abs() < 0.01, "{x}: {seen}");
            let height = tilted.at(x, 405.5).1 - tilted.at(x, 0.).1;
            assert!((height - 405.5 * scale).abs() < 0.01, "{x}: {scale}");
        }
    }
}
