//! EasyUI's Prompt Input (<https://easyui.site/components/prompt-input>): the chat composer. Its text field grows and
//! shrinks with a spring as lines come and go; files attach by a button or by dropping them on it, as chips; a small
//! model picker sits in the toolbar; and the send button turns into a stop button, ringed by a turning arc and a soft
//! glow, while a reply streams.
//!
//! It is a view, as its text field is a [`TextInput`]:
//!
//! ```no_run
//! use egpui::prompt_input::PromptInput;
//! use gpui::{Context, Entity, Window, prelude::*};
//!
//! struct Chat {
//!     composer: Entity<PromptInput>,
//! }
//!
//! impl Chat {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let composer = cx.new(|cx| {
//!             PromptInput::new(window, cx).on_send(|payload, _, _| {
//!                 println!("{}", payload.text);
//!                 true
//!             })
//!         });
//!         Self { composer }
//!     }
//! }
//! # impl Render for Chat {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.composer.clone() }
//! # }
//! ```
//!
//! # EasyUI との違い
//!
//! - `onSend` returns whether it took the message: `false` (EasyUI's throw or reject) puts it back in the box. It,
//!   `onStop` and `onModelChange` run after the composer's own update, so they may call
//!   [`PromptInput::set_streaming`] and the other setters.
//! - A file is a path ([`PromptSubmit::files`]); its type comes from its extension. The system's file dialog does not
//!   filter by `accept` (GPUI's has no filter); a file that does not match is refused after, as EasyUI refuses a
//!   dropped one. Pasting files is left out: GPUI's clipboard gives images, not files, and the text field pastes its
//!   own text.
//! - Alt+Enter sends, as the field sends on any Enter without Shift.
//! - The glow (a blurred conic gradient) is four colored, blurred shadows, one on each side, in the gradient's colors.
//! - `transform: scale` is left out where it only presses (`active:scale-*`, `whileTap`) and on the chips and the
//!   picker's list (which only fade); the stop square, the arrow and the ring change their size instead.
//! - The chips do not glide to their new places when one leaves (`layout`).
//! - The drop overlay's `backdrop-blur-sm` is left out (its ground is nearly opaque). `ring-dashed` is no Tailwind
//!   class, so its ring is solid, as in EasyUI.
//! - The card's `ring-1` and `focus-within` ring do not show, as in EasyUI: its inline `boxShadow` replaces them.
//! - `safeArea` pads nothing: GPUI windows have no safe area. `tabular-nums` is left out.
//! - A button that a key moved the focus to shows `focusRing`'s ring and, around it, the page's `:focus-visible`
//!   outline, which EasyUI's `outline-none` does not take away; so does the model list when a key opened it. The text
//!   field's outline is clipped by its box, as in EasyUI.
//! - GPUI clicks a focused button when Enter comes up, where a browser clicks on its press.
//! - The `aria-*`, `role` and `id` attributes, the screen reader hint and `className` are left out; the
//!   reduced-motion settings are not read.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, ElementId, Entity, ExternalPaths, FocusHandle, FontWeight, Hsla,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ObjectFit, ParentElement, PathBuilder, PathPromptOptions,
    Pixels, Render, ScrollHandle, SharedString, Styled, StyledImage, Subscription, Task, Window, canvas, div, img,
    prelude::*, px, relative, rgb,
};

use crate::focus::{self, accepts_click, focus_visible, is_focus_visible, outline};
use crate::icon::{Icon, IconName};
use crate::motion::Spring;
use crate::motion::{self, Easing, Tween};
use crate::overlay::{arc_points, auto_height, overlay};
use crate::path_icon::{PathIcon, round_dot};
use crate::scrollbar::{self, Scrollbar};
use crate::tailwind::{
    BREAKPOINT_SM, NEUTRAL_100, NEUTRAL_200, NEUTRAL_300, NEUTRAL_400, NEUTRAL_500, NEUTRAL_600, NEUTRAL_700,
    NEUTRAL_800, NEUTRAL_900, ROSE_500,
};
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::{ActiveTheme, gaussian_shadow, shadow};
use crate::truncate::TruncatedText;

/// `EASE_OUT`: `[0.23, 1, 0.32, 1]`.
const EASE_OUT: Easing = Easing::CubicBezier(0.23, 1., 0.32, 1.);

/// The component's own icons (`P`), drawn with round caps and joins.
const CLIP: &[&str] =
    &["m21 11.5-8.6 8.6a5.5 5.5 0 0 1-7.8-7.8l8.6-8.6a3.7 3.7 0 0 1 5.2 5.2l-8.6 8.6a1.8 1.8 0 0 1-2.6-2.6l7.9-7.9"];
const UP: &[&str] = &["M12 19V5M5.5 11.5 12 5l6.5 6.5"];
const CHECK: &[&str] = &["M5 12.5l4.5 4.5L19 7.5"];
const FILE: &[&str] = &["M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8ZM14 3v5h5"];
const CODE: &[&str] = &["m9 8-4 4 4 4M15 8l4 4-4 4"];
const TABLE: &[&str] = &["M4 5h16v14H4zM4 10h16M10 5v14"];
const ARCHIVE: &[&str] = &["M4 7h16v13H4zM3 4h18v3H3zM10 11h4"];
const PDF: &[&str] =
    &["M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8ZM14 3v5h5M8.5 15h1.8a1.2 1.2 0 0 0 0-2.4H8.5V17"];

/// The text field's padding (`py-2`), above and below.
const PAD_Y: f32 = 8.;

type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type SendHandler = Rc<dyn Fn(&PromptSubmit, &mut Window, &mut App) -> bool + 'static>;
type ModelHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type ElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

/// A model of the toolbar's picker (EasyUI's `PromptModel`).
#[derive(Clone, Debug, PartialEq)]
pub struct PromptModel {
    id: SharedString,
    name: SharedString,
    description: Option<SharedString>,
    badge: Option<SharedString>,
}

impl PromptModel {
    /// The model `name`, told apart by `id`.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            badge: None,
        }
    }

    /// A line under the name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A small pill after the name, as `Fast`.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Its id.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &SharedString {
        &self.name
    }
}

/// `DEFAULT_MODELS`.
fn default_models() -> Vec<PromptModel> {
    vec![
        PromptModel::new("fast", "Fast")
            .description("Quick answers for everyday questions")
            .badge("Fast"),
        PromptModel::new("balanced", "Balanced").description("Great quality at a good speed"),
        PromptModel::new("reasoning", "Reasoning")
            .description("Thinks longer for hard problems")
            .badge("Deep"),
    ]
}

/// What a send gives (EasyUI's `PromptSubmit`).
#[derive(Clone, Debug)]
pub struct PromptSubmit {
    /// The text, trimmed.
    pub text: String,
    /// The attached files.
    pub files: Vec<PathBuf>,
    /// The model picked.
    pub model: Option<PromptModel>,
}

/// An attached file (EasyUI's `PromptAttachment`).
#[derive(Clone, Debug)]
struct Attachment {
    id: usize,
    path: PathBuf,
    name: SharedString,
    size: u64,
    mime: String,
    modified: Option<SystemTime>,
    /// Whether it fades in: not when it comes with the chips' row (`AnimatePresence initial={false}`).
    enters: bool,
}

/// What a file is, for its chip's icon (`Kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Image,
    Pdf,
    Code,
    Data,
    Archive,
    File,
}

