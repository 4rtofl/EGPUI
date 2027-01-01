// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Lucide's icons, as lucide-react draws them.

use gpui::{
    App, Hsla, IntoElement, Pixels, Radians, RenderOnce, SharedString, Styled, Transformation, Window, prelude::*, px,
    svg,
};

pub use crate::icon_names::IconName;
use crate::{assets::PREFIX, theme::ActiveTheme};

/// An icon: one of Lucide's (needs [`Assets`](crate::Assets)), or any SVG file the app's asset source serves.
///
/// GPUI fills an SVG with one color, as `currentColor` does in lucide-react; give it with [`Icon::color`], or the
/// icon is in [`Theme::text_primary`](crate::Theme::text_primary).
#[derive(Clone, Debug, IntoElement)]
pub struct Icon {
    path: SharedString,
    size: Pixels,
    color: Option<Hsla>,
    hover_color: Option<Hsla>,
    group_hover_color: Option<(SharedString, Hsla)>,
    rotation: Option<Radians>,
    scale: Option<f32>,
}

impl Icon {
    /// One of Lucide's icons, 16px (`w-4 h-4`).
    pub fn new(name: IconName) -> Self {
        Self::path(format!("{PREFIX}icons/{}.svg", name.file_name()))
    }

    /// The SVG file at `path` of the app's asset source.
    pub fn path(path: impl Into<SharedString>) -> Self {
        Self {
            path: path.into(),
            size: px(16.),
            color: None,
            hover_color: None,
            group_hover_color: None,
            rotation: None,
            scale: None,
        }
    }

    /// The width and the height.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// The color the icon is drawn in.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The color while the pointer is over the icon (`hover:text-*`).
    pub fn hover_color(mut self, color: impl Into<Hsla>) -> Self {
        self.hover_color = Some(color.into());
        self
    }

    /// The color while the pointer is over the element given `.group(group)` (`group-hover:text-*`).
    pub fn group_hover_color(mut self, group: impl Into<SharedString>, color: impl Into<Hsla>) -> Self {
        self.group_hover_color = Some((group.into(), color.into()));
        self
    }

    /// lucide-react's `strokeWidth` (Lucide's own is 2). Only for [`Icon::new`].
    pub fn stroke_width(mut self, width: f32) -> Self {
        if let Some(name) = self.path.strip_suffix(".svg") {
            self.path = format!("{name}@{width}.svg").into();
        }
        self
    }

    /// Turns the icon about its center.
    pub fn rotate(mut self, angle: impl Into<Radians>) -> Self {
        self.rotation = Some(angle.into());
        self
    }

    /// Scales the icon about its center, without changing the room it takes.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = Some(scale);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().text_primary);
        let transformation = (self.rotation.is_some() || self.scale.is_some()).then(|| {
            let scale = self.scale.unwrap_or(1.);
            Transformation::rotate(self.rotation.unwrap_or(Radians(0.))).with_scaling(gpui::size(scale, scale))
        });
        svg()
            .path(self.path)
            .flex_none()
            .size(self.size)
            .text_color(color)
            .when_some(self.hover_color, |svg, color| {
                svg.hover(|style| style.text_color(color))
            })
            .when_some(self.group_hover_color, |svg, (group, color)| {
                svg.group_hover(group, |style| style.text_color(color))
            })
            .when_some(transformation, |svg, transformation| {
                svg.with_transformation(transformation)
            })
    }
}
