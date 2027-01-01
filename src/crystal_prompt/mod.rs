// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! EasyUI's Crystal Prompt (<https://easyui.site/components/crystal-prompt>): a composer for a prompt spoken or typed.
//! Pixel crystals lie along its bottom, in a slow wave, and rise in a spire under the pointer. Its text field grows with
//! its lines, files attach by the + button, by dropping them on it or by pasting them, and a small list picks the
//! model.
//!
//! It is a view, as its text field is a [`TextInput`]:
//!
//! ```no_run
//! use egpui::crystal_prompt::CrystalPrompt;
//! use gpui::{Context, Entity, Task, Window, prelude::*};
//!
//! struct Page {
//!     prompt: Entity<CrystalPrompt>,
//! }
//!
//! impl Page {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let prompt = cx.new(|cx| {
//!             CrystalPrompt::new(window, cx).on_submit(|submit, _, _| {
//!                 println!("{} ({} files)", submit.text, submit.files.len());
//!                 // Or a task that ends when the prompt is sent: with an error, the prompt comes back to the field.
//!                 Task::ready(Ok(()))
//!             })
//!         });
//!         Self { prompt }
//!     }
//! }
//! # impl Render for Page {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.prompt.clone() }
//! # }
//! ```
//!
//! # Differences from EasyUI
//!
//! - The text is the view's: the parent reads it with [`CrystalPrompt::value`] and changes it with
//!   [`CrystalPrompt::set_value`], in place of a controlled `value`. `listening` and `model` can be the parent's.
//! - The handlers run after the view's own update, so they may call its setters.
//! - A file is a path ([`CrystalPromptSubmit::files`]); its type comes from its extension. The system's file dialog does
//!   not filter by `accept` (GPUI's has no filter); a file that does not match is refused after, as EasyUI refuses a
//!   dropped one. A copied picture that is not a file (a screenshot) does not attach, as it has no path.
//! - The canvas's squares are quads of whole pixels, their edges between two pixels a fainter quad. Its radial glow is 28
//!   rings.
//! - `backdrop-blur-*` is left out. The buttons and the chips, whose grounds let 5% to 15% of what is behind them
//!   through, take the average color of the crystals under their upper and lower halves.
//! - A field with more lines than fit scrolls without a scrollbar, as [`TextInput`] has none.
//! - The model list fades and slides without its `scale` (0.97). It stays inside the window.
//! - Tab in the model list closes it and moves on to what follows its button. In EasyUI the focus goes to a model of the
//!   list that is closing, and is lost with it.
//! - The drop overlay's `ring-dashed` is no Tailwind class, so its ring is solid, as in EasyUI.
//! - `body`'s `letter-spacing: -0.011em` on easyui.site is not the component's, and is left out.
//! - The crystals stop out of the window as in EasyUI; the reduced-motion settings are not read.
//! - The `aria-*` and `role` attributes, `inputLabel` and `className` are left out.

mod crystals;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Anchor, AnyElement, App, Bounds, BoxShadow, ClickEvent, ClipboardEntry, ContentMask, Context, Corners,
    DragMoveEvent, ElementId, Entity, ExternalPaths, FocusHandle, FontWeight, HoverListenerMode, Hsla, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, PathPromptOptions, Pixels, Point, Render, Rgba, SharedString,
    Stateful, Subscription, Task, Window, black, canvas, div, img, point, prelude::*, px, radians, relative, rgb,
    white,
};

use self::crystals::{Crystals, Look, Pane, Rgb};
use crate::auth_card::is_sm;
use crate::focus::{
    self, accepts_click, focus_from_key, is_focus_visible, keyed_focus, modified_move, outline, outline_with_border,
};
use crate::html_title;
use crate::icon::{Icon, IconName};
use crate::layout::{self, Measured};
use crate::motion::{self, Easing, Spring, Transition, Tween};
use crate::overlay::popover;
use crate::path_icon::PathIcon;
use crate::photo::square_photo;
use crate::pointer::{Hover, Pointer};
use crate::pressable::{TAP_KEYS, child_id, key_press, scaled, track_key_press};
use crate::prompt_input::{mime_of, to_fixed};
use crate::tailwind::{
    NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800, NEUTRAL_900, ROSE_500,
    TailwindShadow, TailwindText,
};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::{ActiveTheme, Theme, shadow};
use crate::truncate::truncated;

/// lucide's icons that [`IconName`] has not.
const MIC: &[&str] = &[
    "M12 19v3",
    "M19 10v2a7 7 0 0 1-14 0v-2",
    "M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z",
];
const MIC_OFF: &[&str] = &[
    "M12 19v3",
    "M15 9.34V5a3 3 0 0 0-5.68-1.33",
    "M16.95 16.95A7 7 0 0 1 5 12v-2",
    "M18.89 13.23A7 7 0 0 0 19 12v-2",
    "m2 2 20 20",
    "M9 9v3a3 3 0 0 0 5.12 2.12",
];
const FILE_CODE: &[&str] = &[
    "M4 12.15V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-3.35",
    "M14 2v5a1 1 0 0 0 1 1h5",
    "m5 16-3 3 3 3",
    "m9 22 3-3-3-3",
];
const FILE_SHEET: &[&str] = &[
    "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z",
    "M14 2v5a1 1 0 0 0 1 1h5",
    "M8 13h2",
    "M14 13h2",
    "M8 17h2",
    "M14 17h2",
];

/// The composer's corners (`rounded-[28px]`).
const RADIUS: f32 = 28.;
/// The curve of what comes and goes (`[0.23, 1, 0.32, 1]`).
const QUICK: Easing = Easing::CubicBezier(0.23, 1., 0.32, 1.);
/// How long an error shows.
const ERROR_TIME: Duration = Duration::from_millis(4000);

type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
type Plain = Rc<dyn Fn(&mut Window, &mut App)>;
type SubmitHandler = Rc<dyn Fn(&CrystalPromptSubmit, &mut Window, &mut App) -> Task<gpui::Result<()>>>;
type ElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// The colors of the crystals, from the left of the composer to its right.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum CrystalPromptPalette {
    /// The rainbow.
    #[default]
    Prism,
    /// Blues and greens.
    Ocean,
    /// Reds, oranges and purples.
    Sunset,
    /// Grays.
    Mono,
    /// These colors, in both themes. None is `Prism`'s.
    Custom(Vec<Hsla>),
}

/// Which colors a [`CrystalPrompt`] uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CrystalPromptTheme {
    /// The app's theme.
    #[default]
    Auto,
    /// Light, whatever the app's theme.
    Light,
    /// Dark, whatever the app's theme.
    Dark,
}

impl CrystalPromptPalette {
    /// The colors in the light or the dark theme (`PALETTES_LIGHT`, `PALETTES_DARK`).
    fn stops(&self, dark: bool) -> Rc<[Rgb]> {
        let hexes: &[u32] = match (self, dark) {
            (Self::Custom(colors), _) if !colors.is_empty() => {
                return colors
                    .iter()
                    .map(|&color| {
                        let Rgba { r, g, b, .. } = color.into();
                        [r, g, b].map(|channel| (channel * 255.).round())
                    })
                    .collect();
            }
            (Self::Prism, true) | (Self::Custom(_), _) => {
                &[0xff463a, 0xff9f2e, 0xfacc15, 0x34d399, 0x38bdf8, 0x818cf8, 0xe879f9]
            }
            (Self::Ocean, true) => &[0x0ea5e9, 0x22d3ee, 0x34d399, 0x38bdf8, 0x818cf8, 0x6366f1],
            (Self::Sunset, true) => &[0xfb7185, 0xf97316, 0xfbbf24, 0xf43f5e, 0xd946ef, 0xa855f7],
            (Self::Mono, true) => &[0x71717a, 0xd4d4d8, 0xffffff, 0xe4e4e7, 0xa1a1aa],
            (Self::Prism, false) => &[0xe11d48, 0xea580c, 0xd97706, 0x059669, 0x0284c7, 0x4f46e5, 0xc026d3],
            (Self::Ocean, false) => &[0x0369a1, 0x0891b2, 0x059669, 0x0284c7, 0x4f46e5, 0x4338ca],
            (Self::Sunset, false) => &[0xe11d48, 0xea580c, 0xd97706, 0xdc2626, 0xc026d3, 0x7e22ce],
            (Self::Mono, false) => &[0x71717a, 0x3f3f46, 0x09090b, 0x27272a, 0x52525b],
        };
        hexes
            .iter()
            .map(|hex| [16, 8, 0].map(|shift| ((hex >> shift) & 0xff) as f32))
            .collect()
    }
}