/// `kindOf`.
fn kind_of(name: &str, mime: &str) -> Kind {
    let name = name.to_lowercase();
    let ends = |extensions: &[&str]| {
        extensions
            .iter()
            .any(|extension| name.ends_with(&format!(".{extension}")))
    };
    if mime.starts_with("image/") {
        Kind::Image
    } else if mime == "application/pdf" || name.ends_with(".pdf") {
        Kind::Pdf
    } else if ends(&["zip", "tar", "gz", "rar", "7z"]) {
        Kind::Archive
    } else if ends(&["csv", "xls", "xlsx", "json", "tsv"]) {
        Kind::Data
    } else if ends(&[
        "ts", "tsx", "js", "jsx", "py", "rb", "go", "rs", "java", "c", "cpp", "cs", "php", "sh", "html", "css", "md",
        "txt", "yml", "yaml", "sql",
    ]) || mime.starts_with("text/")
    {
        Kind::Code
    } else {
        Kind::File
    }
}

/// The MIME type a browser gives a file of this name, for the extensions that `kindOf` and `accept` look at.
pub(crate) fn mime_of(name: &str) -> &'static str {
    let extension = Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_lowercase)
        .unwrap_or_default();
    match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "heic" => "image/heic",
        "pdf" => "application/pdf",
        "json" => "application/json",
        "zip" => "application/zip",
        "gz" => "application/gzip",
        "txt" => "text/plain",
        "csv" => "text/csv",
        "md" => "text/markdown",
        "html" => "text/html",
        "css" => "text/css",
        "js" => "text/javascript",
        _ => "",
    }
}

/// `matchesAccept`: whether a file passes `accept` (`image/*,.pdf`).
fn matches_accept(name: &str, mime: &str, accept: Option<&str>) -> bool {
    let Some(accept) = accept else {
        return true;
    };
    let rules: Vec<String> = accept
        .split(',')
        .map(|rule| rule.trim().to_lowercase())
        .filter(|rule| !rule.is_empty())
        .collect();
    if rules.is_empty() {
        return true;
    }
    let name = name.to_lowercase();
    let mime = mime.to_lowercase();
    rules.iter().any(|rule| {
        if rule.starts_with('.') {
            name.ends_with(rule.as_str())
        } else if let Some(prefix) = rule.strip_suffix('*').filter(|_| rule.ends_with("/*")) {
            mime.starts_with(prefix)
        } else {
            mime == *rule
        }
    })
}

