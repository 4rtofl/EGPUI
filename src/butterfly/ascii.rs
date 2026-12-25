// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The ASCII half of the butterfly: the wings rasterized once into masks, then turned into characters each frame
//! at the wings' current foreshortening.

use std::sync::OnceLock;

use super::{FORE, FORE_ROOT, FORE_SPOTS, FORE_VEINS, HIND, HIND_ROOT, HIND_SPOTS, HIND_VEINS, Spot};
use crate::vector::P;

pub(super) const COLS: usize = 40;
pub(super) const ROWS: usize = 48;
/// Mask pixels per unit.
const RES: usize = 2;
const MW: usize = 100 * RES;
const MH: usize = 200 * RES;
/// The wing body, light to dense.
const RAMP: [char; 5] = ['-', '=', '+', '*', '#'];

/// The Catmull-Rom outline through `points` as a dense polygon, `steps` points per segment.
fn dense_polygon(points: &[P], steps: usize) -> Vec<P> {
    let n = points.len();
    let mut out = Vec::with_capacity(n * steps);
    for i in 0..n {
        let (p0, p1, p2, p3) = (
            points[(i + n - 1) % n],
            points[i],
            points[(i + 1) % n],
            points[(i + 2) % n],
        );
        let c1 = (p1.0 + (p2.0 - p0.0) / 6., p1.1 + (p2.1 - p0.1) / 6.);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6., p2.1 - (p3.1 - p1.1) / 6.);
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let u = 1. - t;
            let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
            out.push((
                a * p1.0 + b * c1.0 + c * c2.0 + d * p2.0,
                a * p1.1 + b * c1.1 + c * c2.1 + d * p2.1,
            ));
        }
    }
    out
}

struct WingMask {
    fill: Vec<u8>,
    edge: Vec<u8>,
    spot: Vec<u8>,
    /// 0 none, 1 `/`, 2 `\`, 3 `|`, 4 `-`.
    vein: Vec<u8>,
    root: P,
    /// The farthest distance from the root, for shading.
    reach: f32,
}

/// JavaScript's `Math.round`: halves round up.
fn js_round(value: f32) -> f32 {
    (value + 0.5).floor()
}

fn build_mask(outline: &[P], root: P, veins: &[P], spots: &[Spot]) -> WingMask {
    let poly = dense_polygon(outline, 10);
    let mut fill = vec![0u8; MW * MH];
    // Scanline fill.
    for y in 0..MH {
        let wy = (y as f32 + 0.5) / RES as f32;
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a.1 <= wy && b.1 > wy) || (b.1 <= wy && a.1 > wy) {
                xs.push(a.0 + (wy - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        xs.sort_by(f32::total_cmp);
        for pair in xs.as_chunks::<2>().0 {
            let x0 = (pair[0] * RES as f32 - 0.5).ceil().max(0.) as usize;
            let x1 = (pair[1] * RES as f32 - 0.5).floor().min((MW - 1) as f32);
            if x1 < 0. {
                continue;
            }
            for x in x0..=x1 as usize {
                fill[y * MW + x] = 1;
            }
        }
    }
    // Out of the mask reads as empty, as JavaScript's `undefined` does.
    let at = |mask: &[u8], index: isize| -> u8 {
        if index < 0 {
            0
        } else {
            mask.get(index as usize).copied().unwrap_or(0)
        }
    };
    let mut edge = vec![0u8; MW * MH];
    for y in 1..MH - 1 {
        for x in 1..MW - 1 {
            let i = (y * MW + x) as isize;
            let w = MW as isize;
            if fill[i as usize] != 0
                && [i - 1, i + 1, i - w, i + w, i - 2, i - 2 * w]
                    .iter()
                    .any(|&j| at(&fill, j) == 0)
            {
                edge[i as usize] = 1;
            }
        }
    }
    let res = RES as f32;
    let mut spot = vec![0u8; MW * MH];
    for &(sx, sy, r) in spots {
        let (y0, y1) = (((sy - r) * res).floor() as isize, ((sy + r) * res).ceil() as isize);
        let (x0, x1) = (((sx - r) * res).floor() as isize, ((sx + r) * res).ceil() as isize);
        for y in y0..=y1 {
            for x in x0..=x1 {
                if x < 0 || y < 0 || x >= MW as isize || y >= MH as isize {
                    continue;
                }
                let i = y as usize * MW + x as usize;
                let (dx, dy) = (x as f32 / res - sx, y as f32 / res - sy);
                if dx * dx + dy * dy <= r * r && fill[i] != 0 {
                    spot[i] = 1;
                }
            }
        }
    }
    let mut vein = vec![0u8; MW * MH];
    for &(vx, vy) in veins {
        let (dx, dy) = (vx - root.0, vy - root.1);
        let length = dx.hypot(dy);
        let angle = dy.atan2(dx);
        let dir = if angle.cos().abs() < 0.38 {
            3
        } else if angle.sin().abs() < 0.38 {
            4
        } else if dx * dy < 0. {
            1
        } else {
            2
        };
        let steps = length * res * 1.4;
        let mut s = 0.;
        while s <= steps {
            let t = s / steps;
            let (px, py) = (root.0 + dx * t, root.1 + dy * t);
            for oy in -2..=2 {
                for ox in -2..=2 {
                    let x = js_round(px * res) as isize + ox;
                    let y = js_round(py * res) as isize + oy;
                    if x >= 0 && y >= 0 && x < MW as isize && y < MH as isize {
                        let i = y as usize * MW + x as usize;
                        if fill[i] != 0 {
                            vein[i] = dir;
                        }
                    }
                }
            }
            s += 1.;
        }
    }
    let reach = poly
        .iter()
        .fold(1f32, |reach, &(x, y)| reach.max((x - root.0).hypot(y - root.1)));
    WingMask {
        fill,
        edge,
        spot,
        vein,
        root,
        reach,
    }
}

fn masks() -> &'static (WingMask, WingMask) {
    static MASKS: OnceLock<(WingMask, WingMask)> = OnceLock::new();
    MASKS.get_or_init(|| {
        (
            build_mask(&FORE, FORE_ROOT, &FORE_VEINS, &FORE_SPOTS),
            build_mask(&HIND, HIND_ROOT, &HIND_VEINS, &HIND_SPOTS),
        )
    })
}

/// Which wings a block of text draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Right,
    Left,
}

