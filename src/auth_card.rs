//! What [`Login`](crate::login::Login) and [`SignUp`](crate::sign_up::SignUp) share, as EasyUI's `Login.tsx` and
//! `SignUp.tsx` repeat it: the card with its glow, the header, the error banner, the social buttons and the divider
//! below them, the submit button, the link under the form, and the checks of the fields.

use std::f32::consts::TAU;
use std::rc::Rc;
use std::sync::LazyLock;

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Stateful,
    Styled, Window, black, canvas, div, prelude::*, px, relative, rgb,
};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::focus::{focus_ring, is_focus_visible};
use crate::icon::{Icon, IconName};
use crate::layout::auto_height;
use crate::motion::Tween;
use crate::motion::{self, Spring};
use crate::overlay::child_id;
use crate::pressable::{self};
use crate::tailwind::TailwindShadow;
use crate::tailwind::TailwindText;
use crate::tailwind::{BREAKPOINT_SM, ROSE_400, ROSE_500, WHITE};
use crate::theme::{ActiveTheme, Theme, gaussian_shadow, shadow};
use crate::vector::{self, Affine, P, Paint};

/// A provider of the social buttons, which the card's callback gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SocialProvider {
    /// `'github'`
    Github,
    /// `'google'`
    Google,
    /// `'apple'`: in [`Login`](crate::login::Login)'s type, with no button of its own (as in EasyUI).
    Apple,
}

pub(crate) type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
pub(crate) type SocialHandler = Rc<dyn Fn(&SocialProvider, &mut Window, &mut App) + 'static>;
pub(crate) type ElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

/// The `logo` prop: EasyUI's default badge, none (`null`), or the app's own.
#[derive(Clone)]
pub(crate) enum Logo {
    Default,
    None,
    Custom(ElementBuilder),
}

impl Logo {
    pub(crate) fn build(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        match self {
            Logo::Default => Some(default_logo(cx.theme())),
            Logo::None => None,
            Logo::Custom(build) => Some(build(window, cx)),
        }
    }
}

/// Whether the window is at Tailwind's `sm:` (640px and wider).
pub(crate) fn is_sm(window: &Window) -> bool {
    window.viewport_size().width >= BREAKPOINT_SM
}

/// `w-full max-w-md mx-auto rounded-2xl border border-border bg-surface p-6 sm:p-8
/// shadow-[0_20px_50px_rgba(0,0,0,0.6)] relative overflow-hidden`, with its glow behind the rest.
pub(crate) fn card(sm: bool, theme: &Theme) -> Div {
    div()
        .relative()
        .overflow_hidden()
        .w_full()
        .max_w(px(448.))
        .mx_auto()
        .rounded(theme.rounded_2xl())
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .p(if sm { px(32.) } else { px(24.) })
        .shadow(vec![shadow(0., 20., 50., 0., black().opacity(0.6))])
        .child(glow())
}

/// `absolute top-0 left-1/2 -translate-x-1/2 w-3/4 h-24 bg-gradient-to-b from-white/5 to-transparent blur-2xl`.
///
/// GPUI cannot blur, so the gradient is three blurred boxes of white, a third of its height apart, from the top: where
/// they overlap the white adds up, so it fades downwards as the gradient does.
fn glow() -> impl IntoElement {
    let white: Hsla = rgb(WHITE).into();
    div()
        .absolute()
        .top_0()
        .left(relative(0.125))
        .w(relative(0.75))
        .h(px(96.))
        .children([1., 2., 3.].map(|third: f32| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(32. * third))
                .shadow(vec![gaussian_shadow(0., 0., 40., 0., white.opacity(0.05 / 3.))])
        }))
}

/// The default `logo`: `w-10 h-10 rounded-xl bg-surface-raised border border-border shadow-xs` and a 20px Sparkles.
fn default_logo(theme: &Theme) -> AnyElement {
    div()
        .size_10()
        .rounded(theme.rounded_xl())
        .bg(theme.surface_raised)
        .border_1()
        .border_color(theme.border)
        .tw_shadow_xs()
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::Sparkles).size(px(20.)).color(theme.text_primary))
        .into_any_element()
}