/// A model of the toolbar's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrystalPromptModel {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub name: SharedString,
    /// A line under the name in the list.
    pub description: Option<SharedString>,
    /// A small label after the name in the list.
    pub badge: Option<SharedString>,
}

impl CrystalPromptModel {
    /// The model `name`, told apart by `id`.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            badge: None,
        }
    }

    /// A line under the name in the list.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A small label after the name in the list.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// The models a [`CrystalPrompt`] has unless given others: `Auto`, `Fast` and `Reasoning`.
pub fn default_crystal_prompt_models() -> Vec<CrystalPromptModel> {
    vec![
        CrystalPromptModel::new("auto", "Auto").description("Adapts speed and depth per prompt"),
        CrystalPromptModel::new("fast", "Fast")
            .description("Instant everyday responses")
            .badge("Fast"),
        CrystalPromptModel::new("reasoning", "Reasoning")
            .description("Deep multi-step thinking")
            .badge("Deep"),
    ]
}

/// What [`CrystalPrompt::on_submit`] gets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrystalPromptSubmit {
    /// The text, trimmed.
    pub text: String,
    /// The attached files.
    pub files: Vec<PathBuf>,
    /// The model picked: none without models.
    pub model: Option<CrystalPromptModel>,
}

#[derive(Clone, Debug)]
struct Attachment {
    id: usize,
    path: PathBuf,
    name: SharedString,
    size: u64,
}

/// The composer. See the [module](self).
pub struct CrystalPrompt {
    on_change: Option<Handler<SharedString>>,
    on_submit: Option<SubmitHandler>,
    streaming: bool,
    on_stop: Option<Plain>,
    listening: Option<bool>,
    inner_listening: bool,
    on_listening_change: Option<Handler<bool>>,
    listening_placeholder: SharedString,
    placeholder: SharedString,
    models: Vec<CrystalPromptModel>,
    model: Option<SharedString>,
    inner_model: Option<SharedString>,
    on_model_change: Option<Handler<SharedString>>,
    allow_attachments: bool,
    max_files: usize,
    max_file_size_mb: f64,
    accept: Option<SharedString>,
    on_add: Option<Plain>,
    on_dismiss: Option<Plain>,
    actions: Option<ElementBuilder>,
    max_height: f32,
    add_label: SharedString,
    palette: CrystalPromptPalette,
    crystal_intensity: f32,
    crystal_height: f32,
    follow_hover: bool,
    theme: CrystalPromptTheme,
    paused: bool,
    disabled: bool,

    input: Entity<TextInput>,
    _input_events: Subscription,
    /// The text to start from, until the field takes it.
    default_value: Option<SharedString>,
    attachments: Vec<Attachment>,
    /// The chips drawn, which stay while their row closes.
    chips: Vec<Attachment>,
    next_attachment: usize,
    dragging: bool,
    error: Option<SharedString>,
    error_reset: Option<Task<()>>,
    sending: Option<Task<()>>,
    models_open: bool,
    /// Whether the list opens over its button.
    models_up: bool,
    active_model: usize,
    hovered: bool,
    /// Holds the focus of everything inside, for `focus-within`.
    within: FocusHandle,
    models_button: FocusHandle,
    models_list: FocusHandle,
    send_button: FocusHandle,
    crystals: Rc<RefCell<Crystals>>,
}