/// JavaScript's `toFixed(digits)` of a positive number: the nearer of the two, the larger on a tie.
pub(crate) fn to_fixed(value: f64, digits: i32) -> String {
    let scale = 10f64.powi(digits);
    format!("{:.*}", digits as usize, (value * scale).round() / scale)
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

/// The length of `text` as JavaScript counts it, in UTF-16 units.
fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The streaming glow's opacity: breathing while a reply streams, then fading out.
#[derive(Clone, Copy)]
enum Glow {
    Off,
    Breathing(Instant),
    Fading { from: f32, since: Instant },
}

/// What the footer shows on the right (`hint`).
#[derive(Clone)]
enum Hint {
    Keys,
    Hidden,
    Custom(ElementBuilder),
}

/// The text field's settings that [`TextInput`] takes only when it is made.
#[derive(Clone, PartialEq)]
struct FieldSettings {
    placeholder: SharedString,
    max_length: usize,
    max_height: f32,
    enter_to_send: bool,
    disabled: bool,
}

/// The composer. See the [module](self).
pub struct PromptInput {
    entity: usize,
    input: Entity<TextInput>,
    input_subscription: Subscription,
    field: FieldSettings,
    built: FieldSettings,
    on_send: Option<SendHandler>,
    streaming: bool,
    on_stop: Option<Handler>,
    models: Vec<PromptModel>,
    model: Option<SharedString>,
    inner_model: Option<SharedString>,
    on_model_change: Option<ModelHandler>,
    allow_attachments: bool,
    max_files: usize,
    max_file_size_mb: f64,
    accept: Option<SharedString>,
    auto_focus: bool,
    actions: Option<ElementBuilder>,
    hint: Hint,
    safe_area: bool,

    attachments: Vec<Attachment>,
    leaving: Vec<Attachment>,
    next_id: usize,
    error: Option<SharedString>,
    error_reset: Option<Task<()>>,
    dragging: bool,
    history: Vec<String>,
    history_index: Option<usize>,
    draft: String,
    measured: Option<Pixels>,
    glow: Glow,
    hovered: Option<String>,
    focus: HashMap<String, FocusHandle>,
    focused_once: bool,

    picker_open: bool,
    picker_active: usize,
    picker_typed: String,
    picker_typed_reset: Option<Task<()>>,
    picker_bounds: Bounds<Pixels>,
    picker_scroll: ScrollHandle,
}

impl PromptInput {
    /// A composer with the default models: Enter sends, files attach.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = FieldSettings {
            placeholder: "Message the assistant\u{2026}".into(),
            max_length: 8000,
            max_height: 224.,
            enter_to_send: true,
            disabled: false,
        };
        let (input, input_subscription) = Self::make_input(&field, "", window, cx);
        Self {
            entity: cx.entity_id().as_u64() as usize,
            input,
            input_subscription,
            built: field.clone(),
            field,
            on_send: None,
            streaming: false,
            on_stop: None,
            models: default_models(),
            model: None,
            inner_model: None,
            on_model_change: None,
            allow_attachments: true,
            max_files: 5,
            max_file_size_mb: 10.,
            accept: None,
            auto_focus: false,
            actions: None,
            hint: Hint::Keys,
            safe_area: false,
            attachments: Vec::new(),
            leaving: Vec::new(),
            next_id: 0,
            error: None,
            error_reset: None,
            dragging: false,
            history: Vec::new(),
            history_index: None,
            draft: String::new(),
            measured: None,
            glow: Glow::Off,
            hovered: None,
            focus: HashMap::new(),
            focused_once: false,
            picker_open: false,
            picker_active: 0,
            picker_typed: String::new(),
            picker_typed_reset: None,
            picker_bounds: Bounds::default(),
            picker_scroll: ScrollHandle::new(),
        }
    }

    fn make_input(
        field: &FieldSettings,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, Subscription) {
        let input = cx.new(|cx| {
            TextInput::new(window, cx)
                .multiline(true)
                .submit_on_enter(field.enter_to_send)
                // `maxLength={maxLength + 400}`: the counter turns red before the field stops taking text.
                .max_length(field.max_length + 400)
                .max_height(px(field.max_height - PAD_Y * 2.))
                .placeholder(field.placeholder.clone())
                .disabled(field.disabled)
                .default_value(value)
        });
        let subscription = cx.subscribe_in(&input, window, Self::on_input);
        (input, subscription)
    }

    /// Runs `handler` with the message when it is sent; returning `false` puts the message back in the box.
    pub fn on_send(mut self, handler: impl Fn(&PromptSubmit, &mut Window, &mut App) -> bool + 'static) -> Self {
        self.on_send = Some(Rc::new(handler));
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

    /// The picker's models (`Fast`, `Balanced` and `Reasoning`); none hides the picker.
    pub fn models(mut self, models: impl IntoIterator<Item = PromptModel>) -> Self {
        self.models = models.into_iter().collect();
        self
    }

    /// The picked model's id, kept by the parent (`model`).
    pub fn model(mut self, id: impl Into<SharedString>) -> Self {
        self.model = Some(id.into());
        self
    }

    /// Picks the model `id`, kept by the parent from now on.
    pub fn set_model(&mut self, id: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.model = Some(id.into());
        cx.notify();
    }

    /// The model picked at first (the first otherwise).
    pub fn default_model(mut self, id: impl Into<SharedString>) -> Self {
        self.inner_model = Some(id.into());
        self
    }

    /// Runs `handler` with the id of the model picked.
    pub fn on_model_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_model_change = Some(Rc::new(handler));
        self
    }

    /// The field's placeholder (`Message the assistant…`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.field.placeholder = placeholder.into();
        self
    }

    /// The longest message that sends (8000, in UTF-16 units as JavaScript counts them).
    pub fn max_length(mut self, max_length: usize) -> Self {
        self.field.max_length = max_length;
        self
    }

    /// The tallest the field grows before it scrolls (224px).
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.field.max_height = max_height.max(PAD_Y * 2. + 1.);
        self
    }

    /// Whether files can be attached (`true`).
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

    /// The files taken, as `<input accept>`: `image/*,.pdf`.
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    /// Whether the composer is off.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.field.disabled = disabled;
        self
    }

    /// Turns the composer off or on.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.field.disabled = disabled;
        cx.notify();
    }

    /// Whether the field takes the focus when it shows.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    /// Whether Enter sends and Shift+Enter breaks the line (`true`), or Enter breaks the line; ⌘Enter always sends.
    pub fn enter_to_send(mut self, enter: bool) -> Self {
        self.field.enter_to_send = enter;
        self
    }

    /// More buttons after the model picker, built each frame.
    pub fn actions(mut self, build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.actions = Some(Rc::new(build));
        self
    }

    /// The footer's line under the box, in place of the keys to send, built each frame.
    pub fn hint(mut self, build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.hint = Hint::Custom(Rc::new(build));
        self
    }

    /// Whether the footer shows a hint (`hint={false}` hides it).
    pub fn show_hint(mut self, show: bool) -> Self {
        if !show {
            self.hint = Hint::Hidden;
        } else if matches!(self.hint, Hint::Hidden) {
            self.hint = Hint::Keys;
        }
        self
    }

    /// `safeArea`: kept for the API, as GPUI windows have no safe area to pad.
    pub fn safe_area(mut self, safe_area: bool) -> Self {
        self.safe_area = safe_area;
        self
    }

    /// Focuses the text field.
    pub fn focus(&self, window: &mut Window, cx: &App) {
        self.input.read(cx).focus(window);
    }

    /// Empties the field and drops the attachments.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.clear(cx));
        self.drop_attachments();
        cx.notify();
    }

    /// Puts `value` in the field.
    pub fn set_value(&mut self, value: impl AsRef<str>, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.set_value(value, cx));
        cx.notify();
    }

    /// Attaches the files at `paths`, refusing those the limits do not take.
    pub fn attach(&mut self, paths: impl IntoIterator<Item = PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        self.add_files(paths.into_iter().collect(), window, cx);
    }

    fn key(&self, name: impl Into<SharedString>) -> ElementId {
        ElementId::NamedChild(Box::new(ElementId::from(("prompt-input", self.entity))), name.into())
    }

    fn focus_handle(&mut self, name: &str, cx: &mut Context<Self>) -> FocusHandle {
        self.focus
            .entry(name.to_owned())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    fn current_model(&self) -> Option<PromptModel> {
        let id = self.model.clone().or_else(|| self.inner_model.clone());
        id.and_then(|id| self.models.iter().find(|model| model.id == id).cloned())
            .or_else(|| self.models.first().cloned())
    }

    fn text(&self, cx: &App) -> String {
        self.input.read(cx).value().to_owned()
    }

    fn can_send(&self, cx: &App) -> bool {
        let text = self.text(cx);
        !self.field.disabled
            && (!text.trim().is_empty() || !self.attachments.is_empty())
            && js_len(&text) <= self.field.max_length
    }

    fn flash_error(&mut self, message: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) {
        self.error = Some(message.into());
        self.error_reset = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            this.update(cx, |this, cx| {
                this.error = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// `addFiles`: takes the files the limits allow, and tells about the first file refused.
    fn add_files(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        if !self.allow_attachments || self.field.disabled || paths.is_empty() {
            return;
        }
        // A chip that comes with the chips' row does not fade in by itself.
        let enters = !self.attachments.is_empty();
        let mut problems: Vec<String> = Vec::new();
        for path in paths {
            let name: SharedString = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
                .into();
            let metadata = std::fs::metadata(&path).ok();
            let size = metadata.as_ref().map_or(0, |metadata| metadata.len());
            let modified = metadata.and_then(|metadata| metadata.modified().ok());
            let mime = mime_of(&name).to_owned();
            if !matches_accept(&name, &mime, self.accept.as_ref().map(|accept| accept.as_ref())) {
                problems.push(format!("{name}: this file type isn't supported"));
            } else if size as f64 > self.max_file_size_mb * 1024. * 1024. {
                problems.push(format!("{name} is over {} MB", self.max_file_size_mb));
            } else if self
                .attachments
                .iter()
                .any(|attachment| attachment.name == name && attachment.size == size && attachment.modified == modified)
            {
                continue;
            } else if self.attachments.len() >= self.max_files {
                problems.push(format!("You can attach up to {} files", self.max_files));
            } else {
                self.next_id += 1;
                self.attachments.push(Attachment {
                    id: self.next_id,
                    path,
                    name,
                    size,
                    mime,
                    modified,
                    enters,
                });
            }
        }
        let mut unique: Vec<String> = Vec::new();
        for problem in problems {
            if !unique.contains(&problem) {
                unique.push(problem);
            }
        }
        if let Some(first) = unique.first() {
            let more = if unique.len() > 1 {
                format!(" (+{} more)", unique.len() - 1)
            } else {
                String::new()
            };
            self.flash_error(format!("{first}{more}"), window, cx);
        }
        cx.notify();
    }

    fn remove_attachment(&mut self, id: usize, cx: &mut Context<Self>) {
        if let Some(at) = self.attachments.iter().position(|attachment| attachment.id == id) {
            let attachment = self.attachments.remove(at);
            self.leaving.push(attachment);
        }
        cx.notify();
    }

    fn drop_attachments(&mut self) {
        let gone: Vec<Attachment> = self.attachments.drain(..).collect();
        self.leaving.extend(gone);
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
                this.update_in(cx, |this, window, cx| this.add_files(paths, window, cx))
                    .ok();
            }
        })
        .detach();
    }

    /// `submit`: sends the text and the files, and empties the box; if the send is refused, puts them back.
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.streaming || !self.can_send(cx) {
            return;
        }
        let text = self.text(cx);
        let payload = PromptSubmit {
            text: text.trim().to_owned(),
            files: self
                .attachments
                .iter()
                .map(|attachment| attachment.path.clone())
                .collect(),
            model: self.current_model(),
        };
        let snapshot = (text.clone(), self.attachments.clone());
        if !payload.text.is_empty() {
            self.history.retain(|old| *old != payload.text);
            self.history.insert(0, payload.text.clone());
            self.history.truncate(30);
        }
        self.history_index = None;
        self.input.update(cx, |input, cx| input.clear(cx));
        self.drop_attachments();
        self.error = None;
        cx.notify();
        let Some(handler) = self.on_send.clone() else {
            return;
        };
        let this = cx.entity().downgrade();
        window.defer(cx, move |window, cx| {
            if handler(&payload, window, cx) {
                return;
            }
            // Put everything back, so nothing the user typed is lost.
            this.update(cx, |this, cx| {
                if this.text(cx).is_empty() {
                    this.input.update(cx, |input, cx| input.set_value(&snapshot.0, cx));
                }
                if this.attachments.is_empty() {
                    let ids: Vec<usize> = snapshot.1.iter().map(|attachment| attachment.id).collect();
                    this.leaving.retain(|attachment| !ids.contains(&attachment.id));
                    this.attachments = snapshot.1.clone();
                }
                this.flash_error("Couldn't send. Your message is back in the box.", window, cx);
            })
            .ok();
        });
    }

    fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_stop.clone() {
            window.defer(cx, move |window, cx| handler(window, cx));
        }
    }

    fn on_input(&mut self, _: &Entity<TextInput>, event: &TextInputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            TextInputEvent::Change => {
                self.history_index = None;
                cx.notify();
            }
            TextInputEvent::Enter => self.submit(window, cx),
            TextInputEvent::Escape if self.streaming => self.stop(window, cx),
            // ↑ on the first line and ↓ on the last, which the field leaves to its owner: a `<textarea>` moves the
            // caret to the start and to the end.
            TextInputEvent::Up => self.input.update(cx, |input, cx| input.move_to_start(cx)),
            TextInputEvent::Down => self.input.update(cx, |input, cx| input.move_to_end(cx)),
            TextInputEvent::Focus | TextInputEvent::Blur => cx.notify(),
            _ => {}
        }
    }

    /// ↑ with the caret at the very start and ↓ with it at the very end go through the sent prompts (`onKeyDown`),
    /// before the field moves its caret. A recalled prompt puts the caret at its start going back, and at its end
    /// going forward, as EasyUI's `setSelectionRange(0, 0)` and a new `value` do.
    fn on_history_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input.read(cx);
        if !input.is_focused(window) || input.is_composing() || event.keystroke.modifiers.shift {
            return;
        }
        match event.keystroke.key.as_str() {
            "up" if !self.history.is_empty() && input.is_cursor_at_start() => {
                let text = self.text(cx);
                if self.history_index.is_none() {
                    self.draft = text.clone();
                }
                let next = self
                    .history_index
                    .map_or(0, |index| index + 1)
                    .min(self.history.len() - 1);
                if Some(next) != self.history_index || text != self.history[next] {
                    self.history_index = Some(next);
                    let recalled = self.history[next].clone();
                    self.input.update(cx, |input, cx| {
                        input.set_value(recalled, cx);
                        input.move_to_start(cx);
                    });
                    cx.notify();
                    cx.stop_propagation();
                }
            }
            "down" if self.history_index.is_some() && input.is_cursor_at_end() => {
                let index = self.history_index.unwrap_or_default();
                let (next, text) = match index.checked_sub(1) {
                    Some(next) => (Some(next), self.history[next].clone()),
                    None => (None, self.draft.clone()),
                };
                self.history_index = next;
                self.input.update(cx, |input, cx| input.set_value(text, cx));
                cx.notify();
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    /// The text field is made again when a setting it takes only when made has changed.
    fn sync_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.built == self.field {
            return;
        }
        let value = self.text(cx);
        let focused = self.input.read(cx).is_focused(window);
        let (input, subscription) = Self::make_input(&self.field, &value, window, cx);
        self.input = input;
        self.input_subscription = subscription;
        self.built = self.field.clone();
        if focused {
            let input = self.input.clone();
            window.on_next_frame(move |window, cx| input.read(cx).focus(window));
        }
    }

    /// The glow's opacity now: `[0.35, 0.7, 0.35]` over 2.4s, again and again, while streaming; then 0.3s to 0.
    fn glow(&mut self, window: &mut Window) -> f32 {
        let now = Instant::now();
        let breathing = |since: Instant| {
            let t = (now.duration_since(since).as_secs_f32() / 2.4).fract();
            motion::keyframes(&[0.35, 0.7, 0.35], t, Easing::EASE_IN_OUT)
        };
        self.glow = match (self.glow, self.streaming) {
            (Glow::Breathing(since), true) => Glow::Breathing(since),
            (_, true) => Glow::Breathing(now),
            (Glow::Breathing(since), false) => Glow::Fading {
                from: breathing(since),
                since: now,
            },
            (glow, false) => glow,
        };
        match self.glow {
            Glow::Off => 0.,
            Glow::Breathing(since) => {
                window.request_animation_frame();
                breathing(since)
            }
            Glow::Fading { from, since } => {
                let t = now.duration_since(since).as_secs_f32() / 0.3;
                if t >= 1. {
                    self.glow = Glow::Off;
                    return 0.;
                }
                window.request_animation_frame();
                motion::lerp(from, 0., Easing::EASE_IN_OUT.apply(t))
            }
        }
    }

    /// Opens the model list; `by_key` when a key opened it, which makes the list match `:focus-visible`.
    fn picker_show(&mut self, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self.current_model().map(|model| model.id);
        self.picker_active = self
            .models
            .iter()
            .position(|model| Some(&model.id) == selected.as_ref())
            .unwrap_or(0);
        self.picker_open = true;
        // EasyUI's list comes anew each time it opens, scrolled to its top.
        self.picker_scroll.set_offset(gpui::point(px(0.), px(0.)));
        let list = self.focus_handle("picker-list", cx);
        window.on_next_frame(move |window, cx| {
            if by_key {
                focus::focus_from_key(&list, window, cx);
            } else {
                list.focus(window);
            }
        });
        cx.notify();
    }

    /// Closes the model list, and with `refocus` focuses its button, as matching `:focus-visible` when `by_key`.
    fn picker_hide(&mut self, refocus: bool, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.picker_open = false;
        if refocus {
            let button = self.focus_handle("picker", cx);
            if by_key {
                focus::focus_from_key(&button, window, cx);
            } else {
                button.focus(window);
            }
        }
        cx.notify();
    }

    fn picker_choose(&mut self, index: usize, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(model) = self.models.get(index).cloned() else {
            return;
        };
        self.inner_model = Some(model.id.clone());
        if let Some(handler) = self.on_model_change.clone() {
            window.defer(cx, move |window, cx| handler(&model.id, window, cx));
        }
        self.picker_hide(true, by_key, window, cx);
    }

    /// The picker's list keys (`onListKey`).
    fn on_picker_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.models.len();
        if count == 0 {
            return;
        }
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "down" => self.picker_active = (self.picker_active + 1) % count,
            "up" => self.picker_active = (self.picker_active + count - 1) % count,
            "home" => self.picker_active = 0,
            "end" => self.picker_active = count - 1,
            "enter" | "space" => self.picker_choose(self.picker_active, true, window, cx),
            "escape" => self.picker_hide(true, true, window, cx),
            // The window's root moves the focus on.
            "tab" => {
                self.picker_hide(false, false, window, cx);
                return;
            }
            _ => {
                let typed = keystroke.key_char.as_deref().filter(|typed| typed.chars().count() == 1);
                if let Some(typed) = typed.filter(|_| !keystroke.modifiers.platform && !keystroke.modifiers.control) {
                    self.picker_typed.push_str(&typed.to_lowercase());
                    self.picker_typed_reset = Some(cx.spawn_in(window, async move |this, cx| {
                        cx.background_executor().timer(Duration::from_millis(600)).await;
                        this.update(cx, |this, _| this.picker_typed.clear()).ok();
                    }));
                    if let Some(hit) = self
                        .models
                        .iter()
                        .position(|model| model.name.to_lowercase().starts_with(&self.picker_typed))
                    {
                        self.picker_active = hit;
                    }
                    cx.notify();
                }
                return;
            }
        }
        cx.notify();
        cx.stop_propagation();
    }

    /// The handlers of a `softBtn`: hover, and `press` (given whether a key pressed it) on a click. [`accepts_click`]
    /// keeps the Enter that picks a model, which comes up on the model button, from opening the list again.
    fn soft_button<E: InteractiveElement + StatefulInteractiveElement + Styled>(
        &mut self,
        element: E,
        name: &str,
        handle: &FocusHandle,
        press: impl Fn(&mut Self, bool, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> E {
        let hover_name = name.to_owned();
        let click_handle = handle.clone();
        element
            .track_focus(handle)
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered {
                    this.hovered = Some(hover_name.clone());
                } else if this.hovered.as_deref() == Some(hover_name.as_str()) {
                    this.hovered = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if accepts_click(&click_handle, event, cx) {
                    press(this, event.is_keyboard(), window, cx);
                }
            }))
    }
}

