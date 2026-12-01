//! The colors, text styles and boxes of the spec as Teksilo values.

pub use teksilo::core::styles::BorderSides;
use teksilo::prelude::*;
use teksilo::tokens::Shadow;
pub use teksilo::tokens::{FontWeight, TextStyle, VAlignment};
use teksilo::widgets::*;

use crate::dash;

/// Returns the light Int UI theme with the primary color of the spec as its accent.
pub fn theme() -> Theme {
    let mut theme = intui::light();
    theme.colors.accent = color(dash::PRIMARY);
    theme.colors.accent_hover = color(dash::PRIMARY);
    theme.colors.accent_pressed = color(dash::PRIMARY);
    theme
}

/// Returns a color of the spec, `0xrrggbb`.
pub fn color(hex: u32) -> Color {
    let channel = |shift: u32| ((hex >> shift) & 0xff) as f32 / 255.0;
    Color::from_rgb(channel(16), channel(8), channel(0))
}

/// Returns the text style of a size and weight in the font of the theme.
pub fn font(size: f32, weight: FontWeight) -> TextStyle {
    TextStyle {
        family: "Inter".to_owned(),
        size,
        weight,
        line_height: 1.4,
        letter_spacing: 0.0,
    }
}

/// Returns one line of text.
pub fn text(content: impl Into<String>, size: f32, weight: FontWeight, hex: u32) -> TextWidget {
    TextWidget::new(lit!(content.into()))
        .style(font(size, weight))
        .color(color(hex))
        .single_line()
}

/// Returns a box of a fixed size around a child.
pub fn sized(width: f32, height: f32, child: impl IntoTeksiChild) -> FixedSize {
    FixedSize::new().width(width).height(height).child(child)
}

/// Returns a box of a fixed width whose height follows the child.
pub fn wide(width: f32, child: impl IntoTeksiChild) -> FixedSize {
    FixedSize::new().width(width).child(child)
}

/// Returns a box of a fixed height that takes the width its parent gives.
pub fn band(height: f32, child: impl IntoTeksiChild) -> Expand {
    Expand::horizontal().child(FixedSize::new().height(height).child(child))
}

/// Returns an empty space of a fixed size.
pub fn gap(width: f32, height: f32) -> FixedSize {
    sized(width, height, RectWidget::new())
}

/// Returns a filled rectangle with rounded corners.
pub fn fill(hex: u32, radius: f32) -> RectWidget {
    RectWidget::new()
        .background(color(hex))
        .corner_radius(CornerRadius::uniform(radius))
}

/// Returns a circle of `size` with centered initials, as for the avatars.
pub fn circle(size: f32, hex: u32, initials: &str, font_size: f32) -> FixedSize {
    sized(
        size,
        size,
        ZStack::new().child(fill(hex, size / 2.0)).child(text(
            initials,
            font_size,
            FontWeight::SEMI_BOLD,
            0xffffff,
        )),
    )
}

/// Returns a pill of `height` around a text, with `padding` on its left and right.
pub fn pill(height: f32, padding: f32, hex: u32, label: TextWidget) -> FixedSize {
    FixedSize::new().height(height).child(
        ZStack::new()
            .child(fill(hex, height / 2.0))
            .child(Padding::symmetric(0.0, padding).child(label)),
    )
}

/// Returns the surface of every card around its content: white, rounded, with the card shadow.
pub fn card(content: impl IntoTeksiChild) -> Card {
    Card::new()
        .background(color(dash::CARD_BG))
        .corner_radius(dash::CARD_RADIUS)
        .padding(0.0)
        .shadow(shadow(dash::SHADOW_CARD))
        .content(content)
}

/// Returns a shadow of the spec.
pub fn shadow(shadow: dash::Shadow) -> Shadow {
    Shadow {
        offset_x: shadow.x,
        offset_y: shadow.y,
        blur: shadow.blur,
        spread: 0.0,
        color: color(shadow.color).with_alpha(shadow.alpha),
    }
}
