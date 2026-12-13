//! Tailwind CSS 4's theme (`tailwindcss/theme.css`, 4.3.5), for the values EasyUI's components use by name: the
//! palette (`rose-500`, `emerald-400`…), the text sizes with their line heights, and the breakpoints.

mod palette;

pub use palette::*;

use gpui::{Pixels, Styled, px, relative, rems};

/// `sm:`: 40rem.
pub const BREAKPOINT_SM: Pixels = px(640.);
/// `md:`: 48rem.
pub const BREAKPOINT_MD: Pixels = px(768.);
/// `lg:`: 64rem.
pub const BREAKPOINT_LG: Pixels = px(1024.);
/// `xl:`: 80rem.
pub const BREAKPOINT_XL: Pixels = px(1280.);
/// `2xl:`: 96rem.
pub const BREAKPOINT_2XL: Pixels = px(1536.);

/// Tailwind's `text-*` classes, which set the font size and the line height together. GPUI's `text_xs()` and the
/// others set only the size and keep the line height they inherit (GPUI's own default is about 1.618 times the
/// size), so text set with them stands taller than in the browser.
///
/// A `leading-*` class after the size is a `line_height` after the call, as in CSS.
pub trait TailwindText: Styled + Sized {
    /// A font size and a line height, both in pixels at a rem of 16px (the size scales with the window's rem, as
    /// Tailwind's does with the page's).
    fn tw_text(self, size: f32, line_height: f32) -> Self {
        self.text_size(rems(size / 16.))
            .line_height(relative(line_height / size))
    }

    /// `text-xs`: 12px, 16px.
    fn tw_text_xs(self) -> Self {
        self.tw_text(12., 16.)
    }

    /// `text-sm`: 14px, 20px.
    fn tw_text_sm(self) -> Self {
        self.tw_text(14., 20.)
    }

    /// `text-base`: 16px, 24px.
    fn tw_text_base(self) -> Self {
        self.tw_text(16., 24.)
    }

    /// `text-lg`: 18px, 28px.
    fn tw_text_lg(self) -> Self {
        self.tw_text(18., 28.)
    }

    /// `text-xl`: 20px, 28px.
    fn tw_text_xl(self) -> Self {
        self.tw_text(20., 28.)
    }

    /// `text-2xl`: 24px, 32px.
    fn tw_text_2xl(self) -> Self {
        self.tw_text(24., 32.)
    }

    /// `text-3xl`: 30px, 36px.
    fn tw_text_3xl(self) -> Self {
        self.tw_text(30., 36.)
    }

    /// `text-4xl`: 36px, 40px.
    fn tw_text_4xl(self) -> Self {
        self.tw_text(36., 40.)
    }

    /// `text-5xl`: 48px, a line height of 1.
    fn tw_text_5xl(self) -> Self {
        self.tw_text(48., 48.)
    }

    /// `text-6xl`: 60px, a line height of 1.
    fn tw_text_6xl(self) -> Self {
        self.tw_text(60., 60.)
    }

    /// `text-7xl`: 72px, a line height of 1.
    fn tw_text_7xl(self) -> Self {
        self.tw_text(72., 72.)
    }

    /// `text-8xl`: 96px, a line height of 1.
    fn tw_text_8xl(self) -> Self {
        self.tw_text(96., 96.)
    }

    /// `text-9xl`: 128px, a line height of 1.
    fn tw_text_9xl(self) -> Self {
        self.tw_text(128., 128.)
    }
}

impl<T: Styled> TailwindText for T {}