/// `light` in the light palette, `dark` in the dark one.
fn tone(dark: bool, light: impl Into<Hsla>, dark_color: impl Into<Hsla>) -> Hsla {
    if dark { dark_color.into() } else { light.into() }
}

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// `focusRing`'s ring and the page's `:focus-visible` outline around a focused button.
fn focus_rings(radius: Pixels, dark: bool, indicator: Hsla) -> [gpui::Div; 2] {
    [
        outline(
            radius,
            2.,
            0.,
            tone(dark, hex(NEUTRAL_400).opacity(0.7), gpui::white().opacity(0.4)),
        ),
        focus_visible(radius, indicator),
    ]
}

/// `Kbd`.
fn kbd(text: &'static str, dark: bool) -> impl IntoElement {
    div()
        .h(px(18.))
        .min_w(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .bg(tone(dark, gpui::black().opacity(0.06), gpui::white().opacity(0.08)))
        .px_1()
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tone(dark, rgb(NEUTRAL_600), rgb(NEUTRAL_300)))
        .child(text)
}

impl PromptInput {
    /// The `softBtn` colors of `name`: `text-neutral-500`, and on hover a ground and a darker text, over 150ms.
    fn soft_colors(&self, name: &str, window: &mut Window, cx: &mut Context<Self>) -> (Hsla, Hsla) {
        let dark = cx.theme().is_dark();
        let hovered = self.hovered.as_deref() == Some(name);
        let t = motion::animate(
            window,
            cx,
            self.key(format!("soft-{name}")),
            if hovered { 1. } else { 0. },
            Tween::TAILWIND,
        );
        let ground = tone(dark, gpui::black().opacity(0.05), gpui::white().opacity(0.07));
        (
            ground.opacity(t),
            motion::mix_css(hex(NEUTRAL_500), tone(dark, rgb(NEUTRAL_900), rgb(NEUTRAL_100)), t),
        )
    }

