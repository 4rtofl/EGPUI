//! EasyUI's Avatar Stack (<https://easyui.site/components/avatar-stack>).
//!
//! ## EasyUI との違い
//!
//! - 重なりの順（`z-index`）を描く順で表すために、丸は `absolute` で横に並べています。並びの幅は、丸の数と大きさと
//!   重なりから決めています
//! - hover した丸の 1.25 倍は、丸の中心を保って幅・高さと頭文字の大きさを変えています。名札の 0.85 倍からの出方も、
//!   名札の大きさと文字の大きさを変えています
//! - 名札の下の三角（`rotate-45` の四角）は `canvas` で描いています
//! - `src` の画像は GPUI の `img` で読みます。URL の画像は、アプリに HTTP の client があるときに読めます。読めない
//!   間は頭文字を出します
//! - `object-cover` は、読んだ画像の真ん中の正方形を切り出して描いています。GPUI の `ObjectFit::Cover` は画像全体を
//!   丸より大きな四角に描き、丸で切らないので、縦長の写真が丸の上下にはみ出します

use std::sync::Arc;

use gpui::{
    App, ElementId, FontWeight, Hsla, Image, ImageFormat, ImageSource, ImgResourceLoader, IntoElement, ObjectFit,
    ParentElement, PathBuilder, RenderOnce, SharedString, Styled, StyledImage, Window, canvas, div, img, point,
    prelude::*, px, rgb,
};

use crate::motion::{self, Spring};
use crate::focus;
use crate::pressable::{border_box, child_id};
use crate::theme::{ActiveTheme, shadow};

/// A person in an [`AvatarStack`].
#[derive(Clone, Debug)]
pub struct AvatarStackItem {
    id: SharedString,
    src: Option<SharedString>,
    alt: Option<SharedString>,
    name: Option<SharedString>,
    fallback: Option<SharedString>,
}

impl AvatarStackItem {
    /// A person named `id`, shown by the initials of their `alt`.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            src: None,
            alt: None,
            name: None,
            fallback: None,
        }
    }

    /// The picture: a path of the app's assets, a file or a URL.
    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(src.into());
        self
    }

    /// The short name, whose initials stand in for a missing picture.
    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    /// The name on the tooltip (`alt` when missing).
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The text in place of the initials.
    pub fn fallback(mut self, fallback: impl Into<SharedString>) -> Self {
        self.fallback = Some(fallback.into());
        self
    }
}

/// The size of each circle in an [`AvatarStack`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AvatarStackSize {
    /// 28px.
    Sm,
    /// 36px.
    Md,
    /// 44px.
    #[default]
    Lg,
    /// 56px.
    Xl,
}

impl AvatarStackSize {
    /// The diameter, the font size and its line height.
    fn metrics(self) -> (f32, f32, f32) {
        match self {
            AvatarStackSize::Sm => (28., 12., 16.),
            AvatarStackSize::Md => (36., 14., 20.),
            AvatarStackSize::Lg => (44., 16., 24.),
            AvatarStackSize::Xl => (56., 18., 28.),
        }
    }
}

/// How far each circle of an [`AvatarStack`] slides under the one before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AvatarStackOverlap {
    /// 8px.
    Sm,
    /// 12px.
    #[default]
    Md,
    /// 16px.
    Lg,
}

impl AvatarStackOverlap {
    fn px(self) -> f32 {
        match self {
            AvatarStackOverlap::Sm => 8.,
            AvatarStackOverlap::Md => 12.,
            AvatarStackOverlap::Lg => 16.,
        }
    }
}

/// Overlapping avatar circles; the hovered one lifts with a name tooltip, and a +N circle counts the rest.
///
/// ```no_run
/// use egpui::{AvatarStack, AvatarStackItem};
/// # fn view() -> impl gpui::IntoElement {
/// AvatarStack::new(
///     "team",
///     [
///         AvatarStackItem::new("1").name("Elena Rostova").alt("Elena"),
///         AvatarStackItem::new("2").name("Marcus Chen").alt("Marcus"),
///     ],
/// )
/// # }
/// ```
#[derive(IntoElement)]
pub struct AvatarStack {
    id: ElementId,
    avatars: Vec<AvatarStackItem>,
    max: usize,
    size: AvatarStackSize,
    overlap: AvatarStackOverlap,
    show_count: bool,
    show_tooltip: bool,
}