/// The header: the logo, the title and the description, centered (`mb-6 relative z-10`).
pub(crate) fn header(
    logo: Option<AnyElement>,
    title: SharedString,
    description: SharedString,
    sm: bool,
    theme: &Theme,
) -> Div {
    // `text-xl sm:text-2xl` and `text-xs sm:text-sm leading-relaxed`.
    let (title_size, title_line) = if sm { (24., 32.) } else { (20., 28.) };
    let description_size = if sm { 14. } else { 12. };
    div()
        .relative()
        .mb_6()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .children(logo.map(|logo| div().mb(px(14.)).child(logo)))
        .child(
            div()
                .text_size(px(title_size))
                .line_height(px(title_line))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(title),
        )
        .when(!description.is_empty(), |header| {
            header.child(
                div()
                    .mt(px(6.))
                    .max_w(px(320.))
                    .text_size(px(description_size))
                    .line_height(px(description_size * 1.625))
                    .text_color(theme.text_secondary)
                    .child(description),
            )
        })
}

/// The error banner over the form (`AnimatePresence` of a `motion.div` from `opacity: 0, y: -6, height: 0` with
/// `springSnappy`, `mb-5 overflow-hidden`), which keeps showing the last error while it leaves.
pub(crate) fn error_banner(
    window: &mut Window,
    cx: &mut App,
    id: &ElementId,
    error: Option<&SharedString>,
) -> Option<AnyElement> {
    let last = window.use_keyed_state(child_id(id, "error-text"), cx, |_, _| SharedString::default());
    if let Some(error) = error {
        last.update(cx, |last, _| *last = error.clone());
    }
    let progress = motion::presence(window, cx, child_id(id, "error"), error.is_some(), Spring::SNAPPY)?;
    let text = last.read(cx).clone();
    let theme = cx.theme();
    let rose: Hsla = rgb(ROSE_500).into();
    let content = div()
        .p_3()
        .rounded(theme.rounded_lg())
        .bg(rose.opacity(0.1))
        .border_1()
        .border_color(rose.opacity(0.3))
        .flex()
        .items_center()
        .gap_2()
        .tw_text_xs()
        .text_color(rgb(ROSE_400))
        .child(Icon::new(IconName::CircleAlert).size(px(16.)).color(rgb(ROSE_400)))
        .child(text);
    let banner = auto_height(window, cx, child_id(id, "error-height"), progress, content)
        .top(px(-6. * (1. - progress)))
        .opacity(progress.clamp(0., 1.));
    Some(div().mb_5().child(banner).into_any_element())
}

/// The GitHub and Google buttons (`grid grid-cols-2 gap-2.5`) and the divider reading `divider` below them (`my-4`),
/// in `space-y-3 mb-5`: its margins collapse to 16px above the divider and 20px below it.
pub(crate) fn social_buttons(
    id: &ElementId,
    divider: &'static str,
    on_social: Option<SocialHandler>,
    theme: &Theme,
) -> Div {
    let button = |provider: SocialProvider, label: &'static str| {
        let on_social = on_social.clone();
        let name = match provider {
            SocialProvider::Github => "github",
            _ => "google",
        };
        // `className="w-full text-xs font-normal"`
        div().flex_1().min_w_0().child(
            Button::new(child_id(id, name))
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .full_width(true)
                .font_weight(FontWeight::NORMAL)
                .label(label)
                .left_icon(brand_logo(provider, theme.text_primary))
                .on_click(move |_, window, cx| {
                    if let Some(on_social) = &on_social {
                        on_social(&provider, window, cx);
                    }
                }),
        )
    };
    div()
        .mb_5()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .gap(px(10.))
                .child(button(SocialProvider::Github, "GitHub"))
                .child(button(SocialProvider::Google, "Google")),
        )
        .child(
            div()
                .mt_4()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .child(div().w_full().border_t_1().border_color(theme.border))
                .child(
                    div().absolute().inset_0().flex().items_center().justify_center().child(
                        div()
                            .flex_none()
                            .bg(theme.surface)
                            .px_3()
                            .text_size(px(10.))
                            .line_height(px(15.))
                            .font_family(theme.font_mono.clone())
                            .text_color(theme.text_subtle)
                            .child(divider.to_uppercase()),
                    ),
                ),
        )
}

/// The submit button: `variant="primary" size="md" fullWidth`, an arrow after `label`, and while `loading`, Loader2
/// spinning before `loading_text`, dimmed and disabled.
pub(crate) fn submit_button(
    id: ElementId,
    label: &'static str,
    loading_text: &'static str,
    loading: bool,
    theme: &Theme,
    on_click: Handler,
) -> Button {
    Button::new(id)
        .variant(ButtonVariant::Primary)
        .size(ButtonSize::Md)
        .full_width(true)
        .loading(loading)
        .loading_text(loading_text)
        .label(label)
        .right_icon(Icon::new(IconName::ArrowRight).size(px(16.)).color(theme.bg))
        .on_click(move |_, window, cx| on_click(window, cx))
}

