// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The colors and radii the components are drawn with: EasyUI's design tokens (`src/styles/tokens.css` and the
//! `@theme` of `src/styles/index.css` in EasyUI's repository).

use std::sync::LazyLock;

use gpui::{App, BoxShadow, Global, Hsla, Pixels, SharedString, point, px, rgb};

/// Whether a [`Theme`] is light or dark, for the few colors EasyUI picks with Tailwind's `dark:` variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    /// Dark text on light grounds.
    Light,
    /// Light text on dark grounds.
    Dark,
}

/// The colors and radii of the components. Set one as GPUI's global (`cx.set_global(theme)`) to use it; the
/// components fall back to [`Theme::dark`] when none is set.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Light or dark.
    pub appearance: Appearance,
    /// `--bg`: the page.
    pub bg: Hsla,
    /// `--surface`: a card, a secondary button.
    pub surface: Hsla,
    /// `--surface-hover`
    pub surface_hover: Hsla,
    /// `--surface-raised`
    pub surface_raised: Hsla,
    /// `--border`
    pub border: Hsla,
    /// `--border-hover`
    pub border_hover: Hsla,
    /// `--border-subtle`
    pub border_subtle: Hsla,
    /// `--text-primary`
    pub text_primary: Hsla,
    /// `--text-secondary`
    pub text_secondary: Hsla,
    /// `--text-muted`
    pub text_muted: Hsla,
    /// `--text-subtle`
    pub text_subtle: Hsla,
    /// `--text-disabled`
    pub text_disabled: Hsla,
    /// `--accent`
    pub accent: Hsla,
    /// `--accent-subtle`
    pub accent_subtle: Hsla,
    /// `--accent-glow`
    pub accent_glow: Hsla,
    /// `--accent-ring`: the outline of what has the keyboard's focus.
    pub accent_ring: Hsla,
    /// `--indicator-active`: the blue of an active indicator.
    pub indicator_active: Hsla,
    /// `--destructive`
    pub destructive: Hsla,
    /// `--chart-1` to `--chart-5`.
    pub chart: [Hsla; 5],
    /// `--shadow-subtle`
    pub shadow_subtle: Vec<BoxShadow>,
    /// `--shadow-elevated`
    pub shadow_elevated: Vec<BoxShadow>,
    /// `--shadow-glow`
    pub shadow_glow: Vec<BoxShadow>,
    /// `--font-sans`: Geist, which [`crate::init`] adds to the app.
    pub font_sans: SharedString,
    /// `--font-mono`: JetBrains Mono, which [`crate::init`] adds to the app.
    pub font_mono: SharedString,
    /// `--radius`: the radius Tailwind's `rounded-*` are sized from (see [`Theme::rounded_lg`]).
    pub radius: Pixels,
}

impl Global for Theme {}

impl Theme {
    /// EasyUI's dark palette (`.dark` of `tokens.css`).
    pub fn dark() -> Self {
        Self {
            appearance: Appearance::Dark,
            bg: hex(0x111113),
            surface: hex(0x1c1c1f),
            surface_hover: hex(0x202023),
            surface_raised: hex(0x18181a),
            border: hex(0x29292c),
            border_hover: hex(0x343438),
            border_subtle: hex(0x18181a),
            text_primary: hex(0xf2f2f3),
            text_secondary: hex(0xa1a1a6),
            text_muted: hex(0x6f6f75),
            text_subtle: hex(0x929298),
            text_disabled: hex(0x6f6f75),
            accent: hex(0xf2f2f3),
            accent_subtle: hex(0xf2f2f3).alpha(0.06),
            accent_glow: hex(0xf2f2f3).alpha(0.08),
            accent_ring: hex(0xf2f2f3).alpha(0.2),
            indicator_active: hex(0x3b82f6),
            destructive: hex(0xdc2626),
            chart: CHART.map(hex),
            shadow_subtle: vec![
                shadow(0., 1., 2., 0., hex(0x000000).alpha(0.18)),
                shadow(0., 0., 0., 1., hex(0xf2f2f3).alpha(0.02)),
            ],
            shadow_elevated: vec![
                shadow(0., 10., 25., -8., hex(0x000000).alpha(0.22)),
                shadow(0., 0., 0., 1., hex(0xf2f2f3).alpha(0.04)),
            ],
            shadow_glow: vec![shadow(0., 0., 15., -3., hex(0xf2f2f3).alpha(0.08))],
            font_sans: FONT_SANS.into(),
            font_mono: FONT_MONO.into(),
            radius: RADIUS,
        }
    }

