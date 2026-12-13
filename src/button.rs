//! EasyUI's Button (<https://easyui.site/components/button>).

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, rems, rgb,
};

use crate::tailwind::{EMERALD_400, EMERALD_500, EMERALD_600, ROSE_400, ROSE_500, WHITE};
use crate::theme::{ActiveTheme, Theme};

/// The look of a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonVariant {
    /// Filled with the text color: the main action.
    #[default]
    Primary,
    /// On a surface, with a border.
    Secondary,
    /// Only a border.
    Outline,
    /// No ground and no border until hovered.
    Ghost,
    /// Red: removes or stops something.
    Destructive,
    /// Green: confirms something.
    Success,
    /// Text only, underlined when hovered. Takes no [`ButtonSize`].
    Link,
}

/// The size of a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonSize {
    /// 32px high.
    Sm,
    /// 40px high.
    #[default]
    Md,
    /// 48px high.
    Lg,
    /// A 40px square, for a button with only an icon.
    Icon,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A button: a label with optional icons before and after it.
///
/// ```no_run
/// use egpui::{Button, ButtonVariant};
/// # fn view() -> impl gpui::IntoElement {
/// Button::new("save")
///     .label("Save")
///     .variant(ButtonVariant::Secondary)
///     .on_click(|_, _, _| println!("saved"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    full_width: bool,
    left_icon: Option<AnyElement>,
    right_icon: Option<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// A primary, medium button with no label yet. `id` tells it apart from the other elements of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            full_width: false,
            left_icon: None,
            right_icon: None,
            on_click: None,
        }
    }

    /// The text on the button.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The look of the button.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The size of the button.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Dims the button and stops it from being hovered or clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes the button as wide as its parent.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// An icon before the label.
    pub fn left_icon(mut self, icon: impl IntoElement) -> Self {
        self.left_icon = Some(icon.into_any_element());
        self
    }

    /// An icon after the label.
    pub fn right_icon(mut self, icon: impl IntoElement) -> Self {
        self.right_icon = Some(icon.into_any_element());
        self
    }

    /// Runs `handler` when the button is clicked.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// The colors of a variant: at rest, and what hovering changes.
struct Colors {
    bg: Option<Hsla>,
    border: Option<Hsla>,
    text: Hsla,
    hover_bg: Option<Hsla>,
    hover_border: Option<Hsla>,
    hover_text: Option<Hsla>,
}

impl Colors {
    fn of(variant: ButtonVariant, theme: &Theme) -> Self {
        let dark = theme.is_dark();
        let plain = |bg, border, text| Colors {
            bg,
            border,
            text,
            hover_bg: Some(theme.surface_hover),
            hover_border: border.map(|_| theme.border_hover),
            hover_text: None,
        };
        let tinted = |color: u32, text: u32| Colors {
            bg: Some(hsla(color).alpha(0.1)),
            border: Some(hsla(color).alpha(0.3)),
            text: hsla(text),
            hover_bg: Some(hsla(color)),
            hover_border: None,
            hover_text: Some(hsla(WHITE)),
        };
        match variant {
            ButtonVariant::Primary => Colors {
                bg: Some(theme.text_primary),
                border: None,
                text: theme.bg,
                hover_bg: None,
                hover_border: None,
                hover_text: None,
            },
            ButtonVariant::Secondary => plain(Some(theme.surface), Some(theme.border), theme.text_primary),
            ButtonVariant::Outline => plain(None, Some(theme.border), theme.text_primary),
            ButtonVariant::Ghost => Colors {
                hover_text: Some(theme.text_primary),
                ..plain(None, None, theme.text_secondary)
            },
            ButtonVariant::Destructive => tinted(ROSE_500, if dark { ROSE_400 } else { ROSE_500 }),
            ButtonVariant::Success => tinted(EMERALD_500, if dark { EMERALD_400 } else { EMERALD_600 }),
            ButtonVariant::Link => Colors {
                bg: None,
                border: None,
                text: theme.text_primary,
                hover_bg: None,
                hover_border: None,
                hover_text: None,
            },
        }
    }
}

fn hsla(color: u32) -> Hsla {
    rgb(color).into()
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = Colors::of(self.variant, theme);
        let link = self.variant == ButtonVariant::Link;
        let enabled = !self.disabled;

        let mut button = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .font_weight(FontWeight::MEDIUM)
            .text_color(colors.text);

        if !link {
            // Every variant but Link keeps a 1px border, transparent where it has none, so all are the same size.
            button = button
                .border_1()
                .border_color(colors.border.unwrap_or(gpui::transparent_black()));
            button = match self.size {
                ButtonSize::Sm => button.h_8().px_3().gap_1p5().text_xs().rounded(theme.rounded_md()),
                ButtonSize::Md => button
                    .h_10()
                    .px(rems(1.125))
                    .gap_2()
                    .text_sm()
                    .rounded(theme.rounded_lg()),
                ButtonSize::Lg => button.h_12().px_6().gap_2p5().text_base().rounded(theme.rounded_lg()),
                ButtonSize::Icon => button.size_10().rounded(theme.rounded_lg()),
            };
        }
        if let Some(bg) = colors.bg {
            button = button.bg(bg);
        }
        if self.variant == ButtonVariant::Primary {
            button = button.shadow_xs();
        }
        if self.full_width {
            button = button.w_full();
        }

        if enabled {
            let variant = self.variant;
            button = button.cursor_pointer().hover(move |style| {
                let mut style = style;
                if variant == ButtonVariant::Primary {
                    style = style.opacity(0.9);
                }
                if variant == ButtonVariant::Link {
                    style = style.underline();
                }
                if let Some(bg) = colors.hover_bg {
                    style = style.bg(bg);
                }
                if let Some(border) = colors.hover_border {
                    style = style.border_color(border);
                }
                if let Some(text) = colors.hover_text {
                    style = style.text_color(text);
                }
                style
            });
            if let Some(on_click) = self.on_click {
                button = button.on_click(on_click);
            }
        } else {
            button = button.opacity(0.3);
        }

        button
            .children(self.left_icon.map(|icon| div().flex_none().child(icon)))
            .children(self.label)
            .children(self.right_icon.map(|icon| div().flex_none().child(icon)))
    }
}
