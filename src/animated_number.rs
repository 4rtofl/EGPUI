//! EasyUI's Animated Number Morph (<https://easyui.site/components/animated-number>).
//!
//! ## EasyUI との違い
//!
//! - A digit's column is as wide as a `0` of the font (0.6em in JetBrains Mono), where EasyUI sets `w-[0.58em]`:
//!   GPUI has no `em` length, and the `0` gives the column the font size it is drawn at.
//! - `tracking-tight` (letter-spacing) is not drawn: GPUI has no letter-spacing.
//! - `aria-label` is not set: GPUI has no accessibility tree.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*,
    px, relative,
};

use crate::motion::{self, Spring};
use crate::theme::ActiveTheme;

/// A number whose digits roll to a new value, each in a column of its own, as on a split-flap board.
///
/// ```no_run
/// use egpui::AnimatedNumber;
/// # fn view() -> impl gpui::IntoElement {
/// AnimatedNumber::new("revenue", 12450.).prefix("$")
/// # }
/// ```
#[derive(IntoElement)]
pub struct AnimatedNumber {
    id: ElementId,
    value: f64,
    decimals: usize,
    prefix: SharedString,
    suffix: SharedString,
    stiffness: f32,
    damping: f32,
    mass: f32,
    use_grouping: bool,
    compact: bool,
}

impl AnimatedNumber {
    /// `value`, grouped by thousands, with no decimals. `id` keeps each digit's motion between frames.
    pub fn new(id: impl Into<ElementId>, value: f64) -> Self {
        Self {
            id: id.into(),
            value,
            decimals: 0,
            prefix: SharedString::default(),
            suffix: SharedString::default(),
            stiffness: 170.,
            damping: 22.,
            mass: 0.6,
            use_grouping: true,
            compact: false,
        }
    }

    /// The number to roll to.
    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// How many decimal places to show.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Text before the number, such as `$`.
    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text after the number, such as `%` or `ms`.
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// The stiffness of each digit's spring.
    pub fn stiffness(mut self, stiffness: f32) -> Self {
        self.stiffness = stiffness;
        self
    }

    /// The damping of each digit's spring.
    pub fn damping(mut self, damping: f32) -> Self {
        self.damping = damping;
        self
    }

    /// The mass of each digit's spring.
    pub fn mass(mut self, mass: f32) -> Self {
        self.mass = mass;
        self
    }

    /// Separates thousands with commas (`12,450`).
    pub fn use_grouping(mut self, use_grouping: bool) -> Self {
        self.use_grouping = use_grouping;
        self
    }

