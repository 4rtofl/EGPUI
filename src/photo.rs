// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Pictures made from pixels, and the middle square of a loaded photo: what CSS's `object-fit: cover` shows in a
//! circle or a box with round corners. GPUI's `img` with `ObjectFit::Cover` rounds the corners of the whole scaled
//! picture, which reach past the element, so a photo cut to the element's square is drawn whole and rounded instead.

use std::sync::Arc;

use gpui::{App, ElementId, ImageSource, ImgResourceLoader, RenderImage, Resource, Window};

/// A picture of `width` × `height` pixels, each its blue, green, red and alpha bytes from the top row down (the order
/// GPUI keeps an image's in), for `img` or `window.paint_image`.
pub(crate) fn picture(width: u32, height: u32, bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let pixels = image::RgbaImage::from_raw(width, height, bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// The part of `picture` at `[left, top, width, height]` (its own pixels), as a picture of its own.
pub(crate) fn cut(picture: &RenderImage, [left, top, width, height]: [u32; 4]) -> Option<Arc<RenderImage>> {
    let full = u32::from(picture.size(0).width) as usize;
    let pixels = crop(
        picture.as_bytes(0)?,
        full,
        [left, top, width, height].map(|n| n as usize),
    )?;
    self::picture(width, height, pixels)
}

/// The middle square of the image at `source` once it has loaded, cut once for each source and kept under `key`:
/// drawn with `img` and `rounded_full`, it is what `rounded-full object-cover` shows. None while the image loads,
/// when it fails, and for a source that is not a file or an address.
pub(crate) fn square_photo(
    key: ElementId,
    source: impl Into<ImageSource>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let ImageSource::Resource(resource) = source.into() else {
        return None;
    };
    let kept = window.use_keyed_state(key, cx, |_, _| None::<(Resource, Arc<RenderImage>)>);
    if let Some((kept_resource, photo)) = kept.read(cx)
        && *kept_resource == resource
    {
        return Some(photo.clone());
    }
    let loaded = window.use_asset::<ImgResourceLoader>(&resource, cx)?.ok()?;
    let size = loaded.size(0);
    let (width, height) = (u32::from(size.width), u32::from(size.height));
    let side = width.min(height);
    let photo = cut(&loaded, [(width - side) / 2, (height - side) / 2, side, side])?;
    kept.update(cx, |kept, _| *kept = Some((resource, photo.clone())));
    Some(photo)
}

/// The `width` × `height` pixels at (`left`, `top`) of 4-byte pixels `full` wide, from the top row down.
fn crop(pixels: &[u8], full: usize, [left, top, width, height]: [usize; 4]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(width * height * 4);
    for row in top..top + height {
        let start = (row * full + left) * 4;
        out.extend_from_slice(pixels.get(start..start + width * 4)?);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::crop;

    #[test]
    fn a_crop_keeps_its_rows_top_first() {
        // A 2 × 3 image whose pixels are numbered row by row: the square from row 0 holds pixels 0 to 3, the one
        // from row 1 pixels 2 to 5, and the right column pixels 1, 3 and 5.
        let pixels: Vec<u8> = (0..6u8).flat_map(|pixel| [pixel; 4]).collect();
        assert_eq!(crop(&pixels, 2, [0, 0, 2, 2]).unwrap(), &pixels[..16]);
        assert_eq!(crop(&pixels, 2, [0, 1, 2, 2]).unwrap(), &pixels[8..24]);
        let right: Vec<u8> = [1u8, 3, 5].iter().flat_map(|&pixel| [pixel; 4]).collect();
        assert_eq!(crop(&pixels, 2, [1, 0, 1, 3]).unwrap(), right);
        assert_eq!(crop(&pixels, 2, [1, 2, 2, 1]), None);
    }
}