impl AvatarStack {
    /// A stack of `avatars`, showing at most 5.
    pub fn new(id: impl Into<ElementId>, avatars: impl IntoIterator<Item = AvatarStackItem>) -> Self {
        Self {
            id: id.into(),
            avatars: avatars.into_iter().collect(),
            max: 5,
            size: AvatarStackSize::default(),
            overlap: AvatarStackOverlap::default(),
            show_count: true,
            show_tooltip: true,
        }
    }

    /// How many circles to show before the +N circle.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// The size of each circle.
    pub fn size(mut self, size: AvatarStackSize) -> Self {
        self.size = size;
        self
    }

    /// How far the circles overlap.
    pub fn overlap(mut self, overlap: AvatarStackOverlap) -> Self {
        self.overlap = overlap;
        self
    }

    /// Shows a +N circle for the avatars past `max`.
    pub fn show_count(mut self, show: bool) -> Self {
        self.show_count = show;
        self
    }

    /// Shows the name above the hovered circle.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }
}

/// EasyUI's `getInitials`: the first letters of the first two words, `?` without a name.
fn initials(name: Option<&str>) -> String {
    let Some(name) = name else {
        return "?".into();
    };
    name.split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

const TOOLTIP: u32 = 0x121214;

impl RenderOnce for AvatarStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let theme = cx.theme().clone();
        let (diameter, font, line) = self.size.metrics();
        let step = diameter - self.overlap.px();
        let visible: Vec<_> = self.avatars.iter().take(self.max).cloned().collect();
        let remaining = self.avatars.len().saturating_sub(self.max);
        let count = (self.show_count && remaining > 0).then_some(remaining);
        let slots = visible.len() + usize::from(count.is_some());

        let hovered = window.use_keyed_state(child_id(&id, "hovered"), cx, |_, _| None::<usize>);
        let hovered_index = *hovered.read(cx);

        let circle_bg = theme.surface_hover;
        let circle_text = theme.text_secondary;
        let ring = theme.accent.opacity(0.4);

        let mut avatars: Vec<(usize, gpui::AnyElement)> = Vec::new();
        for (index, avatar) in visible.into_iter().enumerate() {
            let key = ElementId::NamedChild(Box::new(child_id(&id, "avatar")), avatar.id.clone());
            let lifted = hovered_index == Some(index);
            let lift_spring = Spring::new(400., 25., 1.);
            let scale = motion::animate(
                window,
                cx,
                child_id(&key, "scale"),
                if lifted { 1.25 } else { 1. },
                lift_spring,
            );
            let y = motion::animate(
                window,
                cx,
                child_id(&key, "y"),
                if lifted { -6. } else { 0. },
                lift_spring,
            );

            let display = avatar.name.clone().or(avatar.alt.clone());
            let tooltip_shown = self.show_tooltip && lifted && display.is_some();
            let tooltip = motion::presence(
                window,
                cx,
                child_id(&key, "tooltip"),
                tooltip_shown,
                Spring::new(450., 25., 1.),
            )
            .zip(display)
            .map(|(progress, name)| {
                let (k, y) = if tooltip_shown {
                    (motion::lerp(0.85, 1., progress), motion::lerp(6., 0., progress))
                } else {
                    (motion::lerp(0.9, 1., progress), motion::lerp(4., 0., progress))
                };
                // 22px tall at full size, its center 25px above the circle's top.
                let height = 22. * k;
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(-25. - height / 2. + y))
                    .flex()
                    .justify_center()
                    .opacity(progress.clamp(0., 1.))
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .whitespace_nowrap()
                            .rounded(px(11.2 * k))
                            .bg(hsla(TOOLTIP))
                            .border_1()
                            .border_color(hsla(0xffffff).opacity(0.1))
                            .px(px(8. * k))
                            .py(px(2. * k))
                            .text_size(px(12. * k))
                            .line_height(px(16. * k))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(hsla(0xffffff))
                            .shadow(vec![
                                shadow(0., 20., 25., -5., hsla(0x000000).opacity(0.1)),
                                shadow(0., 8., 10., -6., hsla(0x000000).opacity(0.1)),
                            ])
                            .child(name)
                            .child(tooltip_arrow(k)),
                    )
            });

            let size = diameter * scale;
            let offset = (size - diameter) / 2.;
            let initials_text: SharedString = avatar
                .fallback
                .clone()
                .unwrap_or_else(|| initials(avatar.alt.as_ref().map(|alt| alt.as_ref())).into());
            let fallback = {
                let text = initials_text.clone();
                move || {
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(text.clone())
                        .into_any_element()
                }
            };
            let photo = avatar
                .src
                .as_ref()
                .and_then(|src| square_photo(child_id(&key, "photo"), src, window, cx));
            let face = match photo {
                Some(photo) => img(photo)
                    .size_full()
                    .rounded_full()
                    .object_fit(ObjectFit::Cover)
                    .with_fallback(fallback.clone())
                    .with_loading(fallback)
                    .into_any_element(),
                None => fallback(),
            };
            let mut shadows = Vec::new();
            if lifted {
                shadows.push(shadow(0., 20., 25., -5., hsla(0x000000).opacity(0.4)));
                shadows.push(shadow(0., 8., 10., -6., hsla(0x000000).opacity(0.4)));
            }
            let circle = div()
                .absolute()
                .left(px(-offset))
                .top(px(-offset + y))
                .size(px(size))
                .rounded_full()
                .border_2()
                .border_color(theme.bg)
                .bg(circle_bg)
                .shadow(shadows)
                .cursor_pointer()
                .text_size(px(font * scale))
                .line_height(px(line * scale))
                .font_weight(FontWeight::MEDIUM)
                .text_color(circle_text)
                .child(face)
                // `ring-2`, around the border; a spread shadow in GPUI would also tint the circle beneath.
                .when(lifted, |circle| {
                    circle.child(border_box(2.).child(focus::outline(px(size / 2.), 2., 0., ring)))
                });

            let hovered = hovered.clone();
            let element = div()
                .id(key)
                .absolute()
                .top_0()
                .left(px(index as f32 * step))
                .size(px(diameter))
                .occlude()
                .on_hover(move |over, _, cx| {
                    hovered.update(cx, |hovered, cx| {
                        if *over {
                            *hovered = Some(index);
                        } else if *hovered == Some(index) {
                            *hovered = None;
                        }
                        cx.notify();
                    })
                })
                .child(circle)
                .children(tooltip)
                .into_any_element();
            avatars.push((index, element));
        }

        // EasyUI's `z-index`: the first circle on top, the +N circle (10) above them, the hovered one (50) above all.
        let mut layers: Vec<gpui::AnyElement> = Vec::new();
        let mut lifted = None;
        for (index, element) in avatars.into_iter().rev() {
            if hovered_index == Some(index) {
                lifted = Some(element);
            } else {
                layers.push(element);
            }
        }
        let count_circle = count.map(|remaining| {
            div()
                .absolute()
                .top_0()
                .left(px((slots - 1) as f32 * step))
                .size(px(diameter))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .border_color(theme.bg)
                .bg(circle_bg)
                .text_size(px(font))
                .line_height(px(line))
                .font_weight(FontWeight::MEDIUM)
                .text_color(circle_text)
                .child(format!("+{remaining}"))
        });

        let width = if slots == 0 {
            0.
        } else {
            diameter + (slots - 1) as f32 * step
        };
        div()
            .id(id)
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(diameter))
            .children(layers)
            .children(count_circle)
            .children(lifted)
    }
}

