// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Pictures of the gallery's window, to compare a page with its demo on easyui.site.
//!
//! - `EGPUI_SHOT=<file.png>` writes a picture of the window to the file and quits. `EGPUI_SHOT_DELAY_MS` (4000 by
//!   default) lets the page's animations settle: the first frames of a build with `gpui/runtime_shaders` are slow, and
//!   2000 caught some of them unfinished.
//! - `EGPUI_SCRIPT` runs steps, separated by `;` or new lines, and quits: `wait <ms>`, `at <ms>` (waits until `ms`
//!   after the script started), `move <x> <y>`,
//!   `down <x> <y>`, `up <x> <y>`, `click <x> <y>`, `key <keystroke>` (GPUI's `Keystroke::parse`: `tab`, `enter`,
//!   `shift-tab`, `cmd-k`) and `shot <file.png>`. `x` and `y` are in the window's pixels from the top left of its
//!   content, under the title bar: the picture's pixels halved on a Retina screen, as the picture leaves the title bar
//!   out. A `shot` a few frames after a `click` shows the motion it starts. A `shot` takes a few frames' time, so the
//!   steps after it come later by as much: `at` keeps them at their times.
//!
//! Neither shows the window: GPUI draws the page into a picture itself (`Window::render_to_image`), so the person using
//! the Mac sees nothing of it, and no Screen Recording permission is needed. The pictures are sRGB, as the components
//! are drawn.

