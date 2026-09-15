use beachstone_core::materials::coloring::{CoreColor, MaterialTheme};
use iced::{Color, Theme, theme::Palette};

/// Allows converting to `iced::Color`.
pub trait IntoIcedColor {
    /// Converts a `CoreColor` to an `iced::Color`.
    #[must_use]
    fn iced(self) -> Color;
}

impl IntoIcedColor for CoreColor {
    fn iced(self) -> Color {
        Color { r: self.r, g: self.g, b: self.b, a: self.a }
    }
}

/// Creates a palette for an Iced Theme.
#[must_use]
pub fn generate_iced_palette(material_theme: MaterialTheme) -> Theme {
    let palette = Palette {
        background: material_theme.background().iced(),
        text: material_theme.primary_text().iced(),
        primary: material_theme.primary().iced(),
        success: material_theme.success().iced(),
        warning: material_theme.warning().iced(),
        danger: material_theme.danger().iced(),
    };

    Theme::custom(material_theme.name(), palette)
}