impl CrystalPrompt {
    /// An empty composer that is listening, with EasyUI's three models.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextInput::new(window, cx)
                .multiline(true)
                .submit_on_enter(true)
                .paste_to_owner(true)
        });
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            this.on_input(event, window, cx);
        });
        Self {
            on_change: None,
            on_submit: None,
            streaming: false,
            on_stop: None,
            listening: None,
            inner_listening: true,
            on_listening_change: None,
            listening_placeholder: "Listening...".into(),
            placeholder: "Ask anything...".into(),
            models: default_crystal_prompt_models(),
            model: None,
            inner_model: None,
            on_model_change: None,
            allow_attachments: true,
            max_files: 5,
            max_file_size_mb: 10.,
            accept: None,
            on_add: None,
            on_dismiss: None,
            actions: None,
            max_height: 180.,
            add_label: "Add attachment or context".into(),
            palette: CrystalPromptPalette::Prism,
            crystal_intensity: 1.,
            crystal_height: 26.,
            follow_hover: true,
            theme: CrystalPromptTheme::Auto,
            paused: false,
            disabled: false,
            input,
            _input_events: events,
            default_value: None,
            attachments: Vec::new(),
            chips: Vec::new(),
            next_attachment: 0,
            dragging: false,
            error: None,
            error_reset: None,
            sending: None,
            models_open: false,
            models_up: true,
            active_model: 0,
            hovered: false,
            within: cx.focus_handle(),
            models_button: cx.focus_handle(),
            models_list: cx.focus_handle(),
            send_button: cx.focus_handle(),
            crystals: Rc::new(RefCell::new(Crystals::new())),
        }
    }

    /// The text the field starts with.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Runs `handler` with the text whenever it changes: typed, pasted, sent or cleared.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` with the prompt when Enter or the send button sends it. The field empties at once; if the task
    /// ends with an error, the text and the files come back, and an error shows.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&CrystalPromptSubmit, &mut Window, &mut App) -> Task<gpui::Result<()>> + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Whether a reply is streaming: the send button is a stop button then.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Sets whether a reply is streaming.
    pub fn set_streaming(&mut self, streaming: bool, cx: &mut Context<Self>) {
        self.streaming = streaming;
        cx.notify();
    }

    /// Runs `handler` when the stop button or Escape stops the reply.
    pub fn on_stop(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_stop = Some(Rc::new(handler));
        self
    }

    /// Whether it is listening, kept by the parent ([`CrystalPrompt::set_listening`]).
    pub fn listening(mut self, listening: bool) -> Self {
        self.listening = Some(listening);
        self
    }

    /// Whether it is listening at first (`true`), when the parent does not keep it.
    pub fn default_listening(mut self, listening: bool) -> Self {
        self.inner_listening = listening;
        self
    }

    /// Sets whether it is listening, whoever keeps it.
    pub fn set_listening(&mut self, listening: bool, cx: &mut Context<Self>) {
        match &mut self.listening {
            Some(kept) => *kept = listening,
            None => self.inner_listening = listening,
        }
        cx.notify();
    }

    /// Runs `handler` with whether it is to listen when the microphone or the × button changes that.
    pub fn on_listening_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_listening_change = Some(Rc::new(handler));
        self
    }

    /// The placeholder while it is listening (`Listening...`).
    pub fn listening_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.listening_placeholder = placeholder.into();
        self
    }

    /// The placeholder while it is not listening (`Ask anything...`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The models of the list ([`default_crystal_prompt_models`]); none hides it.
    pub fn models(mut self, models: impl IntoIterator<Item = CrystalPromptModel>) -> Self {
        self.models = models.into_iter().collect();
        self
    }

    /// The id of the model picked, kept by the parent ([`CrystalPrompt::set_model`]).
    pub fn model(mut self, id: impl Into<SharedString>) -> Self {
        self.model = Some(id.into());
        self
    }

    /// The id of the model picked at first (the first model's), when the parent does not keep it.
    pub fn default_model(mut self, id: impl Into<SharedString>) -> Self {
        self.inner_model = Some(id.into());
        self
    }

    /// Picks the model `id`, whoever keeps it.
    pub fn set_model(&mut self, id: impl Into<SharedString>, cx: &mut Context<Self>) {
        match &mut self.model {
            Some(kept) => *kept = id.into(),
            None => self.inner_model = Some(id.into()),
        }
        cx.notify();
    }

    /// Runs `handler` with the id of the model picked from the list.
    pub fn on_model_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_model_change = Some(Rc::new(handler));
        self
    }

    /// Whether files attach (`true`): by the + button, dropped or pasted.
    pub fn allow_attachments(mut self, allow: bool) -> Self {
        self.allow_attachments = allow;
        self
    }

    /// The most files attached at once (5).
    pub fn max_files(mut self, max_files: usize) -> Self {
        self.max_files = max_files;
        self
    }

    /// The largest file, in MB (10).
    pub fn max_file_size_mb(mut self, size: f64) -> Self {
        self.max_file_size_mb = size;
        self
    }

    /// The files taken, as in an `<input accept>`: `image/*,.pdf`.
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    /// Runs `handler` when the + button is clicked, in place of the file dialog.
    pub fn on_add(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(handler));
        self
    }

    /// Runs `handler` when the × button is clicked with no text and no files.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// More elements after the model's button, built each frame.
    pub fn actions(mut self, build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.actions = Some(Rc::new(build));
        self
    }

    /// The tallest the field grows before it scrolls (180px).
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height;
        self
    }

    /// What the + button says under a resting pointer (`Add attachment or context`).
    pub fn add_label(mut self, label: impl Into<SharedString>) -> Self {
        self.add_label = label.into();
        self
    }

    /// The colors of the crystals ([`CrystalPromptPalette::Prism`]).
    pub fn palette(mut self, palette: CrystalPromptPalette) -> Self {
        self.palette = palette;
        self
    }

    /// How bright and high the crystals are, from 0.2 to 2 (1).
    pub fn crystal_intensity(mut self, intensity: f32) -> Self {
        self.crystal_intensity = intensity;
        self
    }

    /// How high the crystals lie at rest, from 12 to 96px (26px).
    pub fn crystal_height(mut self, height: f32) -> Self {
        self.crystal_height = height;
        self
    }

    /// Whether the crystals rise under the pointer (`true`).
    pub fn follow_hover(mut self, follow: bool) -> Self {
        self.follow_hover = follow;
        self
    }

    /// The colors: the app's theme ([`CrystalPromptTheme::Auto`]), or light or dark whatever it is.
    pub fn theme(mut self, theme: CrystalPromptTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Whether the crystals stand still.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Stops the crystals or lets them move.
    pub fn set_paused(&mut self, paused: bool, cx: &mut Context<Self>) {
        self.paused = paused;
        cx.notify();
    }

    /// Whether the field and the buttons are off.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Turns the field and the buttons off or on.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        cx.notify();
    }

    /// The text.
    pub fn value(&self, cx: &App) -> SharedString {
        match &self.default_value {
            Some(value) => value.clone(),
            None => self.input.read(cx).value().to_owned().into(),
        }
    }

    /// Puts `value` in the field, without running [`CrystalPrompt::on_change`]'s handler.
    pub fn set_value(&mut self, value: impl AsRef<str>, cx: &mut Context<Self>) {
        self.default_value = None;
        self.input.update(cx, |input, cx| input.set_value(value, cx));
        cx.notify();
    }

    /// Whether it is listening.
    pub fn is_listening(&self) -> bool {
        self.listening.unwrap_or(self.inner_listening)
    }

    /// Focuses the text field.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Attaches the files at `paths` that the limits take, and tells about the last one refused (`addFiles`).
    pub fn attach(&mut self, paths: impl IntoIterator<Item = PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        if !self.allow_attachments || self.disabled {
            return;
        }
        let too_many = || format!("Up to {} files allowed.", self.max_files);
        let room = self.max_files.saturating_sub(self.attachments.len());
        if room == 0 {
            self.show_error(too_many(), window, cx);
            return;
        }
        let mut next = Vec::new();
        let mut rejected = None;
        for path in paths {
            if next.len() >= room {
                rejected = Some(too_many());
                break;
            }
            let name: SharedString = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
                .into();
            let size = std::fs::metadata(&path).map_or(0, |metadata| metadata.len());
            if !matches_accept(&name, self.accept.as_deref()) {
                rejected = Some(format!("{name} isn't an accepted file type."));
            } else if size as f64 > self.max_file_size_mb * 1024. * 1024. {
                rejected = Some(format!("{name} exceeds {} MB.", self.max_file_size_mb));
            } else {
                next.push((path, name, size));
            }
        }
        for (path, name, size) in next {
            self.next_attachment += 1;
            self.attachments.push(Attachment {
                id: self.next_attachment,
                path,
                name,
                size,
            });
        }
        if let Some(rejected) = rejected {
            self.show_error(rejected, window, cx);
        }
        cx.notify();
    }

    fn show_error(&mut self, error: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) {
        let error = error.into();
        // The same error again leaves the time of the first, as the same state does not run EasyUI's effect again.
        if self.error.as_ref() == Some(&error) {
            return;
        }
        self.error = Some(error);
        self.error_reset = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(ERROR_TIME).await;
            this.update(cx, |this, cx| {
                this.error = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn current_model(&self) -> Option<&CrystalPromptModel> {
        self.models.get(self.current_index())
    }

    fn current_index(&self) -> usize {
        let id = self.model.as_ref().or(self.inner_model.as_ref());
        id.and_then(|id| self.models.iter().position(|model| model.id == *id))
            .unwrap_or(0)
    }

    /// `setText`: changes the text and tells the parent.
    fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.set_value(text, cx);
        emit(&self.on_change, SharedString::from(text.to_owned()), window, cx);
    }

    fn change_listening(&mut self, listening: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.inner_listening = listening;
        emit(&self.on_listening_change, listening, window, cx);
        cx.notify();
    }

    fn on_input(&mut self, event: &TextInputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            TextInputEvent::Change => {
                emit(&self.on_change, self.value(cx), window, cx);
                cx.notify();
            }
            TextInputEvent::Enter => self.submit(window, cx),
            TextInputEvent::Escape => {
                if self.streaming && self.on_stop.is_some() {
                    self.stop(window, cx);
                } else if !self.value(cx).is_empty() || !self.attachments.is_empty() {
                    self.clear_or_dismiss(window, cx);
                } else {
                    focus::leave(window, cx);
                }
            }
            TextInputEvent::Paste => self.paste(window, cx),
            // ↑ on the first line and ↓ on the last, which the field leaves to its owner: a `<textarea>` moves the
            // caret to the start and to the end.
            TextInputEvent::Up => self.input.update(cx, |input, cx| input.move_to_start(cx)),
            TextInputEvent::Down => self.input.update(cx, |input, cx| input.move_to_end(cx)),
            TextInputEvent::Focus | TextInputEvent::Blur => cx.notify(),
            _ => {}
        }
    }

    /// `onPaste`: copied files attach, and text goes into the field.
    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else {
            return;
        };
        let files: Vec<PathBuf> = item
            .entries()
            .iter()
            .filter_map(|entry| match entry {
                ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().to_vec()),
                _ => None,
            })
            .flatten()
            .collect();
        if self.allow_attachments && !files.is_empty() {
            self.attach(files, window, cx);
        } else if let Some(text) = item.text() {
            self.input.update(cx, |input, cx| input.insert(text, cx));
            emit(&self.on_change, self.value(cx), window, cx);
            cx.notify();
        }
    }

    fn pick_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = paths.await {
                this.update_in(cx, |this, window, cx| this.attach(paths, window, cx))
                    .ok();
            }
        })
        .detach();
    }

    /// `handleSubmit`: empties the field and sends the prompt; if that fails, puts it back.
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || self.sending.is_some() {
            return;
        }
        let text = self.value(cx);
        if text.trim().is_empty() && self.attachments.is_empty() {
            return;
        }
        let submit = CrystalPromptSubmit {
            text: text.trim().to_owned(),
            files: self.attachments.iter().map(|file| file.path.clone()).collect(),
            model: self.current_model().cloned(),
        };
        let attachments = std::mem::take(&mut self.attachments);
        self.set_text("", window, cx);
        let Some(handler) = self.on_submit.clone() else {
            return;
        };
        self.sending = Some(Task::ready(()));
        let this = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            let sent = handler(&submit, window, cx);
            this.update(cx, |this, cx| {
                this.sending = Some(cx.spawn_in(window, async move |this, cx| {
                    let sent = sent.await;
                    this.update_in(cx, |this, window, cx| {
                        this.sending = None;
                        if sent.is_err() {
                            this.set_text(&text, window, cx);
                            this.attachments = attachments;
                            this.show_error("Failed to send prompt.", window, cx);
                        }
                    })
                    .ok();
                }));
            })
            .ok();
        });
    }

    fn stop(&self, window: &mut Window, cx: &mut Context<Self>) {
        emit_plain(&self.on_stop, window, cx);
    }

    /// `handleClearOrDismiss`: the × button empties the composer, or stops listening when it is empty.
    fn clear_or_dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if !self.value(cx).is_empty() || !self.attachments.is_empty() {
            self.attachments.clear();
            self.set_text("", window, cx);
            self.focus(window, cx);
            return;
        }
        if self.is_listening() {
            self.change_listening(false, window, cx);
        }
        emit_plain(&self.on_dismiss, window, cx);
    }

    fn open_models(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.models_open = true;
        self.active_model = self.current_index();
        // The list has no element to focus until it is drawn.
        let list = self.models_list.clone();
        window.on_next_frame(move |window, cx| list.focus(window, cx));
        cx.notify();
    }

    fn choose_model(&mut self, index: usize, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.models.get(index).map(|model| model.id.clone()) else {
            return;
        };
        self.inner_model = Some(id.clone());
        emit(&self.on_model_change, id, window, cx);
        self.models_open = false;
        if by_key {
            focus_from_key(&self.models_button, window, cx);
        } else {
            self.models_button.focus(window, cx);
        }
        cx.notify();
    }

    /// The keys of the model list (`onListKeyDown`).
    fn on_list_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let len = self.models.len();
        if !self.models_open || len == 0 || modified_move(&event.keystroke) {
            return;
        }
        match event.keystroke.key.as_str() {
            "down" => self.active_model = (self.active_model + 1) % len,
            "up" => self.active_model = (self.active_model + len - 1) % len,
            "home" => self.active_model = 0,
            "end" => self.active_model = len - 1,
            "enter" | "space" => self.choose_model(self.active_model, true, window, cx),
            "escape" => {
                self.models_open = false;
                focus_from_key(&self.models_button, window, cx);
            }
            "tab" => {
                self.models_open = false;
                focus_from_key(&self.models_button, window, cx);
                if !event.keystroke.modifiers.shift {
                    focus::tab(event, window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

/// Runs `handler` with `value` once this view's update has ended, so that it may update the view.
fn emit<T: 'static>(handler: &Option<Handler<T>>, value: T, window: &mut Window, cx: &mut App) {
    if let Some(handler) = handler.clone() {
        window.defer(cx, move |window, cx| handler(&value, window, cx));
    }
}

/// [`emit`] for a handler that takes nothing.
fn emit_plain(handler: &Option<Plain>, window: &mut Window, cx: &mut App) {
    if let Some(handler) = handler.clone() {
        window.defer(cx, move |window, cx| handler(window, cx));
    }
}

/// `matchesAccept`: whether a file of this name passes `accept` (`image/*,.pdf`).
fn matches_accept(name: &str, accept: Option<&str>) -> bool {
    let rules: Vec<String> = accept
        .unwrap_or_default()
        .split(',')
        .map(|rule| rule.trim().to_lowercase())
        .filter(|rule| !rule.is_empty())
        .collect();
    let (name, mime) = (name.to_lowercase(), mime_of(name));
    rules.is_empty()
        || rules.iter().any(|rule| {
            if rule.starts_with('.') {
                name.ends_with(rule.as_str())
            } else if rule.ends_with("/*") {
                mime.starts_with(&rule[..rule.len() - 1])
            } else {
                mime == rule
            }
        })
}

/// `formatBytes`.
fn format_bytes(bytes: u64) -> String {
    let n = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", to_fixed(n / 1024., if bytes < 10240 { 1 } else { 0 }))
    } else {
        format!("{} MB", to_fixed(n / 1024. / 1024., 1))
    }
}

/// `AttachmentIcon`.
fn attachment_icon(name: &str, color: Hsla) -> AnyElement {
    let extension = Path::new(name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let size = px(14.);
    match extension.as_str() {
        "csv" | "xls" | "xlsx" | "json" | "tsv" => PathIcon::stroked(FILE_SHEET, 2., size, color).into_any_element(),
        "ts" | "tsx" | "js" | "jsx" | "py" | "rb" | "go" | "rs" | "java" | "c" | "cpp" | "cs" | "php" | "sh"
        | "html" | "css" | "md" | "txt" | "yml" | "yaml" | "sql" => {
            PathIcon::stroked(FILE_CODE, 2., size, color).into_any_element()
        }
        _ if mime_of(name).starts_with("text/") => PathIcon::stroked(FILE_CODE, 2., size, color).into_any_element(),
        _ => Icon::new(IconName::FileText).size(size).color(color).into_any_element(),
    }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// The colors: `dark` is the composer's own, and `app_dark` the app's, which EasyUI's `dark:` classes outside its
/// `theme` follow.
#[derive(Clone, Copy)]
struct Colors {
    dark: bool,
    app_dark: bool,
}

/// The ground, border and text of a button.
#[derive(Clone, Copy)]
struct Face {
    ground: Hsla,
    border: Hsla,
    ink: Hsla,
}

impl Colors {
    fn pick(self, light: Hsla, dark: Hsla) -> Hsla {
        if self.dark { dark } else { light }
    }

    /// Black on the light ground, white on the dark one.
    fn over(self, light: f32, dark: f32) -> Hsla {
        self.pick(black().opacity(light), white().opacity(dark))
    }

    fn app(self, light: Hsla, dark: Hsla) -> Hsla {
        if self.app_dark { dark } else { light }
    }

    fn surface(self) -> Hsla {
        self.pick(white(), hex(0x18181b))
    }

    fn ink(self) -> Hsla {
        self.pick(hex(0x111113), hex(0xf4f4f5))
    }

    /// `focus-visible:ring-2`
    fn ring(self) -> Hsla {
        self.app(hex(NEUTRAL_400).opacity(0.7), white().opacity(0.4))
    }

    /// `circleBtnClasses`, and the model's button.
    fn button(self, hovered: bool) -> Face {
        Face {
            ground: match (self.dark, hovered) {
                (false, false) => hex(0xf1f1f3).opacity(0.9),
                (false, true) => hex(0xe4e4e7).opacity(0.95),
                (true, false) => hex(0x2c2c30).opacity(0.85),
                (true, true) => hex(0x3a3a40).opacity(0.95),
            },
            border: self.over(0.07, 0.08),
            ink: match (self.dark, hovered) {
                (false, false) => hex(0x27272a),
                (false, true) => hex(0x09090b),
                (true, false) => hex(0xe4e4e7),
                (true, true) => white(),
            },
        }
    }

    /// `activeMicClasses`
    fn listening(self) -> Face {
        Face {
            ground: self.pick(hex(0xe9e9ec).opacity(0.95), hex(0x323237).opacity(0.9)),
            border: self.over(0.14, 0.15),
            ink: self.pick(hex(0x09090b), white()),
        }
    }

    /// `sendBtnClasses`
    fn send(self, hovered: bool) -> Face {
        let ground = match (self.dark, hovered) {
            (false, false) => hex(0x111113),
            (false, true) => hex(0x27272a),
            (true, false) => hex(0xf4f4f5),
            (true, true) => white(),
        };
        Face {
            ground,
            border: gpui::transparent_black(),
            ink: self.pick(white(), hex(0x111113)),
        }
    }

    /// The composer's drop shadows.
    fn shadows(self) -> Vec<BoxShadow> {
        if self.dark {
            vec![shadow(0., 20., 48., -24., black().opacity(0.85))]
        } else {
            let ink = hex(0x0f0f14);
            vec![
                shadow(0., 2., 6., 0., ink.opacity(0.04)),
                shadow(0., 20., 44., -24., ink.opacity(0.16)),
            ]
        }
    }
}

/// The drop shadows of a faint composer, outside of it alone. GPUI paints a shadow under its element too, where it
/// would show through the faint ground; a browser makes the element faint as one picture, without a shadow inside it.
fn outer_shadows(shadows: Vec<BoxShadow>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let far = bounds.dilate(px(120.));
            let paint = |from: Point<Pixels>, to: Point<Pixels>, window: &mut Window| {
                let mask = ContentMask {
                    bounds: Bounds::from_corners(from, to),
                };
                window.with_content_mask(Some(mask), |window| {
                    window.paint_drop_shadows(bounds, Corners::all(px(RADIUS)), &shadows);
                });
            };
            paint(far.origin, point(far.right(), bounds.top()), window);
            paint(point(far.left(), bounds.bottom()), far.bottom_right(), window);
            paint(
                point(far.left(), bounds.top()),
                point(bounds.left(), bounds.bottom()),
                window,
            );
            paint(
                point(bounds.right(), bounds.top()),
                point(far.right(), bounds.bottom()),
                window,
            );
            // Under the round corners at the bottom, 2px at a time.
            for row in (0..RADIUS as usize).step_by(2) {
                let up = RADIUS - row as f32 - 1.;
                let inset = px(RADIUS - (RADIUS * RADIUS - up * up).sqrt());
                let (top, bottom) = (bounds.bottom() - px(row as f32 + 2.), bounds.bottom() - px(row as f32));
                paint(point(bounds.left(), top), point(bounds.left() + inset, bottom), window);
                paint(
                    point(bounds.right() - inset, top),
                    point(bounds.right(), bottom),
                    window,
                );
            }
        },
    )
    .absolute()
    // Over the border, from inside of which GPUI places a child.
    .top(px(-1.))
    .left(px(-1.))
    .right(px(-1.))
    .bottom(px(-1.))
}

/// A round button of the toolbar, before its icon.
struct Round {
    id: ElementId,
    title: SharedString,
    enabled: bool,
    focus: FocusHandle,
    rest: Face,
    hovered: Face,
    /// How far it has come in (1 for the ones that stay).
    shown: f32,
    raised: bool,
    /// How `whileTap` moves.
    tap: Transition,
}

impl CrystalPrompt {
    /// A round button (`sm:h-10 sm:w-10`) with an `icon` built from its color and how large it is drawn.
    fn round(
        &self,
        button: Round,
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
        icon: impl FnOnce(Hsla, f32) -> AnyElement,
        on_click: impl Fn(&mut Self, &FocusHandle, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<gpui::Div> {
        let Round {
            id,
            title,
            enabled,
            focus,
            rest,
            hovered,
            shown,
            raised,
            tap,
        } = button;
        let side = if is_sm(window) { 40. } else { 36. };
        let focus = focus.tab_stop(enabled);
        if !enabled && focus.is_focused(window) {
            focus::leave(window, cx);
        }
        let pointer = Pointer::of(window, cx, &id);
        let held = key_press(window, cx, &id, "held", &focus);
        let pressed = enabled && (pointer.pressed || *held.read(cx));
        let tapped = motion::animate(window, cx, child_id(&id, "tap"), if pressed { 0.94 } else { 1. }, tap);
        let scale = tapped * (0.84 + 0.16 * shown);
        let face = if pointer.hovered { hovered } else { rest };
        let mut color =
            |name, target| motion::transition_color(window, cx, child_id(&id, name), target, Tween::TAILWIND);
        let ground = color("ground", face.ground);
        let border = color("border", face.border);
        let ink = color("ink", face.ink);
        let focus_shown = enabled && is_focus_visible(&focus, window, cx);
        let radius = px(side / 2.);
        let click_focus = focus.clone();
        let element = div()
            .id(id.clone())
            .relative()
            .flex_none()
            .size(px(side))
            .flex()
            .items_center()
            .justify_center()
            .opacity(shown.clamp(0., 1.) * if enabled { 1. } else { 0.5 })
            .tooltip(html_title::tooltip(title))
            .child(
                scaled(scale)
                    .rounded(radius)
                    .border(px(scale))
                    .border_color(border)
                    .bg(ground)
                    .when(raised, |face| face.tw_shadow_sm())
                    .when(focus_shown, |face| {
                        face.child(outline_with_border(radius, scale, 2., 0., colors.ring()))
                    }),
            )
            .child(div().relative().flex().child(icon(ink, scale)));
        let element = pointer.track(element);
        if enabled {
            track_key_press(element.track_focus(&focus), &held, TAP_KEYS)
                .cursor_pointer()
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    if accepts_click(&click_focus, event, cx) {
                        on_click(this, &click_focus, window, cx);
                    }
                }))
        } else {
            element.cursor_not_allowed()
        }
    }

    /// One of the round buttons that stay, over the crystals.
    #[allow(clippy::too_many_arguments)]
    fn control(
        &self,
        id: ElementId,
        title: impl Into<SharedString>,
        enabled: bool,
        faces: (Face, Face),
        colors: Colors,
        panes: &mut Vec<(Measured, f32)>,
        window: &mut Window,
        cx: &mut Context<Self>,
        icon: impl FnOnce(Hsla, f32) -> AnyElement,
        on_click: impl Fn(&mut Self, &FocusHandle, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<gpui::Div> {
        let measured = Measured::new(window, cx, child_id(&id, "bounds"));
        let probe = measured.probe();
        // A faint button lets the crystals through as they are.
        if enabled {
            panes.push((measured, RADIUS));
        }
        let button = Round {
            focus: keyed_focus(window, cx, child_id(&id, "focus"), enabled),
            id,
            title: title.into(),
            enabled,
            rest: faces.0,
            hovered: faces.1,
            shown: 1.,
            raised: false,
            tap: Spring::FRAMER_SCALE.into(),
        };
        self.round(button, colors, window, cx, icon, on_click).child(probe)
    }

    /// The chips of the files, in a row that opens and closes.
    fn attachments(
        &mut self,
        id: &ElementId,
        colors: Colors,
        panes: &mut Vec<(Measured, f32)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shown = !self.attachments.is_empty();
        if shown {
            self.chips = self.attachments.clone();
        }
        let progress = motion::presence(window, cx, child_id(id, "chips"), shown, Tween::new(0.18, QUICK));
        let Some(progress) = progress else {
            self.chips.clear();
            return None;
        };
        let chips: Vec<AnyElement> = self
            .chips
            .iter()
            .map(|file| Self::chip(id, file, colors, panes, window, cx))
            .collect();
        let row = div()
            .w_full()
            .flex()
            .flex_wrap()
            .gap_1p5()
            .px_1()
            .pb_2()
            .children(chips);
        Some(
            layout::auto_height(window, cx, child_id(id, "chips-height"), progress, row)
                .opacity(progress.clamp(0., 1.))
                .into_any_element(),
        )
    }

    fn chip(
        id: &ElementId,
        file: &Attachment,
        colors: Colors,
        panes: &mut Vec<(Measured, f32)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let id = ElementId::from((child_id(id, "chip"), file.id.to_string()));
        let measured = Measured::new(window, cx, child_id(&id, "bounds"));
        let probe = measured.probe();
        panes.push((measured, f32::from(theme.rounded_xl())));

        let icon_ink = colors.app(hex(NEUTRAL_600), hex(NEUTRAL_300));
        let picture = mime_of(&file.name).starts_with("image/");
        let thumbnail = if picture {
            square_photo(child_id(&id, "photo"), file.path.clone(), window, cx)
                .map(|photo| img(photo).size_full().rounded(theme.rounded_lg()).into_any_element())
        } else {
            Some(attachment_icon(&file.name, icon_ink))
        };

        let remove = child_id(&id, "remove");
        let focus = keyed_focus(window, cx, child_id(&remove, "focus"), true);
        let hover = Hover::colors(window, cx, remove.clone());
        let hovered_ground = colors.app(black().opacity(0.06), white().opacity(0.09));
        let ink = hover.mix(hex(NEUTRAL_500), colors.app(hex(NEUTRAL_900), white()));
        let (file_id, click_focus) = (file.id, focus.clone());
        let remove = div()
            .id(remove)
            .track_focus(&focus)
            .relative()
            .flex_none()
            .size_6()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded(theme.rounded_lg())
            .bg(hover.mix(hovered_ground.opacity(0.), hovered_ground))
            .on_hover(hover.listener())
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if accepts_click(&click_focus, event, cx) {
                    this.attachments.retain(|file| file.id != file_id);
                    // The button goes, and a browser leaves its focus to the page.
                    focus::leave(window, cx);
                    cx.notify();
                }
            }))
            .child(Icon::new(IconName::X).size(px(12.)).color(ink))
            .when(is_focus_visible(&focus, window, cx), |button| {
                button.child(outline(theme.rounded_lg(), 2., 0., colors.ring()))
            });

        div()
            .relative()
            .h_10()
            .max_w_full()
            .flex()
            .items_center()
            .gap_2()
            .rounded(theme.rounded_xl())
            .border_1()
            .border_color(colors.over(0.07, 0.08))
            .bg(colors.pick(hex(0xf4f4f5).opacity(0.95), hex(0x26262b).opacity(0.9)))
            .text_color(colors.pick(hex(NEUTRAL_800), hex(NEUTRAL_200)))
            .py_1()
            .pl_1p5()
            .pr_1()
            .child(probe)
            .child(
                div()
                    .flex_none()
                    .size_7()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme.rounded_lg())
                    .bg(colors.app(black().opacity(0.05), white().opacity(0.08)))
                    .children(thumbnail),
            )
            .child(
                div()
                    .min_w_0()
                    .line_height(relative(1.25))
                    .child(
                        truncated(file.name.clone())
                            .max_w(px(140.))
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(hex(NEUTRAL_500))
                            .child(format_bytes(file.size)),
                    ),
            )
            .child(remove)
            .into_any_element()
    }

    /// The model's button and its list (`ModelSelector`).
    fn model_selector(
        &mut self,
        id: &ElementId,
        colors: Colors,
        theme: &Theme,
        panes: &mut Vec<(Measured, f32)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let name = self.current_model()?.name.clone();
        let id = child_id(id, "models");
        let sm = is_sm(window);
        let enabled = !self.disabled;
        if !enabled {
            self.models_open = false;
        }
        let height = if sm { 40. } else { 36. };
        let radius = px(height / 2.);
        let measured = Measured::new(window, cx, child_id(&id, "bounds"));
        // `place`: over the button when there is room for the list there, or more than under it.
        if self.models_open
            && let Some(bounds) = measured.bounds(cx)
        {
            let over = bounds.top();
            let under = window.viewport_size().height - bounds.bottom();
            self.models_up = over >= px(190.) || over > under;
        }

        let focus = self.models_button.clone().tab_stop(enabled);
        let hover = Hover::colors(window, cx, id.clone());
        let (rest, hovered) = (colors.button(false), colors.button(true));
        let ink = hover.mix(rest.ink, hovered.ink);
        let turn = motion::animate(
            window,
            cx,
            child_id(&id, "turn"),
            if self.models_open { std::f32::consts::PI } else { 0. },
            Tween::TAILWIND,
        );
        let focus_shown = enabled && is_focus_visible(&focus, window, cx);
        let click_focus = focus.clone();
        let button = div()
            .id(id.clone())
            .relative()
            .h(px(height))
            .max_w(px(if sm { 180. } else { 140. }))
            .flex()
            .items_center()
            .gap_1p5()
            .rounded(radius)
            .border_1()
            .border_color(rest.border)
            .bg(hover.mix(rest.ground, hovered.ground))
            .px_3()
            .tw_text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .on_hover(hover.listener())
            .child(measured.probe())
            .child(truncated(name).min_w_0())
            .child(
                div().flex_none().child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(14.))
                        .color(ink.opacity(0.7))
                        .rotate(radians(turn)),
                ),
            )
            .when(focus_shown, |button| {
                button.child(outline_with_border(radius, 1., 2., 0., colors.ring()))
            })
            .map(|button| {
                if enabled {
                    button.track_focus(&focus).cursor_pointer().on_click(cx.listener(
                        move |this, event: &ClickEvent, window, cx| {
                            if !accepts_click(&click_focus, event, cx) {
                                return;
                            }
                            if this.models_open {
                                this.models_open = false;
                                cx.notify();
                            } else {
                                this.open_models(window, cx);
                            }
                        },
                    ))
                } else {
                    button.opacity(0.5).cursor_not_allowed()
                }
            });
        if enabled {
            panes.push((measured, f32::from(radius)));
        }
        let list = self.model_list(&id, colors, theme, window, cx);
        Some(
            div()
                .relative()
                .min_w_0()
                .child(button)
                .children(list)
                .into_any_element(),
        )
    }

    fn model_list(
        &self,
        id: &ElementId,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.models_open;
        let progress = motion::presence(window, cx, child_id(id, "list"), open, Tween::new(0.14, QUICK))?;
        let bounds = Measured::new(window, cx, child_id(id, "list-bounds"));
        let button = Measured::new(window, cx, child_id(id, "bounds"));
        let options: Vec<AnyElement> = self
            .models
            .iter()
            .enumerate()
            .map(|(index, model)| self.model_option(id, index, model, colors, theme, window, cx))
            .collect();
        let crystals = self.crystals.clone();
        let (from_crystals, follow_hover) = (self.crystals.clone(), self.follow_hover);
        let list = div()
            .id(child_id(id, "listbox"))
            .relative()
            .occlude()
            .track_focus(&self.models_list)
            .on_key_down(cx.listener(Self::on_list_key))
            // The list is inside the composer, whose crystals follow the pointer over it.
            .on_mouse_move(move |event: &MouseMoveEvent, _, _| {
                if follow_hover {
                    crystals.borrow_mut().point_at_window(event.position);
                }
            })
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, _, _| {
                if !hovered {
                    from_crystals.borrow_mut().release();
                }
            })
            .w(px(240.))
            .flex()
            .flex_col()
            .opacity(progress.clamp(0., 1.))
            .rounded(theme.rounded_2xl())
            .border_1()
            .border_color(colors.over(0.09, 0.11))
            .bg(colors.pick(white().opacity(0.95), hex(0x1d1d21).opacity(0.95)))
            .text_color(colors.ink())
            .shadow(vec![if colors.dark {
                shadow(0., 18., 40., -10., black().opacity(0.75))
            } else {
                shadow(0., 14., 34., -10., hex(0x0f0f14).opacity(0.18))
            }])
            .p_1p5()
            .child(bounds.probe())
            .children(options)
            .when(open, |list| {
                list.on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    // A press on the button is the button's to close the list by.
                    let on_button = button.bounds(cx).is_some_and(|bounds| bounds.contains(&event.position));
                    if !on_button {
                        this.models_open = false;
                        cx.notify();
                    }
                }))
            });
        // It slides 6px in and 4px out.
        let slide = (1. - progress) * if open { 6. } else { 4. };
        let at = div().absolute().left_0();
        Some(if self.models_up {
            at.top_0()
                .child(popover(Anchor::BottomLeft, point(px(0.), px(slide - 8.)), list))
                .into_any_element()
        } else {
            at.top_full()
                .child(popover(Anchor::TopLeft, point(px(0.), px(8. - slide)), list))
                .into_any_element()
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn model_option(
        &self,
        id: &ElementId,
        index: usize,
        model: &CrystalPromptModel,
        colors: Colors,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = ElementId::from((child_id(id, "option"), index.to_string()));
        let lit = colors.over(0.05, 0.08);
        let ground = motion::transition_color(
            window,
            cx,
            child_id(&id, "ground"),
            if index == self.active_model {
                lit
            } else {
                lit.opacity(0.)
            },
            Tween::TAILWIND,
        );
        div()
            .id(id)
            .w_full()
            .flex()
            .items_start()
            .justify_between()
            .gap_2()
            .rounded(theme.rounded_xl())
            .bg(ground)
            .px_2p5()
            .py_2()
            .cursor_pointer()
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered && this.active_model != index {
                    this.active_model = index;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| this.choose_model(index, false, window, cx)))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_size(px(12.5))
                            .line_height(px(18.75))
                            .font_weight(FontWeight::MEDIUM)
                            .child(truncated(model.name.clone()).min_w_0())
                            .children(model.badge.clone().map(|badge| {
                                div()
                                    .flex_none()
                                    .rounded(theme.rounded_md())
                                    .bg(colors.over(0.06, 0.1))
                                    .px_1p5()
                                    .py_0p5()
                                    .text_size(px(10.))
                                    .line_height(px(10.))
                                    .text_color(colors.pick(hex(NEUTRAL_600), hex(NEUTRAL_300)))
                                    .child(badge)
                            })),
                    )
                    .children(model.description.clone().map(|description| {
                        truncated(description)
                            .mt_0p5()
                            .text_size(px(11.))
                            .line_height(px(16.5))
                            .text_color(colors.app(hex(NEUTRAL_500), hex(NEUTRAL_400)))
                    })),
            )
            .when(index == self.current_index(), |option| {
                option.child(
                    div().flex_none().mt_0p5().child(
                        Icon::new(IconName::Check)
                            .size(px(14.))
                            .stroke_width(2.2)
                            .color(colors.ink().opacity(0.85)),
                    ),
                )
            })
            .into_any_element()
    }

    /// The send button, a stop button while a reply streams, there while there is something to send or to stop.
    fn send(&self, id: &ElementId, colors: Colors, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let id = child_id(id, "send");
        let streaming = self.streaming;
        let quick = Tween::new(0.16, QUICK);
        let shown = streaming || self.has_content(cx);
        let progress = motion::presence_with_initial(window, cx, child_id(&id, "presence"), shown, false, quick);
        let Some(progress) = progress else {
            // The button has gone, and a browser leaves its focus to the page.
            if self.send_button.is_focused(window) {
                focus::leave(window, cx);
            }
            return None;
        };
        let button = Round {
            id,
            title: if streaming { "Stop (Esc)" } else { "Send prompt" }.into(),
            enabled: !self.disabled,
            focus: self.send_button.clone(),
            rest: colors.send(false),
            hovered: colors.send(true),
            shown: progress,
            raised: true,
            tap: quick.into(),
        };
        let icon = move |ink: Hsla, scale: f32| {
            if streaming {
                // lucide's `square` filled: 20 of its 24 units with its stroke.
                div()
                    .size(px(14. * 20. / 24. * scale))
                    .rounded(px(14. * 3. / 24. * scale))
                    .bg(ink)
                    .into_any_element()
            } else {
                Icon::new(IconName::ArrowUp)
                    .size(px(17. * scale))
                    .stroke_width(2.1)
                    .color(ink)
                    .into_any_element()
            }
        };
        Some(
            self.round(button, colors, window, cx, icon, |this, _, window, cx| {
                if this.streaming {
                    this.stop(window, cx);
                } else {
                    this.submit(window, cx);
                }
            })
            .into_any_element(),
        )
    }

    fn has_content(&self, cx: &App) -> bool {
        !self.value(cx).trim().is_empty() || !self.attachments.is_empty()
    }

    /// The buttons under the field.
    fn toolbar(
        &mut self,
        id: &ElementId,
        colors: Colors,
        theme: &Theme,
        panes: &mut Vec<(Measured, f32)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let sm = is_sm(window);
        let gap = px(if sm { 8. } else { 6. });
        let enabled = !self.disabled;
        let faces = (colors.button(false), colors.button(true));
        let full = self.allow_attachments && self.on_add.is_none() && self.attachments.len() >= self.max_files;
        let add = self.control(
            child_id(id, "add"),
            self.add_label.clone(),
            enabled && !full,
            faces,
            colors,
            panes,
            window,
            cx,
            |ink, scale| {
                Icon::new(IconName::Plus)
                    .size(px(18. * scale))
                    .stroke_width(1.9)
                    .color(ink)
                    .into_any_element()
            },
            |this, _, window, cx| {
                if this.on_add.is_some() {
                    emit_plain(&this.on_add, window, cx);
                } else if this.allow_attachments {
                    this.pick_files(window, cx);
                }
            },
        );
        let models = self.model_selector(id, colors, theme, panes, window, cx);
        let actions = self.actions.clone().map(|build| build(window, cx));
        let send = self.send(id, colors, window, cx);
        let listening = self.is_listening();
        let microphone = self.control(
            child_id(id, "microphone"),
            if listening {
                "Listening active (click to pause)"
            } else {
                "Start voice listening"
            },
            enabled,
            if listening {
                (colors.listening(), colors.listening())
            } else {
                faces
            },
            colors,
            panes,
            window,
            cx,
            move |ink, scale| {
                let size = px(17. * scale);
                if listening {
                    PathIcon::stroked(MIC, 1.85, size, ink).into_any_element()
                } else {
                    PathIcon::stroked(MIC_OFF, 1.85, size, ink.opacity(0.75)).into_any_element()
                }
            },
            |this, _, window, cx| {
                let listening = !this.is_listening();
                this.change_listening(listening, window, cx);
            },
        );
        let clear = self.control(
            child_id(id, "clear"),
            if self.has_content(cx) { "Clear" } else { "Dismiss" },
            enabled,
            faces,
            colors,
            panes,
            window,
            cx,
            |ink, scale| {
                Icon::new(IconName::X)
                    .size(px(17. * scale))
                    .stroke_width(1.85)
                    .color(ink)
                    .into_any_element()
            },
            |this, _, window, cx| this.clear_or_dismiss(window, cx),
        );
        div()
            .relative()
            .mt(px(if sm { 20. } else { 16. }))
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(gap)
                    .child(add)
                    .children(models)
                    .children(actions),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(gap)
                    .children(send)
                    .child(microphone)
                    .child(clear),
            )
    }

    /// The text field, and the error under it.
    fn field(&self, colors: Colors, sm: bool) -> gpui::Div {
        div()
            .relative()
            .px_1()
            .pt_0p5()
            .child(
                div()
                    .w_full()
                    .min_h(px(28.))
                    .max_h(px(self.max_height.max(28.)))
                    .flex()
                    .flex_col()
                    .text_size(px(if sm { 15. } else { 16. }))
                    .line_height(px(24.))
                    .text_color(colors.ink())
                    .when(self.disabled, |field| field.cursor_not_allowed())
                    .child(self.input.clone()),
            )
            .children(self.error.clone().map(|error| {
                truncated(error)
                    .mt_1()
                    .text_size(px(11.5))
                    .line_height(px(17.25))
                    .text_color(hex(ROSE_500))
            }))
    }

    /// What covers the composer while files are dragged over it.
    fn drop_overlay(
        &self,
        id: &ElementId,
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let over = self.dragging && cx.has_active_drag();
        let shown = motion::presence(
            window,
            cx,
            child_id(id, "drop"),
            over,
            Tween::new(0.12, Easing::EASE_OUT),
        )?;
        let ink = colors.pick(hex(NEUTRAL_800), hex(NEUTRAL_100));
        let ring = colors.pick(hex(NEUTRAL_400), white().opacity(0.35));
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .gap_2()
                .rounded(px(RADIUS))
                .bg(colors.surface().opacity(0.9))
                .opacity(shown.clamp(0., 1.))
                .text_size(px(13.5))
                .line_height(relative(1.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .child(Icon::new(IconName::Paperclip).size(px(16.)).color(ink))
                .child("Drop files to attach")
                .child(outline(px(RADIUS), 2., 0., ring)),
        )
    }
}