    /// The chips of the attached files, unfolding as a row (`spring` 0.35s, no bounce).
    fn chips(&mut self, wide: bool, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let row = motion::presence(
            window,
            cx,
            self.key("chips"),
            !self.attachments.is_empty(),
            Spring::from_duration(0.35, 0.),
        );
        let Some(row) = row else {
            self.leaving.clear();
            return None;
        };
        let mut shown: Vec<(Attachment, bool)> = self.attachments.iter().cloned().map(|chip| (chip, true)).collect();
        shown.extend(self.leaving.iter().cloned().map(|chip| (chip, false)));
        shown.sort_by_key(|(chip, _)| chip.id);
        let row_open = !self.attachments.is_empty();
        let mut gone = Vec::new();
        let mut chips: Vec<AnyElement> = Vec::new();
        for (chip, present) in shown {
            let opacity = if present {
                motion::animate_from(
                    window,
                    cx,
                    self.key(format!("chip-{}", chip.id)),
                    if chip.enters { 0. } else { 1. },
                    1.,
                    Spring::from_duration(0.3, 0.1),
                )
            } else {
                motion::animate(
                    window,
                    cx,
                    self.key(format!("chip-{}", chip.id)),
                    0.,
                    Tween::new(0.14, Easing::EASE_IN_OUT),
                )
            };
            // A chip that has left stays while the whole row folds, so the row keeps its height.
            if !present && opacity <= 0. && row_open {
                gone.push(chip.id);
                continue;
            }
            chips.push(self.chip(&chip, opacity, wide, window, cx));
        }
        self.leaving.retain(|chip| !gone.contains(&chip.id));
        let content = div().flex().flex_wrap().gap_2().px_1().pb_1().children(chips);
        Some(
            auto_height(window, cx, self.key("chips-height"), row, content)
                .opacity(row.clamp(0., 1.))
                .into_any_element(),
        )
    }