    /// Abbreviates large numbers (`45K`, `1.2M`), as `Intl.NumberFormat`'s compact notation in `en-US`.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// `value` as EasyUI writes it: `Intl.NumberFormat("en-US", { notation: "compact" })` when `compact`, otherwise
/// `toFixed(decimals)` with commas between thousands when `use_grouping`.
pub fn format_number(value: f64, decimals: usize, use_grouping: bool, compact: bool) -> String {
    if compact {
        return format_compact(value, decimals);
    }
    let fixed = to_fixed(value.abs(), decimals);
    let (int_part, dec_part) = match fixed.split_once('.') {
        Some((int_part, dec_part)) => (int_part, Some(dec_part)),
        None => (fixed.as_str(), None),
    };
    let int_part = if use_grouping {
        group_thousands(int_part)
    } else {
        int_part.to_string()
    };
    let sign = if value < 0. { "-" } else { "" };
    match dec_part {
        Some(dec_part) => format!("{sign}{int_part}.{dec_part}"),
        None => format!("{sign}{int_part}"),
    }
}

/// JavaScript's `toFixed`, which rounds a tie up where Rust's formatting rounds it to even.
fn to_fixed(value: f64, decimals: usize) -> String {
    let scale = 10f64.powi(decimals as i32);
    let scaled = value * scale;
    if scaled.fract() == 0.5 {
        return format!("{:.*}", decimals, (scaled.floor() + 1.) / scale);
    }
    format!("{value:.decimals$}")
}

fn group_thousands(digits: &str) -> String {
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn format_compact(value: f64, decimals: usize) -> String {
    const UNITS: [(f64, &str); 4] = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")];
    let sign = if value < 0. { "-" } else { "" };
    let abs = value.abs();
    let mut unit = UNITS.iter().position(|(size, _)| abs >= *size);
    loop {
        let (size, suffix) = unit.map_or((1., ""), |index| UNITS[index]);
        let text = to_fixed(abs / size, decimals);
        // Rounding can carry into the next unit (999,999 is "1M", not "1000K").
        let rounded: f64 = text.parse().unwrap_or(0.);
        if rounded >= 1000. {
            match unit {
                Some(0) => {}
                Some(index) => {
                    unit = Some(index - 1);
                    continue;
                }
                None => {
                    unit = Some(UNITS.len() - 1);
                    continue;
                }
            }
        }
        return format!("{sign}{text}{suffix}");
    }
}

fn child_id(id: &ElementId, name: String) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

impl RenderOnce for AnimatedNumber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = format_number(self.value, self.decimals, self.use_grouping, self.compact);
        let spring = Spring::new(self.stiffness, self.damping, self.mass);
        let columns: Vec<AnyElement> = text
            .chars()
            .enumerate()
            .map(|(index, char)| {
                // EasyUI keys a column by its place and by whether it holds a separator, so a digit that changes
                // rolls, and a column that turns from a separator into a digit starts afresh.
                let kind = if matches!(char, ',' | '.' | '-') {
                    char.to_string()
                } else {
                    "num".to_string()
                };
                let key = child_id(&self.id, format!("{index}-{kind}"));
                match char.to_digit(10) {
                    Some(digit) => {
                        let current = motion::animate(window, cx, key, digit as f32, spring);
                        digit_column(current).into_any_element()
                    }
                    None => div().flex_none().child(char.to_string()).into_any_element(),
                }
            })
            .collect();

        div()
            .flex()
            .items_center()
            .font_family(cx.theme().font_mono.clone())
            .text_color(cx.theme().text_primary)
            .when(!self.prefix.is_empty(), |number| {
                number.child(div().mr(px(2.)).child(self.prefix.clone()))
            })
            .child(div().flex().items_center().overflow_hidden().children(columns))
            .when(!self.suffix.is_empty(), |number| {
                number.child(div().ml(px(2.)).child(self.suffix.clone()))
            })
    }
}

/// A column of the digits 0 to 9, moved up by `current` digits and cut to one of them.
fn digit_column(current: f32) -> impl IntoElement {
    let cell = |digit: usize| {
        div()
            .flex()
            .justify_center()
            .line_height(relative(1.15))
            .child(digit.to_string())
    };
    div()
        .relative()
        .flex_none()
        .overflow_hidden()
        // An unseen 0 sizes the column to one digit of the font it is drawn in.
        .child(cell(0).invisible())
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(relative(-current))
                .flex()
                .flex_col()
                .children((0..10).map(cell)),
        )
}

#[cfg(test)]
mod tests {
    use super::format_number;

    #[test]
    fn groups_thousands_and_keeps_decimals() {
        assert_eq!(format_number(12450., 0, true, false), "12,450");
        assert_eq!(format_number(1234567.891, 2, true, false), "1,234,567.89");
        assert_eq!(format_number(-950., 0, true, false), "-950");
        assert_eq!(format_number(12450., 0, false, false), "12450");
    }

    #[test]
    fn rounds_ties_up_as_javascript_does() {
        assert_eq!(format_number(2.5, 0, true, false), "3");
        assert_eq!(format_number(0.25, 1, true, false), "0.3");
        assert_eq!(format_number(1.005, 2, true, false), "1.00");
    }

    #[test]
    fn abbreviates_as_intl_compact() {
        assert_eq!(format_number(950., 0, true, true), "950");
        assert_eq!(format_number(12450., 0, true, true), "12K");
        assert_eq!(format_number(1_234_000., 1, true, true), "1.2M");
        assert_eq!(format_number(999_999., 0, true, true), "1M");
        assert_eq!(format_number(-45_000., 0, true, true), "-45K");
    }
}
