//! Icons drawn from SVG path data, for the inline `<svg>`s of Prompt Input, Model Picker and Command Menu (EasyUI's
//! `Ico`, `ModelBrandGlyph` and `GithubIcon`): GPUI's `svg` element only draws files of the asset source.
//!
//! A [`PathIcon`] paints its paths in a `canvas`, scaled from their view box to its size: stroked with round ends and
//! joins (`stroke-linecap="round"`, `stroke-linejoin="round"`), or filled (nonzero, SVG's default).

use gpui::{
    App, FillOptions, Hsla, IntoElement, PathBuilder, PathStyle, Pixels, Point, RenderOnce, Styled, Window, canvas,
    fill, point, px, size,
};

use crate::svg_path::{self, Flatness, P, Segment};

/// How a [`PathIcon`] paints its paths.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Paint {
    /// `fill="none" stroke="currentColor"`, this wide in view box units.
    Stroke(f32),
    /// `fill="currentColor"`.
    Fill,
}

/// An icon of SVG path data. See the [module](self).
#[derive(IntoElement)]
pub(crate) struct PathIcon {
    paths: &'static [&'static str],
    view_box: f32,
    size: Pixels,
    color: Hsla,
    paint: Paint,
    length: f32,
}

impl PathIcon {
    /// `paths` stroked `width` wide (in units of the 24 by 24 view box), in `color`, `size` wide and high.
    pub(crate) fn stroked(paths: &'static [&'static str], width: f32, size: Pixels, color: Hsla) -> Self {
        Self {
            paths,
            view_box: 24.,
            size,
            color,
            paint: Paint::Stroke(width),
            length: 1.,
        }
    }

    /// `paths` filled in `color`, `size` wide and high (a 24 by 24 view box).
    pub(crate) fn filled(paths: &'static [&'static str], size: Pixels, color: Hsla) -> Self {
        Self {
            paths,
            view_box: 24.,
            size,
            color,
            paint: Paint::Fill,
            length: 1.,
        }
    }

    /// framer-motion's `pathLength`: the part of each stroked path drawn, from its start (0 to 1).
    pub(crate) fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }
}

impl RenderOnce for PathIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            paths,
            view_box,
            size: side,
            color,
            paint,
            length,
        } = self;
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                if color.a <= 0. {
                    return;
                }
                let scale = f32::from(side) / view_box;
                let origin = bounds.origin;
                let at = |(x, y): (f32, f32)| point(origin.x + px(x * scale), origin.y + px(y * scale));
                for data in paths {
                    let segments = svg_path::parse(data);
                    match paint {
                        Paint::Fill => {
                            let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions::non_zero()));
                            svg_path::trace(&mut builder, &segments, &at);
                            if let Ok(path) = builder.build() {
                                window.paint_path(path, color);
                            }
                        }
                        Paint::Stroke(width) => {
                            let width = width * scale;
                            if length >= 1. {
                                let mut builder = PathBuilder::stroke(px(width));
                                svg_path::trace(&mut builder, &segments, &at);
                                if let Ok(path) = builder.build() {
                                    window.paint_path(path, color);
                                }
                                for vertex in vertices(&segments) {
                                    round_dot(window, at(vertex), width, color);
                                }
                            } else if length > 0. {
                                for line in polylines(&segments) {
                                    let line = svg_path::partial(&line, length);
                                    let points: Vec<Point<Pixels>> = line.iter().map(|&p| at(p)).collect();
                                    if points.len() > 1 {
                                        let mut builder = PathBuilder::stroke(px(width));
                                        builder.add_polygon(&points, false);
                                        if let Ok(path) = builder.build() {
                                            window.paint_path(path, color);
                                        }
                                    }
                                    for point in points {
                                        round_dot(window, point, width, color);
                                    }
                                }
                            }
                        }
                    }
                }
            },
        )
        .flex_none()
        .size(side)
    }
}

/// A round dot as wide as a line: its round end, or a round join.
pub(crate) fn round_dot(window: &mut Window, center: Point<Pixels>, width: f32, color: Hsla) {
    let radius = px(width / 2.);
    window.paint_quad(
        fill(
            gpui::bounds(
                point(center.x - radius, center.y - radius),
                size(radius * 2., radius * 2.),
            ),
            color,
        )
        .corner_radii(radius),
    );
}

/// The points where the segments of `segments` start and end: where a round end or join is drawn.
fn vertices(segments: &[Segment]) -> Vec<P> {
    segments.iter().filter_map(Segment::end).collect()
}

/// The subpaths as lines of points, each closed one back to its start (for [`PathIcon::length`] on lines).
fn polylines(segments: &[Segment]) -> Vec<Vec<P>> {
    svg_path::flatten(segments, Flatness::DEFAULT)
        .into_iter()
        .map(|contour| {
            let mut line = contour.points;
            if contour.closed {
                line.push(line[0]);
            }
            line
        })
        .collect()
}