use std::{
    cell::Cell,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{AnyWindowHandle, App, Keystroke, OperatingSystem, Point, point, px};

/// Whether the gallery runs without showing its window: when `EGPUI_SHOT` or `EGPUI_SCRIPT` is set. The pictures come
/// from GPUI's own drawing, not from the screen, so the person using the Mac is not interrupted.
pub fn hidden() -> bool {
    std::env::var_os("EGPUI_SHOT").is_some() || std::env::var_os("EGPUI_SCRIPT").is_some()
}

pub fn after_delay(window: AnyWindowHandle, path: PathBuf, cx: &mut App) {
    let delay = std::env::var("EGPUI_SHOT_DELAY_MS")
        .ok()
        .and_then(|delay| delay.parse().ok())
        .unwrap_or(4000);
    run(window, vec![Step::Wait(delay), Step::Shot(path)], cx);
}

/// Runs `EGPUI_SCRIPT`'s steps on `window`.
pub fn script(window: AnyWindowHandle, script: &str, cx: &mut App) {
    match parse(script) {
        Ok(steps) => run(window, steps, cx),
        Err(error) => {
            eprintln!("EGPUI_SCRIPT: {error}");
            std::process::exit(2);
        }
    }
}

enum Step {
    Wait(u64),
    At(u64),
    Move(Point<gpui::Pixels>),
    Down(Point<gpui::Pixels>),
    Up(Point<gpui::Pixels>),
    Click(Point<gpui::Pixels>),
    Key(Keystroke),
    Shot(PathBuf),
}

fn parse(script: &str) -> Result<Vec<Step>, String> {
    let at = |args: &[&str]| -> Result<Point<gpui::Pixels>, String> {
        match args {
            [x, y] => {
                let x: f32 = x.parse().map_err(|_| format!("not a number: {x}"))?;
                let y: f32 = y.parse().map_err(|_| format!("not a number: {y}"))?;
                Ok(point(px(x), px(y)))
            }
            _ => Err(format!("expected x and y, got {args:?}")),
        }
    };
    script
        .split([';', '\n'])
        .map(str::trim)
        .filter(|step| !step.is_empty())
        .map(|step| {
            let words: Vec<&str> = step.split_whitespace().collect();
            match words.as_slice() {
                ["wait", ms] => ms.parse().map(Step::Wait).map_err(|_| format!("not a number: {ms}")),
                ["at", ms] => ms.parse().map(Step::At).map_err(|_| format!("not a number: {ms}")),
                ["move", args @ ..] => at(args).map(Step::Move),
                ["down", args @ ..] => at(args).map(Step::Down),
                ["up", args @ ..] => at(args).map(Step::Up),
                ["click", args @ ..] => at(args).map(Step::Click),
                // `shot.rs` sends input on macOS only.
                ["key", key] => Keystroke::parse_with_os(key, OperatingSystem::Mac)
                    .map(Step::Key)
                    .map_err(|error| error.to_string()),
                ["shot", path] => Ok(Step::Shot(PathBuf::from(path))),
                _ => Err(format!("unknown step: {step}")),
            }
        })
        .collect()
}

fn run(window: AnyWindowHandle, steps: Vec<Step>, cx: &mut App) {
    cx.spawn(async move |cx| {
        // GPUI draws its windows only while the screen's display link runs, which it does not for a window that is not
        // on the screen: count GPUI's frames, and draw one whenever a frame's time went by without any, so that a
        // component that steps once a frame (as the demos' `requestAnimationFrame` loops do) keeps the screen's speed.
        let frames = Rc::new(Cell::new(0u64));
        let Ok(Some(target)) = window.update(cx, |_, window, _| {
            count_frames(window, frames.clone());
            input::Target::of(window)
        }) else {
            eprintln!("EGPUI_SCRIPT: the window has no AppKit view");
            std::process::exit(1);
        };
        let mut seen = frames.get();
        let mut next = Instant::now();
        // AppKit's events and frames go through GPUI's own update of the app, so they are sent between updates.
        let fail = |error: Box<dyn std::error::Error>| -> ! {
            eprintln!("EGPUI_SCRIPT: {error}");
            std::process::exit(1);
        };
        // Waits `$ms`, drawing the frames GPUI does not.
        macro_rules! wait {
            ($ms:expr) => {{
                let end = Instant::now() + Duration::from_millis($ms);
                while Instant::now() < end {
                    // Drawing takes part of a frame's time: wait only for the rest of it. A late frame is caught up
                    // with by the next one, but not a longer stop.
                    let now = Instant::now();
                    next = (next + target.frame).max(now - target.frame);
                    // At least 1 ms: GPUI's timer returns at once for 0, so when drawing takes longer than a frame,
                    // the app's other tasks (reading a page's picture) would not run until the wait is over.
                    cx.background_executor()
                        .timer(next.saturating_duration_since(now).max(Duration::from_millis(1)))
                        .await;
                    // Without a display link to start a frame, what asks for the next frame (a color that fades) is
                    // never drawn: refresh the page, as the display link's frame would.
                    if frames.get() == seen {
                        let _ = window.update(cx, |_, window, _| window.refresh());
                        target.draw();
                    }
                    seen = frames.get();
                }
            }};
        }
        let mut pressed = false;
        // Writing a PNG takes about 250ms: on its own thread, it does not hold the next steps back.
        let mut saving = Vec::new();
        let start = Instant::now();
        for step in steps {
            let result = match step {
                Step::Wait(ms) => {
                    wait!(ms);
                    Ok(())
                }
                Step::At(ms) => {
                    let left = (start + Duration::from_millis(ms)).saturating_duration_since(Instant::now());
                    wait!(left.as_millis() as u64);
                    Ok(())
                }
                Step::Move(at) => target.mouse(if pressed { input::DRAGGED } else { input::MOVED }, at),
                Step::Down(at) => {
                    pressed = true;
                    target
                        .mouse(input::MOVED, at)
                        .and_then(|_| target.mouse(input::DOWN, at))
                }
                Step::Up(at) => {
                    pressed = false;
                    target.mouse(input::UP, at)
                }
                // As a hand clicks: the pointer comes first (a component may draw its hovered state before it takes the
                // press), and the button stays down a moment.
                Step::Click(at) => {
                    let moved = target.mouse(input::MOVED, at);
                    wait!(50);
                    let down = target.mouse(input::DOWN, at);
                    wait!(80);
                    moved.and(down).and_then(|_| target.mouse(input::UP, at))
                }
                Step::Key(keystroke) => {
                    let _ = window.update(cx, |_, window, cx| window.dispatch_keystroke(keystroke.clone(), cx));
                    // GPUI clicks a focused element when Enter or Space comes up, so the key goes down and up.
                    target.key_up(&keystroke)
                }
                Step::Shot(path) => {
                    let _ = window.update(cx, |_, window, _| window.refresh());
                    target.draw();
                    match window.update(cx, |_, window, _| window.render_to_image()) {
                        Ok(Ok(picture)) => {
                            saving.push(std::thread::spawn(move || {
                                picture
                                    .save(&path)
                                    .map_err(|error| format!("{}: {error}", path.display()))
                            }));
                            Ok(())
                        }
                        Ok(Err(error)) | Err(error) => Err(error.into()),
                    }
                }
            };
            if let Err(error) = result {
                fail(error);
            }
        }
        for saved in saving {
            match saved.join() {
                Ok(Ok(())) => {}
                Ok(Err(error)) => fail(error.into()),
                Err(_) => fail("writing a picture panicked".into()),
            }
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

fn count_frames(window: &gpui::Window, frames: Rc<Cell<u64>>) {
    window.on_next_frame(move |window, _| {
        frames.set(frames.get() + 1);
        count_frames(window, frames);
    });
}

/// Input and frames for the window, as AppKit sends them: GPUI's own `Window::dispatch_event` returns a type private to
/// it, so it cannot be called from here. None of this may run while the app is updated.
#[cfg(target_os = "macos")]
// objc 0.2's `msg_send!` checks `feature = "cargo-clippy"`, which this crate does not declare.
#[allow(unexpected_cfgs)]
mod input {
    use std::time::Duration;

    use gpui::{Keystroke, Pixels, Point, Window};
    use objc::{
        Encode, Encoding, class, msg_send,
        runtime::{NO, Object},
        sel, sel_impl,
    };
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    pub const DOWN: u64 = 1;
    pub const UP: u64 = 2;
    pub const MOVED: u64 = 5;
    pub const DRAGGED: u64 = 6;
    const KEY_UP: u64 = 11;

    type Result = std::result::Result<(), Box<dyn std::error::Error>>;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSPoint {
        x: f64,
        y: f64,
    }

    unsafe impl Encode for NSPoint {
        fn encode() -> Encoding {
            unsafe { Encoding::from_str("{CGPoint=dd}") }
        }
    }

    pub struct Target {
        window: *mut Object,
        view: *mut Object,
        layer: *mut Object,
        height: f64,
        /// A frame of the window's screen: 1/120 s on a ProMotion screen.
        pub frame: Duration,
    }

    impl Target {
        pub fn of(window: &Window) -> Option<Self> {
            let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window).ok()?.as_raw() else {
                return None;
            };
            let view = handle.ns_view.as_ptr() as *mut Object;
            let (ns_window, layer): (*mut Object, *mut Object) =
                unsafe { (msg_send![view, window], msg_send![view, layer]) };
            if ns_window.is_null() || layer.is_null() {
                return None;
            }
            let fps: isize = unsafe {
                let screen: *mut Object = msg_send![ns_window, screen];
                if screen.is_null() {
                    60
                } else {
                    msg_send![screen, maximumFramesPerSecond]
                }
            };
            Some(Self {
                window: ns_window,
                view,
                layer,
                height: f32::from(window.viewport_size().height) as f64,
                frame: Duration::from_secs_f64(1. / fps.max(1) as f64),
            })
        }

        /// Draws a frame now, as AppKit does when it resizes the window: the layer asks the view, which runs GPUI's
        /// frame.
        pub fn draw(&self) {
            unsafe {
                let _: () = msg_send![self.layer, display];
                // The frame is presented with Core Animation's transaction: send it now, not when the run loop next
                // turns.
                let _: () = msg_send![class!(CATransaction), flush];
            }
        }

        /// A left-button event of `kind` at `at`, from the top left of the window's content.
        pub fn mouse(&self, kind: u64, at: Point<Pixels>) -> Result {
            // AppKit's window coordinates start at the bottom left of the content.
            let location = NSPoint {
                x: f32::from(at.x) as f64,
                y: self.height - f32::from(at.y) as f64,
            };
            unsafe {
                let number: isize = msg_send![self.window, windowNumber];
                let context: *mut Object = std::ptr::null_mut();
                let event: *mut Object = msg_send![class!(NSEvent),
                    mouseEventWithType: kind
                    location: location
                    modifierFlags: 0u64
                    timestamp: 0f64
                    windowNumber: number
                    context: context
                    eventNumber: 0isize
                    clickCount: 1isize
                    pressure: if kind == DOWN || kind == DRAGGED { 1f32 } else { 0f32 }];
                if event.is_null() {
                    return Err("NSEvent made no mouse event".into());
                }
                // AppKit hands no mouse event on to a window that is not on the screen: give it to GPUI's view.
                match kind {
                    DOWN => msg_send![self.view, mouseDown: event],
                    UP => msg_send![self.view, mouseUp: event],
                    DRAGGED => msg_send![self.view, mouseDragged: event],
                    _ => msg_send![self.view, mouseMoved: event],
                }
            }
            Ok(())
        }

        /// The key coming up after `Window::dispatch_keystroke` put it down. Only the keys a demo is driven with have a
        /// key code here.
        pub fn key_up(&self, keystroke: &Keystroke) -> Result {
            let (code, characters): (u16, &str) = match keystroke.key.as_str() {
                "enter" => (36, "\r"),
                "tab" => (48, "\t"),
                "space" => (49, " "),
                "backspace" => (51, ""),
                "escape" => (53, ""),
                "left" => (123, ""),
                "right" => (124, ""),
                "down" => (125, ""),
                "up" => (126, ""),
                _ => return Ok(()),
            };
            unsafe {
                let number: isize = msg_send![self.window, windowNumber];
                let context: *mut Object = std::ptr::null_mut();
                let text = std::ffi::CString::new(characters).expect("no NUL in a key's characters");
                let string: *mut Object = msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()];
                let event: *mut Object = msg_send![class!(NSEvent),
                    keyEventWithType: KEY_UP
                    location: NSPoint { x: 0., y: 0. }
                    modifierFlags: 0u64
                    timestamp: 0f64
                    windowNumber: number
                    context: context
                    characters: string
                    charactersIgnoringModifiers: string
                    isARepeat: NO
                    keyCode: code];
                if event.is_null() {
                    return Err("NSEvent made no key event".into());
                }
                let _: () = msg_send![self.window, sendEvent: event];
            }
            Ok(())
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod input {
    use std::time::Duration;

    use gpui::{Keystroke, Pixels, Point, Window};

    pub const DOWN: u64 = 1;
    pub const UP: u64 = 2;
    pub const MOVED: u64 = 5;
    pub const DRAGGED: u64 = 6;

    type Result = std::result::Result<(), Box<dyn std::error::Error>>;

    pub struct Target {
        pub frame: Duration,
    }

    impl Target {
        pub fn of(_: &Window) -> Option<Self> {
            Some(Self {
                frame: Duration::from_millis(16),
            })
        }

        pub fn draw(&self) {}

        pub fn mouse(&self, _: u64, _: Point<Pixels>) -> Result {
            Err("EGPUI_SCRIPT sends input only on macOS".into())
        }

        pub fn key_up(&self, _: &Keystroke) -> Result {
            Err("EGPUI_SCRIPT sends input only on macOS".into())
        }
    }
}