    /// EasyUI's light palette (`:root` of `tokens.css`).
    pub fn light() -> Self {
        Self {
            appearance: Appearance::Light,
            bg: hex(0xfafafa),
            surface: hex(0xffffff),
            surface_hover: hex(0xf4f4f5),
            surface_raised: hex(0xf1f1f2),
            border: hex(0xe4e4e7),
            border_hover: hex(0xd4d4d8),
            border_subtle: hex(0xededef),
            text_primary: hex(0x0a0a0a),
            text_secondary: hex(0x52525b),
            text_muted: hex(0x71717a),
            text_subtle: hex(0x62626b),
            text_disabled: hex(0xa1a1aa),
            accent: hex(0x0a0a0a),
            accent_subtle: hex(0x0a0a0a).alpha(0.05),
            accent_glow: hex(0x0a0a0a).alpha(0.06),
            accent_ring: hex(0x0a0a0a).alpha(0.15),
            indicator_active: hex(0x3b82f6),
            destructive: hex(0xdc2626),
            chart: CHART.map(hex),
            shadow_subtle: vec![
                shadow(0., 1., 2., 0., hex(0x0f0f14).alpha(0.06)),
                shadow(0., 0., 0., 1., hex(0x0f0f14).alpha(0.04)),
            ],
            shadow_elevated: vec![
                shadow(0., 10., 25., -8., hex(0x0f0f14).alpha(0.12)),
                shadow(0., 0., 0., 1., hex(0x0f0f14).alpha(0.05)),
            ],
            shadow_glow: vec![shadow(0., 0., 15., -3., hex(0x0f0f14).alpha(0.08))],
            font_sans: FONT_SANS.into(),
            font_mono: FONT_MONO.into(),
            radius: RADIUS,
        }
    }

    /// Whether this is a dark theme.
    pub fn is_dark(&self) -> bool {
        self.appearance == Appearance::Dark
    }

    /// Tailwind's `rounded` (4px; not sized from [`Theme::radius`]).
    pub fn rounded(&self) -> Pixels {
        px(4.)
    }

    /// Tailwind's `rounded-sm`.
    pub fn rounded_sm(&self) -> Pixels {
        self.radius * 0.6
    }

    /// Tailwind's `rounded-md`.
    pub fn rounded_md(&self) -> Pixels {
        self.radius * 0.8
    }

    /// Tailwind's `rounded-lg`: [`Theme::radius`] itself.
    pub fn rounded_lg(&self) -> Pixels {
        self.radius
    }

    /// Tailwind's `rounded-xl`.
    pub fn rounded_xl(&self) -> Pixels {
        self.radius * 1.4
    }

    /// Tailwind's `rounded-2xl`.
    pub fn rounded_2xl(&self) -> Pixels {
        self.radius * 1.8
    }
}

// EasyUI's `@theme` sizes `rounded-*` from `--radius`, which is `--radius-lg` (14px), not from Tailwind's own scale:
// `rounded-md` is 11.2px there, where Tailwind's is 6px.
const RADIUS: Pixels = px(14.);

const CHART: [u32; 5] = [0x3b82f6, 0x8b5cf6, 0x10b981, 0xf59e0b, 0xef4444];

const FONT_SANS: &str = "Geist";
const FONT_MONO: &str = "JetBrains Mono";

/// A CSS `box-shadow` layer: `x y blur spread color`. CSS blurs a box shadow with a Gaussian whose standard
/// deviation is half the blur radius, and GPUI's `BoxShadow::blur_radius` is the standard deviation itself, so this
/// passes half of `blur` (a `BoxShadow` built with CSS's numbers spreads twice as far as in the browser).
pub fn shadow(x: f32, y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    gaussian_shadow(x, y, blur / 2., spread, color)
}

/// A shadow blurred with a Gaussian of standard deviation `sigma`, as CSS's `filter: blur(sigma)` blurs: for a
/// blurred shape drawn as a shadow (`blur-xl` is 24px).
pub fn gaussian_shadow(x: f32, y: f32, sigma: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        inset: false,
        color,
        offset: point(px(x), px(y)),
        blur_radius: px(sigma),
        spread_radius: px(spread),
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

static FALLBACK: LazyLock<Theme> = LazyLock::new(Theme::dark);

/// Reads the [`Theme`] the components are drawn with.
pub trait ActiveTheme {
    /// The theme set as GPUI's global, or [`Theme::dark`] when none is set.
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.try_global::<Theme>().unwrap_or(&FALLBACK)
    }
}