/// The 8px square turned 45° under the tooltip, with its two lower edges bordered: a triangle pointing down.
fn tooltip_arrow(k: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let center_x = f32::from(bounds.center().x);
            let bottom = f32::from(bounds.bottom());
            let half = 4. * std::f32::consts::SQRT_2 * k;
            // `-bottom-1` hangs the square's lower half below the tooltip: its center is on the bottom inside the border.
            let center_y = bottom;
            let at = |x: f32, y: f32| point(px(x), px(y));
            let mut fill = PathBuilder::fill();
            fill.move_to(at(center_x, center_y - half));
            fill.line_to(at(center_x + half, center_y));
            fill.line_to(at(center_x, center_y + half));
            fill.line_to(at(center_x - half, center_y));
            fill.close();
            if let Ok(path) = fill.build() {
                window.paint_path(path, hsla(TOOLTIP));
            }
            let mut edge = PathBuilder::stroke(px(1.));
            edge.move_to(at(center_x + half - 0.7, center_y));
            edge.line_to(at(center_x, center_y + half - 0.7));
            edge.line_to(at(center_x - half + 0.7, center_y));
            if let Ok(path) = edge.build() {
                window.paint_path(path, hsla(0xffffff).opacity(0.1));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The middle square of the image at `src` once it has loaded, as a BMP for `img` to decode: what `object-cover` shows
/// in a circle. The square is cut once for each `src` and kept under `key`.
fn square_photo(key: ElementId, src: &SharedString, window: &mut Window, cx: &mut App) -> Option<Arc<Image>> {
    let kept = window.use_keyed_state(key, cx, |_, _| None::<(SharedString, Arc<Image>)>);
    if let Some((kept_src, photo)) = kept.read(cx)
        && kept_src == src
    {
        return Some(photo.clone());
    }
    let ImageSource::Resource(resource) = ImageSource::from(src.clone()) else {
        return None;
    };
    let loaded = window.use_asset::<ImgResourceLoader>(&resource, cx)?.ok()?;
    let size = loaded.size(0);
    let (width, height) = (size.width.0 as usize, size.height.0 as usize);
    let side = width.min(height);
    let photo = Arc::new(Image::from_bytes(
        ImageFormat::Bmp,
        square_bmp(
            loaded.as_bytes(0)?,
            width,
            side,
            (width - side) / 2,
            (height - side) / 2,
        ),
    ));
    kept.update(cx, |kept, _| *kept = Some((src.clone(), photo.clone())));
    Some(photo)
}

/// A 32-bit BMP of the `side` × `side` square at (`left`, `top`) of BGRA pixels `width` wide. Its rows are stored top
/// first (a negative height).
fn square_bmp(bgra: &[u8], width: usize, side: usize, left: usize, top: usize) -> Vec<u8> {
    const HEADERS: u32 = 14 + 40;
    let pixels = (side * side * 4) as u32;
    let side = side as i32;
    let mut bmp = Vec::with_capacity((HEADERS + pixels) as usize);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(HEADERS + pixels).to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&HEADERS.to_le_bytes());
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&side.to_le_bytes());
    bmp.extend_from_slice(&(-side).to_le_bytes());
    bmp.extend_from_slice(&1u16.to_le_bytes());
    bmp.extend_from_slice(&32u16.to_le_bytes());
    // No compression, the size of the pixels, then no resolution and no palette.
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&pixels.to_le_bytes());
    bmp.extend_from_slice(&[0; 16]);
    for row in top..top + side as usize {
        let start = (row * width + left) * 4;
        bmp.extend_from_slice(&bgra[start..start + side as usize * 4]);
    }
    bmp
}

#[cfg(test)]
mod tests {
    use super::{initials, square_bmp};

    #[test]
    fn initials_take_the_first_two_words() {
        assert_eq!(initials(Some("Elena")), "E");
        assert_eq!(initials(Some("  marcus  chen lee ")), "MC");
        assert_eq!(initials(None), "?");
    }

    #[test]
    fn square_bmp_keeps_the_middle_square_top_row_first() {
        // A 2 × 3 image whose pixels are numbered row by row: the square from row 0 holds pixels 0 to 3, the one
        // from row 1 pixels 2 to 5.
        let bgra: Vec<u8> = (0..6u8).flat_map(|pixel| [pixel; 4]).collect();
        let bmp = square_bmp(&bgra, 2, 2, 0, 0);
        assert_eq!(&bmp[..2], b"BM");
        assert_eq!(i32::from_le_bytes(bmp[22..26].try_into().unwrap()), -2);
        assert_eq!(&bmp[54..], &bgra[..16]);
        let lower = square_bmp(&bgra, 2, 2, 0, 1);
        assert_eq!(&lower[54..], &bgra[8..24]);
    }
}
