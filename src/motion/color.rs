// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The color a transition is at part of the way from one color to another, in the space CSS mixes it in.

use gpui::{Hsla, Rgba};

use super::mix_css;

/// The space two colors are mixed in as one moves to the other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorSpace {
    /// sRGB as written, with the alpha premultiplied: how CSS mixes colors written as hex, `rgb()` and names
    /// ([`mix_css`]).
    #[default]
    Srgb,
    /// Oklab, with the alpha premultiplied: how CSS mixes `oklch()` colors, which Tailwind v4's palette is written in
    /// ([`mix_oklab`]).
    Oklab,
}

impl ColorSpace {
    /// The color `along` of the way from `from` to `to`.
    pub fn mix(self, from: impl Into<Hsla>, to: impl Into<Hsla>, along: f32) -> Hsla {
        match self {
            Self::Srgb => mix_css(from, to, along),
            Self::Oklab => mix_oklab(from.into(), to.into(), along),
        }
    }
}

/// The color `along` of the way from `from` to `to`, as CSS Color 4 mixes colors that are not legacy sRGB ones in a
/// transition: in Oklab, with premultiplied alpha.
pub fn mix_oklab(from: Hsla, to: Hsla, along: f32) -> Hsla {
    if along <= 0. {
        return from;
    }
    if along >= 1. {
        return to;
    }
    let (from, to) = (oklab(from), oklab(to));
    let alpha = from[3] + (to[3] - from[3]) * along;
    if alpha <= 0. {
        return Hsla::transparent_black();
    }
    let channel = |i: usize| (from[i] * from[3] + (to[i] * to[3] - from[i] * from[3]) * along) / alpha;
    srgb([channel(0), channel(1), channel(2), alpha])
}

/// `color` in Oklab, with its alpha: `[L, a, b, alpha]`.
fn oklab(color: Hsla) -> [f32; 4] {
    let Rgba { r, g, b, a: alpha } = color.to_rgb();
    let [r, g, b] = [r, g, b].map(|c| to_linear(f64::from(c)));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let [lightness, a, b] = [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
    .map(|c| c as f32);
    [lightness, a, b, alpha]
}

/// The sRGB color of `[L, a, b, alpha]` in Oklab.
fn srgb([lightness, a, b, alpha]: [f32; 4]) -> Hsla {
    let [lightness, a, b] = [lightness, a, b].map(f64::from);
    let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    let [r, g, b] = [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
    ]
    .map(|c| from_linear(c).clamp(0., 1.) as f32);
    Rgba { r, g, b, a: alpha }.into()
}

fn to_linear(c: f64) -> f64 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_mixed_halfway_in_oklab_and_a_color_comes_out_of_transparent_by_its_alpha_alone() {
        let (card, hover) = (Hsla::from(gpui::rgb(0x171717)), Hsla::from(gpui::rgb(0x404040)));
        let half = mix_oklab(card, hover, 0.5);
        let lightness = |color: Hsla| oklab(color)[0];
        // Oklab's lightness is the middle one; sRGB's middle channel is not.
        let want = (lightness(card) + lightness(hover)) / 2.;
        assert!((lightness(half) - want).abs() < 1e-4, "{} for {want}", lightness(half));
        let srgb: Rgba = mix_css(card, hover, 0.5).into();
        let oklab_half: Rgba = half.into();
        assert!((srgb.r - oklab_half.r).abs() > 1e-3);
        assert_eq!(mix_oklab(card, hover, 0.), card);
        assert_eq!(mix_oklab(card, hover, 1.), hover);

        // From transparent, a color has its own channels and only its alpha moves.
        let white = gpui::white();
        let quarter = mix_oklab(Hsla::transparent_black(), white, 0.25).to_rgb();
        assert!(
            (quarter.r - 1.).abs() < 1e-3 && (quarter.a - 0.25).abs() < 1e-6,
            "{quarter:?}"
        );
        assert_eq!(ColorSpace::Oklab.mix(card, hover, 0.5), half);
        assert_eq!(ColorSpace::default().mix(card, hover, 0.5), mix_css(card, hover, 0.5));
    }
}
