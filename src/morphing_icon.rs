// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Morphing Icon (<https://easyui.site/components/morphing-icon>).
//!
//! ## Differences from EasyUI
//!
//! - `from` and `to` (a ReactNode in EasyUI) are taken as an [`Icon`], as in GPUI only an svg can turn and shrink the
//!   way they do (`rotate` and `scale`).

use gpui::{App, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window, div, prelude::*, px, radians};

use crate::icon::Icon;
use crate::motion::{self, Tween};
use crate::pressable::child_id;

/// Two icons in one place: `from` turns away and shrinks as `to` turns in, when it becomes active.
///
/// ```no_run
/// use egpui::{Icon, IconName, MorphingIcon};
/// # fn view() -> impl gpui::IntoElement {
/// MorphingIcon::new("lock", Icon::new(IconName::Lock), Icon::new(IconName::LockOpen)).active(true)
/// # }
/// ```
///
/// An app's own icons (any SVG its asset source serves) go in as [`Icon::path`], and `.duration(0.)` swaps them at once
/// where the OS asks for less motion:
///
/// ```no_run
/// use egpui::{Icon, MorphingIcon};
/// # fn view(reduced: bool) -> impl gpui::IntoElement {
/// MorphingIcon::new("panel", Icon::path("icons/panel-top-close.svg"), Icon::path("icons/panel-top-open.svg"))
///     .active(true)
///     .duration(if reduced { 0. } else { 0.3 })
/// # }
/// ```
#[derive(IntoElement)]
pub struct MorphingIcon {
    id: ElementId,
    from: Icon,
    to: Icon,
    active: bool,
    duration: f32,
    size: f32,
}

impl MorphingIcon {
    /// A 20px place showing `from`, turning to `to` in 0.3s when active.
    pub fn new(id: impl Into<ElementId>, from: Icon, to: Icon) -> Self {
        Self {
            id: id.into(),
            from,
            to,
            active: false,
            duration: 0.3,
            size: 20.,
        }
    }

    /// Shows `to` in place of `from`.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Seconds the turn takes.
    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = seconds;
        self
    }

    /// The width and the height of the place, in px.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

/// How an icon is drawn `progress` of the way from hidden (0) to shown (1), turned from `degrees`.
fn pose(progress: f32, degrees: f32) -> (f32, f32, f32) {
    (
        progress,
        motion::lerp(0.65, 1., progress),
        motion::lerp(degrees, 0., progress),
    )
}

impl RenderOnce for MorphingIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let transition = Tween::tailwind(self.duration);
        let progress = motion::animate(
            window,
            cx,
            child_id(&self.id, "active"),
            if self.active { 1. } else { 0. },
            transition,
        );
        let layer = |icon: Icon, (opacity, scale, degrees): (f32, f32, f32)| {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(opacity.clamp(0., 1.))
                .child(icon.scale(scale).rotate(radians(degrees.to_radians())))
        };
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .child(layer(self.from, pose(1. - progress, -90.)))
            .child(layer(self.to, pose(progress, 90.)))
    }
}

#[cfg(test)]
mod tests {
    use super::pose;

    #[test]
    fn hidden_icons_are_small_and_turned() {
        assert_eq!(pose(0., -90.), (0., 0.65, -90.));
        assert_eq!(pose(1., 90.), (1., 1., 0.));
    }
}