/// One frame of ASCII wings: [`ROWS`] lines of [`COLS`] characters, the forewing in front. `fore` and `hind` are
/// the wings' horizontal foreshortening (1 open flat, about 0.1 folded edge-on).
pub(super) fn wings(fore: f32, hind: f32, side: Side) -> Vec<Vec<char>> {
    let (fore_mask, hind_mask) = masks();
    let (cw, ch) = (100. / COLS as f32, 200. / ROWS as f32);
    let res = RES as f32;
    let wings = [(fore_mask, fore.max(0.05)), (hind_mask, hind.max(0.05))];
    (0..ROWS)
        .map(|r| {
            let mut line: Vec<char> = (0..COLS)
                .map(|c| {
                    let (x, y) = ((c as f32 + 0.5) * cw, (r as f32 + 0.5) * ch);
                    for &(mask, s) in &wings {
                        // Coverage from a 3×3 neighbourhood, looked up in the unscaled wing.
                        let (mut coverage, mut edge) = (0., 0);
                        for oy in -1..=1 {
                            for ox in -1..=1 {
                                let mx = (((x + ox as f32 * cw / 3.) / s) * res).floor();
                                let my = ((y + oy as f32 * ch / 3.) * res).floor();
                                if mx < 0. || my < 0. || mx >= MW as f32 || my >= MH as f32 {
                                    continue;
                                }
                                let i = my as usize * MW + mx as usize;
                                if mask.fill[i] != 0 {
                                    coverage += 1.;
                                }
                                if mask.edge[i] != 0 {
                                    edge += 1;
                                }
                            }
                        }
                        coverage /= 9.;
                        if coverage < 0.2 {
                            continue;
                        }
                        let (cx, cy) = (((x / s) * res).floor(), (y * res).floor());
                        let center = (cx >= 0. && cx < MW as f32 && cy >= 0. && cy < MH as f32)
                            .then(|| cy as usize * MW + cx as usize);
                        return if center.is_some_and(|i| mask.spot[i] != 0) {
                            '@'
                        } else if let Some(i) = center.filter(|&i| mask.vein[i] != 0) {
                            ['\0', '/', '\\', '|', '-'][mask.vein[i] as usize]
                        } else if coverage < 0.5 {
                            '.'
                        } else if edge >= 2 {
                            if coverage > 0.85 { 'O' } else { 'o' }
                        } else {
                            // 0 at the root, 1 at the tip.
                            let d = (x / s - mask.root.0).hypot(y - mask.root.1) / mask.reach;
                            let density = js_round((1. - d) * 2.2 + (1. - s) * 2.).clamp(0., (RAMP.len() - 1) as f32);
                            RAMP[density as usize]
                        };
                    }
                    ' '
                })
                .collect();
            if side == Side::Left {
                line.reverse();
                for c in &mut line {
                    *c = match *c {
                        '/' => '\\',
                        '\\' => '/',
                        other => other,
                    };
                }
            }
            line
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_wings_fill_the_upper_rows_and_the_left_side_mirrors_the_right() {
        let right = wings(1., 1., Side::Right);
        let left = wings(1., 1., Side::Left);
        assert_eq!((right.len(), right[0].len()), (ROWS, COLS));
        let marks: usize = right.iter().flatten().filter(|&&c| c != ' ').count();
        assert!(marks > 300, "{marks}");
        for (r, l) in right.iter().zip(&left) {
            let mirrored: Vec<char> = r
                .iter()
                .rev()
                .map(|&c| match c {
                    '/' => '\\',
                    '\\' => '/',
                    other => other,
                })
                .collect();
            assert_eq!(&mirrored, l);
        }
        // The wings start next to the body: the first column holds marks, the far one is mostly empty.
        assert!(right.iter().any(|row| row[0] != ' '));
    }

    #[test]
    fn folded_wings_take_fewer_columns() {
        let count = |rows: &[Vec<char>]| rows.iter().flatten().filter(|&&c| c != ' ').count();
        assert!(count(&wings(0.2, 0.2, Side::Right)) < count(&wings(1., 1., Side::Right)));
    }
}
