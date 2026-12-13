use std::{f32::consts::TAU, sync::Arc, time::Duration};

use egpui::focus::is_focus_visible;
use egpui::{AIImageReveal, ActiveTheme, Icon, IconName, tailwind};
use gpui::{
    Animation, AnimationExt, AnyView, App, Context, Image, ImageFormat, ImageSource, Task, Window, div, prelude::*, px,
    rgb,
};

use super::effect_controls::{focus_handle, outline};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let mut page = AIImageRevealPage {
            samples: SAMPLES.map(|(prompt, scene)| (prompt, Arc::new(picture(scene)))),
            index: 0,
            src: None,
            busy: false,
            timer: None,
        };
        page.generate(window, cx);
        page
    })
    .into()
}

/// The demo's three prompts. Its pictures are photos on images.unsplash.com, which the gallery cannot fetch: these
/// draw a picture for each prompt instead.
const SAMPLES: [(&str, Scene); 3] = [
    ("Mountain lake at sunset, soft haze", Scene::Sunset),
    ("Aurora over a still lake, stars, mountains", Scene::Aurora),
    ("A quiet mountain lake beneath a clear sky", Scene::ClearSky),
];

struct AIImageRevealPage {
    samples: [(&'static str, Arc<Image>); 3],
    index: usize,
    src: Option<Arc<Image>>,
    busy: bool,
    timer: Option<Task<()>>,
}

impl AIImageRevealPage {
    /// A fake "generate": back to the particle cloud, until the "API" answers 2.4 s later.
    fn generate(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let next = (self.index + usize::from(self.src.is_some())) % self.samples.len();
        self.index = next;
        self.src = None;
        self.busy = true;
        self.timer = Some(cx.spawn(async move |page, cx| {
            cx.background_executor().timer(Duration::from_millis(2400)).await;
            page.update(cx, |page, cx| {
                page.src = Some(page.samples[next].1.clone());
                page.busy = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for AIImageRevealPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let busy = self.busy;
        let icon_color = if dark {
            rgb(tailwind::NEUTRAL_900)
        } else {
            rgb(0xffffff)
        };
        let icon = if busy {
            div()
                .with_animation(
                    "spin",
                    Animation::new(Duration::from_secs(1)).repeat(),
                    move |icon, delta| {
                        icon.child(
                            Icon::new(IconName::RefreshCw)
                                .size(px(16.))
                                .color(icon_color)
                                .rotate(gpui::radians(delta * TAU)),
                        )
                    },
                )
                .into_any_element()
        } else {
            Icon::new(IconName::RefreshCw)
                .size(px(16.))
                .color(icon_color)
                .into_any_element()
        };
        // The `<button>`: a tab stop unless disabled, with `focus-visible:ring-2 focus-visible:ring-neutral-400
        // focus-visible:ring-offset-2` (the offset white, black when dark). Disabled, it keeps the focus and the ring.
        let focus = focus_handle("generate", window, cx);
        let focus_visible = is_focus_visible(&focus, window, cx);
        let offset = if dark { rgb(0x000000) } else { rgb(0xffffff) };
        div()
            .flex()
            .min_h(px(420.))
            .w_full()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_5()
            .px_4()
            .py_10()
            .child(
                div().w_full().min_w(px(240.)).max_w(px(440.)).child(
                    AIImageReveal::new("ai-image-reveal")
                        .src(self.src.clone().map(ImageSource::Image))
                        .alt(self.samples[self.index].0),
                ),
            )
            .child(
                div()
                    .id("generate")
                    .relative()
                    .flex()
                    .size_9()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(if dark {
                        rgb(0xffffff)
                    } else {
                        rgb(tailwind::NEUTRAL_900)
                    })
                    .when(busy, |button| button.opacity(0.5))
                    .when(!busy, |button| {
                        button
                            .cursor_pointer()
                            .track_focus(&focus)
                            .on_click(cx.listener(|page, _, window, cx| page.generate(window, cx)))
                    })
                    .child(icon)
                    .when(focus_visible, |button| {
                        button.child(outline(px(18.), 2., 0., offset.into())).child(outline(
                            px(18.),
                            2.,
                            2.,
                            rgb(tailwind::NEUTRAL_400).into(),
                        ))
                    }),
            )
    }
}

#[derive(Clone, Copy)]
enum Scene {
    Sunset,
    Aurora,
    ClearSky,
}

const SIZE: usize = 440;

type Color = [f32; 3];

fn hex(color: u32) -> Color {
    [
        (color >> 16) as f32,
        ((color >> 8) & 0xff) as f32,
        (color & 0xff) as f32,
    ]
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A number from 0 to 1 that looks random for each pixel.
fn hash(x: usize, y: usize) -> f32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}

/// A scene's horizon, and its color above the horizon at (`u`, `v`), each 0 at the top left and 1 at the bottom right.
fn sky(scene: Scene, u: f32, v: f32, (x, y): (usize, usize)) -> Color {
    match scene {
        Scene::Sunset => {
            let mut color = if v < 0.35 {
                mix(hex(0x3b2a5c), hex(0xc4577a), v / 0.35)
            } else {
                mix(hex(0xc4577a), hex(0xf6a25b), (v - 0.35) / 0.23)
            };
            let sun = (u - 0.62).hypot(v - 0.5);
            color = mix(color, hex(0xffe9c4), 1. - smoothstep(0.055, 0.065, sun));
            color = mix(color, hex(0xffc98a), 0.5 * (1. - smoothstep(0.06, 0.25, sun)));
            let far = 0.43 + 0.05 * (u * 7. + 1.).sin() + 0.02 * (u * 19.).sin();
            let near = 0.51 + 0.04 * (u * 5. + 2.).sin() + 0.015 * (u * 23.).sin();
            if v > far {
                color = mix(hex(0x8a5674), hex(0xd68a7c), 0.35);
            }
            if v > near {
                color = hex(0x4a2c48);
            }
            // The haze over the water's edge.
            mix(color, hex(0xf2b38a), 0.45 * smoothstep(0.45, 0.58, v))
        }
        Scene::Aurora => {
            let mut color = mix(hex(0x050b1e), hex(0x10284a), v / 0.6);
            if hash(x, y) > 0.996 {
                color = mix(color, hex(0xffffff), 0.5 + 0.5 * hash(y, x));
            }
            let center = 0.24 + 0.08 * (u * 4. + 0.5).sin();
            let curtain = 0.55 + 0.45 * (u * 37.).sin() * (u * 11. + 1.).sin();
            let glow = (-((v - center) / 0.07).powi(2)).exp() * curtain;
            let rays = (-((v - center + 0.08) / 0.12).powi(2)).exp() * curtain * 0.5;
            color = mix(color, hex(0x46f0a0), glow * 0.9);
            color = mix(color, hex(0x8a5cf0), rays * 0.6);
            let ridge = 0.5 + 0.06 * (u * 6. + 0.3).sin() + 0.025 * (u * 21.).sin();
            if v > ridge {
                color = hex(0x0a1424);
            }
            color
        }
        Scene::ClearSky => {
            let mut color = mix(hex(0x3d8be0), hex(0xb6dcf7), v / 0.55);
            let ridge = 0.34 + 0.1 * (u * 4. + 1.2).sin().abs() + 0.03 * (u * 17.).sin();
            if v > ridge {
                let snow = v < ridge + 0.04 && ridge < 0.4;
                color = if snow {
                    hex(0xf4f7fb)
                } else {
                    mix(hex(0x7d8fab), hex(0x5c6e88), (v - ridge) / 0.2)
                };
            }
            let trees = 0.5 + 0.012 * ((u * 160.).sin().abs() * 2. - 1.) + 0.01 * (u * 9.).sin();
            if v > trees {
                color = hex(0x24503b);
            }
            color
        }
    }
}

fn horizon(scene: Scene) -> f32 {
    match scene {
        Scene::Sunset => 0.58,
        Scene::Aurora => 0.62,
        Scene::ClearSky => 0.56,
    }
}

/// The scene drawn as a 24-bit BMP.
fn picture(scene: Scene) -> Image {
    let row = (SIZE * 3).div_ceil(4) * 4;
    let mut bytes = Vec::with_capacity(54 + row * SIZE);
    let file = (54 + row * SIZE) as u32;
    bytes.extend(b"BM");
    bytes.extend(file.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(54u32.to_le_bytes());
    bytes.extend(40u32.to_le_bytes());
    bytes.extend((SIZE as i32).to_le_bytes());
    bytes.extend((SIZE as i32).to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(24u16.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(((row * SIZE) as u32).to_le_bytes());
    bytes.extend(2835u32.to_le_bytes());
    bytes.extend(2835u32.to_le_bytes());
    bytes.extend([0; 8]);
    let water = horizon(scene);
    // A BMP's rows go from the bottom up.
    for y in (0..SIZE).rev() {
        let v = y as f32 / SIZE as f32;
        for x in 0..SIZE {
            let u = x as f32 / SIZE as f32;
            let color = if v < water {
                sky(scene, u, v, (x, y))
            } else {
                // The water mirrors the scene, darker and rippled.
                let ripple = 0.004 * (v * 260. + u * 6.).sin();
                let mirrored = (2. * water - v + ripple).max(0.);
                let reflected = sky(scene, u, mirrored, (x, SIZE - y));
                let deep = smoothstep(water, 1., v);
                mix(mix(reflected, hex(0x0b1020), 0.3), hex(0x05070d), deep * 0.5)
            };
            bytes.extend([color[2] as u8, color[1] as u8, color[0] as u8]);
        }
        bytes.resize(bytes.len() + row - SIZE * 3, 0);
    }
    Image::from_bytes(ImageFormat::Bmp, bytes)
}
