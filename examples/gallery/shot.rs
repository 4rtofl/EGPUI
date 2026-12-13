//! `EGPUI_SHOT=<file.png>` writes a picture of the gallery's window to the file and quits, so that a page can be
//! compared with its demo on easyui.site. `EGPUI_SHOT_DELAY_MS` (2000 by default) lets the page's animations settle.
//!
//! macOS lets an app take a picture of its own windows without the Screen Recording permission, so this works where
//! `screencapture` cannot.

use std::{path::PathBuf, time::Duration};

use gpui::{AnyWindowHandle, App};

pub fn after_delay(window: AnyWindowHandle, path: PathBuf, cx: &mut App) {
    let delay = std::env::var("EGPUI_SHOT_DELAY_MS")
        .ok()
        .and_then(|delay| delay.parse().ok())
        .unwrap_or(2000);
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_millis(delay)).await;
        let _ = window.update(cx, |_, window, cx| {
            if let Err(error) = capture(window, &path) {
                eprintln!("EGPUI_SHOT: {error}");
                std::process::exit(1);
            }
            cx.quit();
        });
    })
    .detach();
}

#[cfg(target_os = "macos")]
// objc 0.2's `msg_send!` checks `feature = "cargo-clippy"`, which this crate does not declare.
#[allow(unexpected_cfgs)]
fn capture(window: &gpui::Window, path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    use core_graphics::display::{
        CGDisplay, CGPoint, CGRect, CGSize, kCGWindowImageBestResolution, kCGWindowImageBoundsIgnoreFraming,
        kCGWindowListOptionIncludingWindow,
    };
    use objc::{msg_send, runtime::Object, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window)
        .map_err(|error| format!("{error:?}"))?
        .as_raw()
    else {
        return Err("the window is not an AppKit window".into());
    };
    let view = handle.ns_view.as_ptr() as *mut Object;
    let number: isize = unsafe {
        let ns_window: *mut Object = msg_send![view, window];
        msg_send![ns_window, windowNumber]
    };
    // CGRectNull: the smallest rectangle that holds the window.
    let bounds = CGRect::new(&CGPoint::new(f64::INFINITY, f64::INFINITY), &CGSize::new(0., 0.));
    let image = CGDisplay::screenshot(
        bounds,
        kCGWindowListOptionIncludingWindow,
        number as u32,
        kCGWindowImageBoundsIgnoreFraming | kCGWindowImageBestResolution,
    )
    .ok_or("CGWindowListCreateImage returned no image")?;
    if image.bits_per_pixel() != 32 {
        return Err(format!("{} bits a pixel", image.bits_per_pixel()).into());
    }
    let (width, height, stride) = (image.width(), image.height(), image.bytes_per_row());
    let data = image.data();
    let bytes = data.bytes();
    // The window server hands BGRA with premultiplied alpha; the window is opaque, so only the order changes.
    let mut rgba = Vec::with_capacity(width * height * 4);
    for row in 0..height {
        for pixel in bytes[row * stride..][..width * 4].chunks_exact(4) {
            rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]);
        }
    }
    image::save_buffer(
        path,
        &rgba,
        width as u32,
        height as u32,
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn capture(_: &gpui::Window, _: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    Err("EGPUI_SHOT works only on macOS".into())
}