impl Render for CrystalPrompt {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(value) = self.default_value.take() {
            self.input.update(cx, |input, cx| input.set_value(value, cx));
        }
        let id = ElementId::from(("crystal-prompt", cx.entity_id()));
        let theme = cx.theme().clone();
        let app_dark = theme.is_dark();
        let colors = Colors {
            dark: match self.theme {
                CrystalPromptTheme::Auto => app_dark,
                CrystalPromptTheme::Light => false,
                CrystalPromptTheme::Dark => true,
            },
            app_dark,
        };
        let sm = is_sm(window);
        let listening = self.is_listening();
        let placeholder = if listening {
            &self.listening_placeholder
        } else {
            &self.placeholder
        };
        let disabled = self.disabled;
        if disabled && self.input.read(cx).is_focused(window) {
            focus::leave(window, cx);
        }
        self.input.update(cx, |input, cx| {
            input.set_placeholder_color(hex(0x71717a));
            if input.placeholder_text() != placeholder {
                input.set_placeholder(placeholder.clone(), cx);
            }
            if input.is_disabled() != disabled {
                input.set_disabled(disabled, cx);
            }
        });

        let mut panes = Vec::new();
        let chips = self.attachments(&id, colors, &mut panes, window, cx);
        let field = self.field(colors, sm);
        let toolbar = self.toolbar(&id, colors, &theme, &mut panes, window, cx);
        let drop = self.drop_overlay(&id, colors, window, cx);