    fn chip(
        &mut self,
        chip: &Attachment,
        opacity: f32,
        wide: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let kind = kind_of(&chip.name, &chip.mime);
        let thumb = div()
            .size_9()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(theme.rounded_lg())
            .bg(tone(dark, gpui::white(), gpui::white().opacity(0.07)))
            .map(|thumb| {
                if kind == Kind::Image {
                    thumb.child(img(chip.path.as_path()).size_full().object_fit(ObjectFit::Cover))
                } else {
                    let icon = match kind {
                        Kind::Pdf => PDF,
                        Kind::Code => CODE,
                        Kind::Data => TABLE,
                        Kind::Archive => ARCHIVE,
                        Kind::Image | Kind::File => FILE,
                    };
                    thumb.child(PathIcon::stroked(icon, 1.8, px(18.), hex(NEUTRAL_500)))
                }
            });
        let name = format!("remove-{}", chip.id);
        let handle = self.focus_handle(&name, cx);
        let (ground, ink) = self.soft_colors(&name, window, cx);
        let id = chip.id;
        let remove = div()
            .id(self.key(name.clone()))
            .relative()
            .size(px(if wide { 32. } else { 36. }))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme.rounded_lg())
            .bg(ground)
            .cursor_pointer()
            .child(Icon::new(IconName::X).size(px(14.)).stroke_width(2.).color(ink))
            .when(is_focus_visible(&handle, window, cx), |button| {
                button.children(focus_rings(theme.rounded_lg(), dark, theme.indicator_active))
            });
        let remove = self.soft_button(
            remove,
            &name,
            &handle,
            move |this, _, _, cx| this.remove_attachment(id, cx),
            cx,
        );
        div()
            .relative()
            .flex()
            .h_12()
            .max_w_full()
            .items_center()
            .gap_2p5()
            .rounded(theme.rounded_xl())
            .bg(tone(dark, gpui::black().opacity(0.04), gpui::white().opacity(0.05)))
            .py_1p5()
            .pl_1p5()
            .pr_1()
            .opacity(opacity.clamp(0., 1.))
            .child(thumb)
            .child(
                div()
                    .min_w_0()
                    .pr_1()
                    .line_height(relative(1.25))
                    .child(
                        div()
                            .max_w(px(if wide { 208. } else { 168. }))
                            .truncate()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(tone(dark, rgb(NEUTRAL_800), rgb(NEUTRAL_200)))
                            .child(TruncatedText::new(chip.name.clone())),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(hex(NEUTRAL_500))
                            .child(format_bytes(chip.size)),
                    ),
            )
            .child(remove)
            // `ring-1`.
            .child(outline(
                theme.rounded_xl(),
                1.,
                0.,
                tone(dark, gpui::black().opacity(0.05), gpui::white().opacity(0.06)),
            ))
            .into_any_element()
    }

    /// The model picker's button, and its list while it is open (the toolbar's `ModelPicker`).
    fn picker(&mut self, wide: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let disabled = self.field.disabled;
        let current = self.current_model();
        let handle = self.focus_handle("picker", cx);
        let (ground, ink) = self.soft_colors("picker", window, cx);
        let turn = motion::animate(
            window,
            cx,
            self.key("picker-chevron"),
            if self.picker_open { std::f32::consts::PI } else { 0. },
            Tween::tailwind(0.2),
        );
        let this = cx.entity().downgrade();
        let measure = canvas(
            move |bounds, _, cx| {
                this.update(cx, |this, _| this.picker_bounds = bounds).ok();
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let button = div()
            .id(self.key("picker-button"))
            .relative()
            .flex()
            .h(px(if wide { 36. } else { 40. }))
            .items_center()
            .gap_1p5()
            .rounded(theme.rounded_xl())
            .pl_3()
            .pr_2()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .bg(ground)
            .text_color(ink)
            .child(measure)
            .child(
                div()
                    .max_w(px(152.))
                    .truncate()
                    .child(TruncatedText::new(current.map(|model| model.name).unwrap_or_default())),
            )
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(14.))
                    .stroke_width(2.)
                    .color(ink)
                    .rotate(gpui::radians(turn)),
            )
            .when(is_focus_visible(&handle, window, cx), |button| {
                button.children(focus_rings(theme.rounded_xl(), dark, theme.indicator_active))
            });
        let button = if disabled {
            button.opacity(0.4).into_any_element()
        } else {
            let button = button
                .cursor_pointer()
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "down" | "up") && !event.keystroke.modifiers.modified() {
                        this.picker_show(true, window, cx);
                        cx.stop_propagation();
                    }
                }));
            self.soft_button(
                button,
                "picker",
                &handle,
                |this, by_key, window, cx| {
                    if this.picker_open {
                        this.picker_hide(false, false, window, cx);
                    } else {
                        this.picker_show(by_key, window, cx);
                    }
                },
                cx,
            )
            .into_any_element()
        };
        let list = self.picker_list(window, cx);
        div().relative().child(button).children(list).into_any_element()
    }

    /// The picker's list, below the button or above it when there is more room there (`place`).
    fn picker_list(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let progress = motion::animate_from(
            window,
            cx,
            self.key("picker-list"),
            0.,
            if self.picker_open { 1. } else { 0. },
            if self.picker_open {
                Tween::new(0.16, EASE_OUT)
            } else {
                Tween::new(0.12, Easing::EASE_IN_OUT)
            },
        );
        if !self.picker_open && progress <= 0. {
            return None;
        }
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let viewport = window.viewport_size();
        let (vw, vh) = (f32::from(viewport.width), f32::from(viewport.height));
        let button = self.picker_bounds;
        let margin = 8.;
        let width = 320f32.min(vw - margin * 2.);
        let left = f32::from(button.left())
            .max(margin)
            .min((vw - width - margin).max(margin));
        let below = vh - f32::from(button.bottom()) - margin * 2.;
        let above = f32::from(button.top()) - margin * 2.;
        let up = !(below >= 300. || below > above);
        let max_h = 120f32.max(360f32.min(if up { above } else { below }));
        // The exit only fades: `exit` names no `y`.
        let y = if self.picker_open {
            (1. - progress) * if up { 6. } else { -6. }
        } else {
            0.
        };

        let selected = self.current_model().map(|model| model.id);
        let rows: Vec<AnyElement> = self
            .models
            .clone()
            .into_iter()
            .enumerate()
            .map(|(index, model)| {
                let on = Some(&model.id) == selected.as_ref();
                let active = index == self.picker_active;
                let lit = motion::animate(
                    window,
                    cx,
                    self.key(format!("picker-row-{index}")),
                    if active { 1. } else { 0. },
                    Tween::tailwind(0.1),
                );
                let ground = tone(dark, gpui::black().opacity(0.05), gpui::white().opacity(0.07));
                div()
                    .id(self.key(format!("picker-option-{index}")))
                    .flex()
                    .min_h(px(48.))
                    .cursor_pointer()
                    .items_center()
                    .gap_3()
                    .rounded(theme.rounded_xl())
                    .px_3()
                    .py_2()
                    .bg(ground.opacity(lit))
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if *hovered {
                            this.picker_active = index;
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(cx.listener(move |this, _, window, cx| this.picker_choose(index, false, window, cx)))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(tone(dark, rgb(NEUTRAL_900), rgb(NEUTRAL_100)))
                                            .child(TruncatedText::new(model.name.clone())),
                                    )
                                    .children(model.badge.clone().map(|badge| {
                                        div()
                                            .rounded_full()
                                            .bg(tone(dark, gpui::black().opacity(0.06), gpui::white().opacity(0.08)))
                                            .px_1p5()
                                            .py(px(1.))
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(hex(NEUTRAL_500))
                                            .child(badge)
                                    })),
                            )
                            .children(model.description.clone().map(|description| {
                                div()
                                    .mt_0p5()
                                    .text_size(px(12.))
                                    .line_height(relative(1.375))
                                    .text_color(hex(NEUTRAL_500))
                                    .child(description)
                            })),
                    )
                    .when(on, |row| {
                        row.child(PathIcon::stroked(
                            CHECK,
                            2.2,
                            px(16.),
                            tone(dark, rgb(NEUTRAL_900), rgb(NEUTRAL_100)),
                        ))
                    })
                    .into_any_element()
            })
            .collect();

        let list_handle = self.focus_handle("picker-list", cx);
        let ring = is_focus_visible(&list_handle, window, cx);
        let bar_id = self.key("picker-scrollbar");
        let bar_shown = Scrollbar::shown(&self.picker_scroll, true);
        let wrap = self.picker_bounds;
        let list = div()
            .absolute()
            .left(px(left))
            .map(|list| {
                if up {
                    list.bottom(px(vh - f32::from(button.top()) + margin - y))
                } else {
                    list.top(px(f32::from(button.bottom()) + margin + y))
                }
            })
            .w(px(width))
            .max_h(px(max_h))
            .flex()
            .flex_col()
            .opacity(progress.clamp(0., 1.))
            .line_height(relative(1.5))
            .occlude()
            .on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if !wrap.contains(&event.position) && this.picker_open {
                    this.picker_open = false;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .id(self.key("picker-listbox"))
                    .track_focus(&list_handle.clone().tab_stop(false))
                    .min_h_0()
                    .flex_shrink()
                    .overflow_y_scroll()
                    .track_scroll(&self.picker_scroll)
                    .rounded(theme.rounded_2xl())
                    .bg(tone(dark, gpui::white(), hex(0x161617)))
                    .p_1p5()
                    // Chrome takes the scrollbar's width from the list's content.
                    .when(bar_shown, |list| list.pr(px(6. + scrollbar::WIDTH)))
                    .shadow(vec![
                        shadow(0., 20., 25., -5., gpui::black().opacity(0.1)),
                        shadow(0., 8., 10., -6., gpui::black().opacity(0.1)),
                    ])
                    .on_key_down(cx.listener(Self::on_picker_key))
                    .children(rows),
            )
            // The list's own `rounded-2xl` cuts its bar at both ends.
            .when(bar_shown, |list| {
                list.child(
                    Scrollbar::new(bar_id.clone(), &self.picker_scroll, true)
                        .corner(theme.rounded_2xl())
                        .end_corner(theme.rounded_2xl()),
                )
            })
            .child(scrollbar::watch_overflow(
                bar_id,
                &self.picker_scroll,
                true,
                bar_shown,
                window,
                cx,
            ))
            // `ring-1`: outside the box, which the scrolling list would cut.
            .child(outline(
                theme.rounded_2xl(),
                1.,
                0.,
                tone(dark, gpui::black().opacity(0.08), gpui::white().opacity(0.1)),
            ))
            // The page's `:focus-visible` outline: `outline-none` leaves it on an element with a `tabindex`.
            .when(ring, |list| {
                list.child(focus_visible(theme.rounded_2xl(), theme.indicator_active))
            });
        Some(overlay(window, list).into_any_element())
    }

    /// The send button, which turns into a stop button inside a turning arc while a reply streams.
    fn send_button(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let streaming = self.streaming;
        let ready = streaming || self.can_send(cx);
        let target = if streaming { 1. } else { 0. };
        let ring = motion::animate(
            window,
            cx,
            self.key("send-ring"),
            target,
            Tween::new(0.2, Easing::EASE_IN_OUT),
        );
        let radius = motion::animate(
            window,
            cx,
            self.key("send-radius"),
            if streaming { 14. } else { 20. },
            Spring::from_duration(0.35, 0.25),
        );
        let arrow = motion::animate(
            window,
            cx,
            self.key("send-arrow"),
            target,
            Spring::from_duration(0.35, 0.2),
        );
        let square = motion::animate(
            window,
            cx,
            self.key("send-square"),
            target,
            Spring::from_duration(0.35, 0.3),
        );
        let tint = motion::animate(
            window,
            cx,
            self.key("send-tint"),
            if ready { 1. } else { 0. },
            Tween::tailwind(0.2),
        );
        let (ready_ground, ready_ink) = if dark {
            (gpui::white(), hex(NEUTRAL_900))
        } else {
            (hex(NEUTRAL_900), gpui::white())
        };
        let (rest_ground, rest_ink) = if dark {
            (gpui::white().opacity(0.08), hex(NEUTRAL_500))
        } else {
            (gpui::black().opacity(0.06), hex(NEUTRAL_400))
        };
        let ink = motion::mix_css(rest_ink, ready_ink, tint);

        // The arc: `strokeDasharray="34 98"` on a circle of radius 21, turning once each 1.1s while streaming.
        let started = window.use_keyed_state(self.key("send-spin"), cx, |_, _| Instant::now());
        let turn = if streaming {
            window.request_animation_frame();
            (started.read(cx).elapsed().as_secs_f32() / 1.1).fract() * std::f32::consts::TAU
        } else {
            started.update(cx, |started, _| *started = Instant::now());
            0.
        };
        let ring_color = hex(NEUTRAL_400).opacity(ring.clamp(0., 1.));
        let ring_scale = motion::lerp(0.85, 1., ring);
        let arc = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                if ring_color.a <= 0. {
                    return;
                }
                let center = bounds.center();
                let radius = px(21. * ring_scale);
                let width = 2. * ring_scale;
                let points = arc_points(center, radius, turn, 34. / 21.);
                let mut builder = PathBuilder::stroke(px(width));
                builder.add_polygon(&points, false);
                if let Ok(path) = builder.build() {
                    window.paint_path(path, ring_color);
                }
                for end in [points.first(), points.last()].into_iter().flatten() {
                    round_dot(window, *end, width, ring_color);
                }
            },
        )
        .absolute()
        .top(px(-3.))
        .left(px(-3.))
        .size(px(46.));

        let arrow_scale = motion::lerp(1., 0.4, arrow);
        let square_scale = motion::lerp(0.3, 1., square);
        let handle = self.focus_handle("send", cx);
        let ground = motion::mix_css(rest_ground, ready_ground, tint);
        let button = div()
            .id(self.key("send-button"))
            .relative()
            .size_10()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(px(radius))
            .bg(ground)
            .map(|button| {
                if ready {
                    button.cursor_pointer()
                } else {
                    button.cursor_not_allowed()
                }
            })
            .child(
                div()
                    .absolute()
                    .top(px(20. - 9. * arrow_scale + 8. * arrow))
                    .left(px(20. - 9. * arrow_scale))
                    .opacity((1. - arrow).clamp(0., 1.))
                    .child(PathIcon::stroked(UP, 2.2, px(18. * arrow_scale.max(0.01)), ink)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(20. - 6. * square_scale))
                    .left(px(20. - 6. * square_scale))
                    .size(px(12. * square_scale.max(0.)))
                    .rounded(px(3. * square_scale.max(0.)))
                    .bg(ink)
                    .opacity(square.clamp(0., 1.)),
            )
            .when(is_focus_visible(&handle, window, cx), |button| {
                button.children(focus_rings(px(radius), dark, theme.indicator_active))
            });
        let button = if ready {
            self.soft_button(
                button,
                "send",
                &handle,
                |this, _, window, cx| {
                    if this.streaming {
                        this.stop(window, cx);
                    } else {
                        this.submit(window, cx);
                    }
                },
                cx,
            )
            .into_any_element()
        } else {
            button.into_any_element()
        };
        div()
            .relative()
            .size_10()
            .flex_none()
            .child(arc)
            .child(button)
            .into_any_element()
    }
}

