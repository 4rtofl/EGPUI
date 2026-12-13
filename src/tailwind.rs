//! The colors of Tailwind CSS's palette that EasyUI's components use by name (`rose-500`, `emerald-400`…), as
//! `0xRRGGBB` for [`gpui::rgb`].
//!
//! EasyUI is built with Tailwind CSS 4, whose palette is in oklch: these are its values clipped to sRGB, as a
//! browser shows them on an sRGB display.

/// `rose-400`: oklch(71.2% 0.194 13.428)
pub const ROSE_400: u32 = 0xff637e;
/// `rose-500`: oklch(64.5% 0.246 16.439)
pub const ROSE_500: u32 = 0xff2056;
/// `emerald-400`: oklch(76.5% 0.177 163.223)
pub const EMERALD_400: u32 = 0x00d492;
/// `emerald-500`: oklch(69.6% 0.17 162.48)
pub const EMERALD_500: u32 = 0x00bc7d;
/// `emerald-600`: oklch(59.6% 0.145 163.225)
pub const EMERALD_600: u32 = 0x009966;
/// `white`
pub const WHITE: u32 = 0xffffff;