        let look = Look {
            listening,
            dark: colors.dark,
            stops: self.palette.stops(colors.dark),
            intensity: self.crystal_intensity.clamp(0.2, 2.),
            height: self.crystal_height.clamp(12., 96.),
            follow_hover: self.follow_hover,
        };
        let (crystals, paused) = (self.crystals.clone(), self.paused);
        let lattice = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                let panes: Vec<Pane> = panes
                    .iter()
                    .filter_map(|(measured, radius)| {
                        let bounds = measured.bounds(cx)?;
                        Some(Pane {
                            bounds,
                            radius: *radius,
                        })
                    })
                    .collect();
                crystals.borrow_mut().paint(bounds, &look, paused, &panes, window);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        // `hover:` comes after `focus-within:` in Tailwind's order, so it wins.
        let border = if self.hovered {
            colors.over(0.15, 0.16)
        } else if self.within.contains_focused(window, cx) {
            colors.over(0.25, 0.25)
        } else {
            colors.over(0.09, 0.09)
        };
        let mut color =
            |name, target| motion::transition_color(window, cx, child_id(&id, name), target, Tween::tailwind(0.2));
        let (border, surface) = (color("border", border), color("surface", colors.surface()));

        let follow = |crystals: &Rc<RefCell<Crystals>>, on: bool| {
            let crystals = crystals.clone();
            move |position: Point<Pixels>| {
                if on {
                    crystals.borrow_mut().point_at_window(position);
                }
            }
        };
        let (moved, pressed) = (
            follow(&self.crystals, self.follow_hover),
            follow(&self.crystals, self.follow_hover),
        );
        let composer = div()
            .id(id)
            .track_focus(&self.within)
            // The composer itself takes no focus, only what is in it.
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, _| {
                pressed(event.position);
                window.prevent_default();
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, _| moved(event.position))
            // A key does not take the pointer away: the crystals stay up while the user types.
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.hovered = *hovered;
                if !hovered {
                    this.crystals.borrow_mut().release();
                }
                cx.notify();
            }))
            .relative()
            .w_full()
            .min_h(px(if sm { 144. } else { 136. }))
            .flex()
            .flex_col()
            .justify_between()
            .rounded(px(RADIUS))
            .border_1()
            .border_color(border)
            .bg(surface)
            .map(|composer| {
                if disabled {
                    composer.child(outer_shadows(colors.shadows()))
                } else {
                    composer.shadow(colors.shadows())
                }
            })
            .text_color(colors.ink())
            .px(px(if sm { 20. } else { 16. }))
            .pt_4()
            .pb(px(if sm { 16. } else { 14. }))
            .when(disabled, |composer| composer.opacity(0.6))
            .when(self.allow_attachments, |composer| {
                composer
                    .on_drag_move(cx.listener(|this, event: &DragMoveEvent<ExternalPaths>, _, cx| {
                        let over = !this.disabled && event.bounds.contains(&event.event.position);
                        if this.dragging != over {
                            this.dragging = over;
                            cx.notify();
                        }
                    }))
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                        this.dragging = false;
                        this.attach(paths.paths().to_vec(), window, cx);
                        cx.notify();
                    }))
            })
            // The dark composer's `inset` shadow, which CSS draws inside the border.
            .when(colors.dark, |composer| {
                composer.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(RADIUS - 1.))
                        .shadow(vec![BoxShadow {
                            inset: true,
                            ..shadow(0., 1., 0., 0., white().opacity(0.05))
                        }]),
                )
            })
            .child(lattice)
            .children(chips)
            .child(field)
            .child(toolbar)
            .children(drop);
        div()
            .w_full()
            .max_w(px(620.))
            .font_family(theme.font_sans.clone())
            .child(composer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_takes_types_groups_and_extensions() {
        assert!(matches_accept("a.PNG", Some("image/*, .pdf")));
        assert!(matches_accept("b.pdf", Some("image/*, .pdf")));
        assert!(!matches_accept("c.txt", Some("image/*, .pdf")));
        assert!(matches_accept("d.pdf", Some("application/pdf")));
        assert!(matches_accept("e.anything", Some(" , ")));
        assert!(matches_accept("e.anything", None));
    }

    #[test]
    fn sizes_read_as_easyuis() {
        assert_eq!(format_bytes(300), "300 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(23000), "22 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024 + 300_000), "5.3 MB");
    }
}