/// A `<button>` in `text-text-secondary hover:text-text-primary transition-colors focus-ring rounded`, `size` px on
/// lines of `line`: a tab stop, clicked by Enter and Space, with the `.focus-ring` outline when a key focused it.
pub(crate) fn text_button(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    text: SharedString,
    size: f32,
    line: f32,
    on_click: Handler,
) -> Stateful<Div> {
    let theme = cx.theme().clone();
    let focus = tab_stop(window, cx, &id);
    let focus_shown = is_focus_visible(&focus, window, cx);
    let pointer = pressable::pointer(window, cx, &id);
    let hovered = pointer.read(cx).hovered;
    let hover = motion::animate(
        window,
        cx,
        child_id(&id, "hover"),
        if hovered { 1. } else { 0. },
        Tween::tailwind(0.15),
    );
    pressable::track_pointer(div().id(id), &pointer)
        .track_focus(&focus)
        .relative()
        .rounded(theme.rounded())
        .cursor_pointer()
        .text_size(px(size))
        .line_height(px(line))
        .text_color(motion::mix_css(theme.text_secondary, theme.text_primary, hover))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(text)
        .when(focus_shown, |button| {
            button.child(focus_ring(theme.rounded(), theme.accent_ring))
        })
}

/// The focus of a `<button>` or `<a href>`: a tab stop kept under `id`.
pub(crate) fn tab_stop(window: &mut Window, cx: &mut App, id: &ElementId) -> FocusHandle {
    window
        .use_keyed_state(child_id(id, "focus"), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

/// `mt-6 text-center pt-4 border-t border-border` around the `text-xs` button under the form.
///
/// The button is inline in a line of the card's 16px text on 24px lines, so it sits 5.5px below the line's top, on
/// the line's baseline (measured on easyui.site).
pub(crate) fn secondary_action(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    text: SharedString,
    on_click: Handler,
) -> Div {
    let border = cx.theme().border;
    div()
        .mt_6()
        .pt_4()
        .border_t_1()
        .border_color(border)
        .flex()
        .justify_center()
        .child(
            div()
                .h(px(24.))
                .pt(px(5.5))
                .child(text_button(window, cx, id, text, 12., 16., on_click)),
        )
}

/// JavaScript's `\s`.
fn is_js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// `/^[^\s@]+@[^\s@]+\.[^\s@]+$/`: one `@` with something on both sides, no space anywhere, and a `.` after the `@`
/// with something on both sides of it too.
pub(crate) fn is_email(text: &str) -> bool {
    if text.chars().any(is_js_space) {
        return false;
    }
    let mut parts = text.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if local.is_empty() {
        return false;
    }
    // A `.` past the domain's first character and before its last.
    domain
        .char_indices()
        .any(|(at, c)| c == '.' && at > 0 && at + 1 < domain.len())
}

/// JavaScript's `string.length`: UTF-16 code units.
pub(crate) fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// JavaScript's `!text.trim()`.
pub(crate) fn is_blank(text: &str) -> bool {
    text.chars().all(is_js_space)
}

const GITHUB_PATH: &str = "M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.035-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.99.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57";
// The rest of the GitHub mark's path, after its arc: `A12.02 12.02 0 0024 12c0-6.63-5.37-12-12-12z`.
const GITHUB_ARC_RADIUS: f32 = 12.02;
const GITHUB_ARC_END: P = (24., 12.);
const GITHUB_PATH_END: &str = "M24 12c0-6.63-5.37-12-12-12z";
const GOOGLE_PATH: &str = "M12.24 10.285V14.4h6.806c-.275 1.765-2.056 5.174-6.806 5.174-4.095 0-7.439-3.389-7.439-7.574s3.344-7.574 7.439-7.574c2.33 0 3.891.989 4.785 1.849l3.254-3.138C18.189 1.186 15.479 0 12.24 0c-6.635 0-12 5.365-12 12s5.365 12 12 12c6.926 0 11.52-4.869 11.52-11.726 0-.788-.085-1.39-.189-1.989H12.24z";

/// The GitHub mark in its 24 × 24 box, as one outline: the path [`vector::parse_path`] reads, then its arc.
static GITHUB: LazyLock<Vec<Vec<P>>> = LazyLock::new(|| {
    let mut outline: Vec<P> = vector::parse_path(GITHUB_PATH)
        .into_iter()
        .flat_map(|contour| contour.points)
        .collect();
    let from = outline.last().copied().unwrap_or((0., 0.));
    outline.extend(svg_arc(from, GITHUB_ARC_RADIUS, false, false, GITHUB_ARC_END));
    for contour in vector::parse_path(GITHUB_PATH_END) {
        outline.extend(contour.points.into_iter().skip(1));
    }
    vec![outline]
});

static GOOGLE: LazyLock<Vec<Vec<P>>> = LazyLock::new(|| {
    vector::parse_path(GOOGLE_PATH)
        .into_iter()
        .map(|contour| contour.points)
        .collect()
});

/// The points after `from` along SVG's `A r r 0 large sweep to` (a circular arc), one every 3 degrees or so.
fn svg_arc(from: P, radius: f32, large: bool, sweep: bool, to: P) -> Vec<P> {
    // SVG's endpoint-to-center conversion (SVG 1.1, F.6.5), for a circle with no rotation.
    let (hx, hy) = ((from.0 - to.0) / 2., (from.1 - to.1) / 2.);
    let half = hx.hypot(hy);
    if half < 1e-6 {
        return Vec::new();
    }
    let r = radius.abs().max(half);
    let sign = if large == sweep { -1. } else { 1. };
    let k = sign * ((r * r - half * half) / (half * half)).max(0.).sqrt();
    let (cx, cy) = (k * hy + (from.0 + to.0) / 2., -k * hx + (from.1 + to.1) / 2.);
    let start = (from.1 - cy).atan2(from.0 - cx);
    let end = (to.1 - cy).atan2(to.0 - cx);
    let mut sweep_angle = end - start;
    if sweep && sweep_angle < 0. {
        sweep_angle += TAU;
    } else if !sweep && sweep_angle > 0. {
        sweep_angle -= TAU;
    }
    let steps = ((sweep_angle.abs() / TAU) * 120.).ceil().max(1.) as usize;
    (1..=steps)
        .map(|step| {
            let angle = start + sweep_angle * step as f32 / steps as f32;
            (cx + r * angle.cos(), cy + r * angle.sin())
        })
        .collect()
}

/// `<svg className="w-3.5 h-3.5 fill-current" viewBox="0 0 24 24">` of the provider's logo, in `color`.
fn brand_logo(provider: SocialProvider, color: Hsla) -> impl IntoElement {
    let contours: &'static LazyLock<Vec<Vec<P>>> = match provider {
        SocialProvider::Github => &GITHUB,
        _ => &GOOGLE,
    };
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (x, y) = vector::origin_of(bounds);
            let scale = f32::from(bounds.size.width) / 24.;
            let transform = Affine::scale(scale, scale).then(Affine::translate(x, y));
            let shapes: Vec<Vec<P>> = contours.iter().map(|points| transform.apply_all(points)).collect();
            vector::fill_contours(window, &shapes, Paint::Solid(color), 1.);
        },
    )
    .flex_none()
    .size(px(14.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_email_follows_the_pattern_of_easyui() {
        for good in ["a@b.co", "name@company.com", "a.b@c.d.e", "x@y..z"] {
            assert!(is_email(good), "{good}");
        }
        for bad in [
            "", "a@b", "@b.co", "a@.co", "a@b.", "a@@b.co", "a b@c.co", "a@b.c o", "a@b@c.co",
        ] {
            assert!(!is_email(bad), "{bad}");
        }
    }

    // The path and its arc are joined into one outline, which a misplaced arc would push out of the 24 × 24 box.
    #[test]
    fn the_github_mark_fills_its_box() {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in &GITHUB[0] {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        assert!(
            x0 > -0.05 && y0 > -0.05 && x1 < 24.05 && y1 < 24.05,
            "{x0} {y0} {x1} {y1}"
        );
        assert!(x1 > 23.9 && y1 > 23., "{x1} {y1}");
    }

    // The mark's arc runs counterclockwise on the screen, from the bottom of the circle to its right edge.
    #[test]
    fn svg_arc_ends_at_its_end_on_the_circle() {
        let from = (15.175, 23.57);
        let points = svg_arc(from, 12.02, false, false, (24., 12.));
        let last = *points.last().unwrap();
        assert!((last.0 - 24.).abs() < 1e-3 && (last.1 - 12.).abs() < 1e-3, "{last:?}");
        // The arc bulges out to the bottom right, away from the chord.
        let middle = points[points.len() / 2];
        assert!(middle.0 > 20. && middle.1 > 19., "{middle:?}");
    }
}