impl Render for PromptInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_field(window, cx);
        if self.auto_focus && !self.focused_once {
            self.focused_once = true;
            let input = self.input.clone();
            window.on_next_frame(move |window, cx| input.read(cx).focus(window));
        }
        if self.dragging && !cx.has_active_drag() {
            self.dragging = false;
        }
        let theme = cx.theme().clone();
        let dark = theme.is_dark();
        let wide = window.viewport_size().width >= BREAKPOINT_SM;
        let disabled = self.field.disabled;
        let text = self.text(cx);
        let length = js_len(&text);

        self.input.update(cx, |input, _| {
            input.set_placeholder_color(tone(dark, rgb(NEUTRAL_400), rgb(NEUTRAL_500)));
        });

        let glow = self.glow(window);
        let glow = div()
            .absolute()
            .top(px(-4.))
            .left(px(-4.))
            .right(px(-4.))
            .bottom(px(-4.))
            .rounded(px(28.))
            .opacity(glow)
            // `conic-gradient(from 180deg, #6d7cff55, #34d1bf55, #ffb44c44, #ff6b8b44)` under `blur-xl`: the bottom
            // blue, the left teal, the top amber, the right pink.
            .shadow(vec![
                gaussian_shadow(0., 10., 24., -2., Hsla::from(rgb(0x6d7cff)).opacity(0x55 as f32 / 255.)),
                gaussian_shadow(
                    -10.,
                    0.,
                    24.,
                    -2.,
                    Hsla::from(rgb(0x34d1bf)).opacity(0x55 as f32 / 255.),
                ),
                gaussian_shadow(
                    0.,
                    -10.,
                    24.,
                    -2.,
                    Hsla::from(rgb(0xffb44c)).opacity(0x44 as f32 / 255.),
                ),
                gaussian_shadow(10., 0., 24., -2., Hsla::from(rgb(0xff6b8b)).opacity(0x44 as f32 / 255.)),
            ]);

        let chips = self.chips(wide, window, cx);

        // The field glides to the height of its text (`spring` 0.34s, no bounce), from the first height it had.
        let field_height = match self.measured {
            Some(measured) => {
                let target = f32::from(measured).min(self.field.max_height);
                px(motion::animate(
                    window,
                    cx,
                    self.key("height"),
                    target,
                    Spring::from_duration(0.34, 0.),
                ))
            }
            None => px(40.),
        };
        let this = cx.entity().downgrade();
        let measure = canvas(
            move |bounds, window, cx| {
                this.update(cx, |this, _| {
                    if this.measured != Some(bounds.size.height) {
                        this.measured = Some(bounds.size.height);
                        window.request_animation_frame();
                    }
                })
                .ok();
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let input = self.input.clone();
        let field = div()
            .relative()
            .overflow_hidden()
            .h(field_height)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| input.read(cx).focus(window))
            // The field moves its caret on ↑ and ↓ before it tells its owner: the history sees the keys first.
            .capture_key_down(cx.listener(Self::on_history_key))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .px_3()
                    .py_2()
                    .text_size(px(if wide { 15. } else { 16. }))
                    .line_height(px(24.))
                    .text_color(tone(dark, rgb(NEUTRAL_900), rgb(NEUTRAL_100)))
                    .child(measure)
                    .child(self.input.clone()),
            );

        let attach = self.allow_attachments.then(|| {
            let off = disabled || self.attachments.len() >= self.max_files;
            let handle = self.focus_handle("attach", cx);
            let (ground, ink) = self.soft_colors("attach", window, cx);
            let button = div()
                .id(self.key("attach"))
                .relative()
                .size(px(if wide { 36. } else { 40. }))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme.rounded_xl())
                .bg(ground)
                .child(PathIcon::stroked(CLIP, 1.8, px(18.), ink))
                .when(is_focus_visible(&handle, window, cx), |button| {
                    button.children(focus_rings(theme.rounded_xl(), dark, theme.indicator_active))
                });
            if off {
                button.opacity(0.4).into_any_element()
            } else {
                self.soft_button(
                    button.cursor_pointer(),
                    "attach",
                    &handle,
                    |this, _, window, cx| this.pick_files(window, cx),
                    cx,
                )
                .into_any_element()
            }
        });
        let picker = (!self.models.is_empty()).then(|| self.picker(wide, window, cx));
        let actions = self.actions.clone().map(|build| build(window, cx));

        let near_limit = length as f32 > self.field.max_length as f32 * 0.85;
        let counter = near_limit.then(|| {
            let over = length > self.field.max_length;
            div()
                .text_size(px(11.5))
                .text_color(if over { hex(ROSE_500) } else { hex(NEUTRAL_500) })
                .child(format!("{length}/{}", self.field.max_length))
        });
        let send = self.send_button(window, cx);
        let toolbar = div()
            .mt_1()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_0p5()
                    .children(attach)
                    .children(picker)
                    .children(actions),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .children(counter)
                    .child(send),
            );

        let drop = motion::presence(
            window,
            cx,
            self.key("drop"),
            self.dragging,
            Tween::new(0.12, Easing::EASE_IN_OUT),
        )
        .map(|shown| {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(24.))
                .bg(tone(dark, gpui::white().opacity(0.85), gpui::black().opacity(0.75)))
                .opacity(shown.clamp(0., 1.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tone(dark, rgb(NEUTRAL_700), rgb(NEUTRAL_200)))
                        .child(PathIcon::stroked(
                            CLIP,
                            1.8,
                            px(18.),
                            tone(dark, rgb(NEUTRAL_700), rgb(NEUTRAL_200)),
                        ))
                        .child("Drop files to attach"),
                )
                .child(outline(
                    px(24.),
                    2.,
                    0.,
                    tone(dark, rgb(NEUTRAL_400), gpui::white().opacity(0.4)),
                ))
        });

        let card = div()
            .id(self.key("card"))
            .relative()
            .rounded(px(24.))
            .bg(tone(dark, gpui::white(), hex(0x0f0f10)))
            .p_2()
            // The inline `boxShadow` takes the place of the `ring-1` and of the `focus-within` ring.
            .shadow(vec![
                shadow(0., 1., 2., 0., gpui::black().opacity(0.04)),
                shadow(0., 18., 40., -24., gpui::black().opacity(0.25)),
            ])
            .when(disabled, |card| card.opacity(0.6))
            .when(self.allow_attachments, |card| {
                card.on_drag_move::<ExternalPaths>(cx.listener(
                    |this, event: &gpui::DragMoveEvent<ExternalPaths>, _, cx| {
                        let inside = event.bounds.contains(&event.event.position);
                        if this.dragging != inside {
                            this.dragging = inside;
                            cx.notify();
                        }
                    },
                ))
                .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                    this.dragging = false;
                    this.add_files(paths.paths().to_vec(), window, cx);
                }))
            })
            .children(chips)
            .child(field)
            .child(toolbar)
            .children(drop);

        let hint = match (&self.hint, &self.error) {
            (_, Some(_)) | (Hint::Hidden, _) => None,
            (Hint::Custom(build), None) => Some(build(window, cx)),
            (Hint::Keys, None) => {
                let line = if self.field.enter_to_send {
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(kbd("\u{21b5}", dark))
                        .child("to send \u{b7}")
                        .child(kbd("\u{21e7}", dark))
                        .child(kbd("\u{21b5}", dark))
                        .child("new line")
                } else {
                    let modifier = if cfg!(target_os = "macos") { "\u{2318}" } else { "Ctrl" };
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(kbd(modifier, dark))
                        .child(kbd("\u{21b5}", dark))
                        .child("to send")
                };
                Some(line.into_any_element())
            }
        };
        let footer = div()
            .flex()
            .min_h_6()
            .items_center()
            .justify_between()
            .gap_3()
            .px_3()
            .pt_2()
            .text_size(px(12.))
            .text_color(hex(NEUTRAL_500))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(self.error.is_some(), |error| error.text_color(hex(ROSE_500)))
                    .children(self.error.clone().map(TruncatedText::new)),
            )
            .when(wide, |footer| {
                footer.children(hint.map(|hint| div().flex_none().child(hint)))
            });

        div()
            .relative()
            .w_full()
            .line_height(relative(1.5))
            .child(glow)
            .child(card)
            .child(footer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The sizes on the chips round as JavaScript's `toFixed` does, which Rust's formatting does not on a tie.
    #[test]
    fn bytes_format_as_easyui_formats_them() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1280), "1.3 KB");
        assert_eq!(format_bytes(20 * 1024), "20 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024 / 2), "1.5 MB");
    }

    // `accept` takes extensions, whole types and `type/*`.
    #[test]
    fn accept_rules_match_names_and_types() {
        assert!(matches_accept("a.PDF", "application/pdf", Some(".pdf")));
        assert!(matches_accept("a.png", "image/png", Some("image/*, .pdf")));
        assert!(!matches_accept("a.zip", "application/zip", Some("image/*,.pdf")));
        assert!(matches_accept("a.zip", "", Some(" , ")));
        assert!(matches_accept("a.json", "application/json", Some("application/json")));
        assert_eq!(kind_of("data.CSV", "text/csv"), Kind::Data);
        assert_eq!(kind_of("notes", "text/plain"), Kind::Code);
    }
}
