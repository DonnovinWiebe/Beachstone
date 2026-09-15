use std::cmp::PartialEq;

//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// APP TRAITS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod traits {
    use crate::materials::coloring::MaterialTheme;

    /// Defines where a `MaterialTheme` can come from.
    pub trait ThemeProvider {
        /// Gets the `MaterialThemes` selection.
        fn material_theme(&self) -> MaterialTheme;
    }
    
    
    
    /// Defines where pages can come from.
    pub trait PageProvider {
        /// The name of the current page.
        fn page_name(&self) -> String;
        /// The name for the icon of the current page.
        fn page_icon(&self) -> String;
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// APP TRAITS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//






//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// MATERIALS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod material {
    use crate::materials::coloring::MaterialColor;

    /// Defines different material types that can be used to style custom widgets.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Material {
        /// Defines an opaque material.
        Plastic,
        /// Defines a clear material.
        Acrylic,
        /// Defines a clear, blurred material.
        FrostedGlass,
    }
    
    
    
    /// Allows various widgets to be created with a full material style
    /// in a single parameter instead of several parameters.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct MaterialStyle {
        /// The base `Material` being used.
        pub material: Material,
        /// The `MaterialColor` being used.
        pub color: MaterialColor,
        /// The `Depth` being used.
        pub depth: Depth,
    }
    impl MaterialStyle {
        /// Returns if this style casts a shadow.
        #[must_use]
        pub fn casts_shadow(self) -> bool { self.depth != Depth::Flat }
    }
    
    
    
    /// Defines the the visual "height" options for custom widgets.
    /// `Flat` means that the content is flat with its surroundings (no shadow).
    /// `Proud` means the the content is raised above its surroundings.
    /// `Recessed` means the content is lowered into its surroundings.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Depth {
        /// No protrusion.
        Flat,
        /// Extends outward from the background.
        Proud,
        /// Sinks into the background.
        Recessed,
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// MATERIALS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//






//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// COLORING //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod coloring {
    use crate::materials::material::{Depth, Material};

    /// Defines a framework agnostic base color object.
    /// 
    /// Please note that the values are in the range `0.0..=1.0`.
    pub struct CoreColor {
        pub r: f32,
        pub g: f32,
        pub b: f32,
        pub a: f32,
    }
    impl CoreColor {
        /// Creates a `CoreColor` from rgba values.
        /// 
        /// Please note that the values are in the range `0.0..=1.0`.
        #[must_use]
        pub fn from_rgba(r: f32, g: f32, b: f32, a: f32) -> CoreColor { CoreColor { r, g, b, a } }
        
        /// Creates a `CoreColor` from rgba values.
        /// 
        /// Please note that the values are in the range `0.0..=1.0`.
        #[must_use]
        pub fn from_rgb(r: f32, g: f32, b: f32) -> CoreColor { CoreColor { r, g, b, a: 1.0 } }
        
        /// Gets an iced color from a hex color.
        #[must_use]
        pub fn from_hex(hex: u32) -> CoreColor {
            CoreColor::from_rgb(
                f32::from(((hex >> 16) & 0xFF) as u8) / 255.0,
                f32::from(((hex >> 8) & 0xFF) as u8) / 255.0,
                f32::from((hex & 0xFF) as u8) / 255.0,
            )
        }
    
        /// Gets an iced color from an hsl color.
        /// 
        /// Please note that the values are in the range `0.0..=1.0`.
        /// 
        /// # Panics
        /// Panics if `h` is not in the range `0.0..360.0`, or if `s` or `l` are not in the range `0.0..=1.0`.
        #[must_use]
        pub fn from_hsl(hue: f32, saturation: f32, lightness: f32) -> CoreColor {
            assert!((0.0..360.0).contains(&hue) && (0.0..=1.0).contains(&saturation) && (0.0..=1.0).contains(&lightness), "Invalid HSL color: h: {hue:.4}, s: {saturation:.4}, l: {lightness:.4}");
    
            let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
            let x = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
            let offset = lightness - chroma / 2.0;
    
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // h is guaranteed to be in the range 0..360
            let (r, g, b) = match hue as u32 {
                0..=59    => (chroma, x, 0.0),
                60..=119  => (x, chroma, 0.0),
                120..=179 => (0.0, chroma, x),
                180..=239 => (0.0, x, chroma),
                240..=299 => (x, 0.0, chroma),
                _         => (chroma, 0.0, x),
            };
    
            CoreColor::from_rgb(
                r + offset,
                g + offset,
                b + offset,
            )
        }
    }

    /// A list of all perdetermined colors.
    #[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
    pub enum MaterialColor {
        // theming
        Background,
        Card,
        CardContent,
        CardHollow,
        CardHollowContent,
        Unavailable,
        StrongText,
        MediumText,
        WeakText,
    
        // standard colors
        Crimson,
        Salmon,
        Amber,
        Citrus,
        Fern,
        Sage,
        Mint,
        Teal,
        Aqua,
        Sky,
        Cobalt,
        Iris,
        Lavender,
        Plum,
        Orchid,
        Rose,
    }
    impl MaterialColor {
        /// Gets the name of the color.
        #[must_use]
        pub fn name(self) -> String {
            match self {
                // theming
                MaterialColor::Background => "Background".to_string(),
                MaterialColor::Card => "Card".to_string(),
                MaterialColor::CardContent => "Card Content".to_string(),
                MaterialColor::CardHollow => "Card Hollow".to_string(),
                MaterialColor::CardHollowContent => "Card Hollow Content".to_string(),
                MaterialColor::Unavailable => "Unavailable".to_string(),
                MaterialColor::StrongText => "Strong Text".to_string(),
                MaterialColor::MediumText => "Medium Text".to_string(),
                MaterialColor::WeakText => "Weak Text".to_string(),
                
                // standard colors
                MaterialColor::Crimson => "Crimson".to_string(),
                MaterialColor::Salmon => "Salmon".to_string(),
                MaterialColor::Amber => "Amber".to_string(),
                MaterialColor::Citrus => "Citrus".to_string(),
                MaterialColor::Fern => "Fern".to_string(),
                MaterialColor::Sage => "Sage".to_string(),
                MaterialColor::Mint => "Mint".to_string(),
                MaterialColor::Teal => "Teal".to_string(),
                MaterialColor::Aqua => "Aqua".to_string(),
                MaterialColor::Sky => "Sky".to_string(),
                MaterialColor::Cobalt => "Cobalt".to_string(),
                MaterialColor::Iris => "Iris".to_string(),
                MaterialColor::Lavender => "Lavender".to_string(),
                MaterialColor::Plum => "Plum".to_string(),
                MaterialColor::Orchid => "Orchid".to_string(),
                MaterialColor::Rose => "Rose".to_string(),
            }
        }
        
        /// Gets the accent color for the given theme.
        #[must_use]
        pub fn accent(theme: MaterialTheme) -> MaterialColor {
            match theme {
                MaterialTheme::Peach => MaterialColor::Salmon,
                MaterialTheme::Midnight => MaterialColor::Orchid,
                MaterialTheme::Sunrise => MaterialColor::Citrus,
                MaterialTheme::DarkForest => MaterialColor::Mint,
            }
        }
    
        /// Gets a usable `CoreColor` from the given color.
        #[must_use]
        #[allow(clippy::too_many_lines)] // this function needs to be large as it is the central color parsing function
        pub fn materialized(self, material: Material, depth: Depth, is_shadow: bool, theme: MaterialTheme) -> CoreColor {
            let alpha = match material {
                Material::Plastic => 1.0,
                Material::Acrylic => 0.9,
                Material::FrostedGlass => 0.8,
            };
            let mut shadow_modifier = 0.0;
            if is_shadow {
                shadow_modifier = match depth {
                    Depth::Flat => 0.0,
                    Depth::Proud => -0.08,
                    Depth::Recessed => 0.04,
                };
            }
            
            #[allow(clippy::match_same_arms)] // This just makes color theming more ergonomic to inspect and/or change later.
            match self {
                // theming colors
                MaterialColor::Background => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(040.0, 0.50, 0.80 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(028.0, 0.50, 0.80 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(203.0, 0.30, 0.12 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(100.0, 0.30, 0.12 + shadow_modifier) },
                    }
                }
                MaterialColor::Card => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(040.0, 0.40, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(022.0, 0.40, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(203.0, 0.28, 0.22 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(095.0, 0.28, 0.22 + shadow_modifier) },
                    }
                }
                MaterialColor::CardContent => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(160.0, 0.30, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(340.0, 0.30, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(230.0, 0.25, 0.29 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(075.0, 0.25, 0.29 + shadow_modifier) },
                    }
                }
                MaterialColor::CardHollow => {
                    // darkened card
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(040.0, 0.40, 0.55 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(022.0, 0.40, 0.55 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(203.0, 0.28, 0.15 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(095.0, 0.28, 0.15 + shadow_modifier) },
                    }
                }
                MaterialColor::CardHollowContent => {
                    // darkened card content
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(160.0, 0.30, 0.60 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(340.0, 0.30, 0.60 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(230.0, 0.25, 0.22 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(075.0, 0.25, 0.22 + shadow_modifier) },
                    }
                }
                MaterialColor::Unavailable => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(200.0, 0.18, 0.65 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(025.0, 0.18, 0.65 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(160.0, 0.10, 0.35 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(100.0, 0.10, 0.35 + shadow_modifier) },
                    }
                }
                MaterialColor::StrongText => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(208.0, 0.29, 0.10 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(020.0, 0.29, 0.10 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(214.0, 0.17, 0.95 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(080.0, 0.17, 0.95 + shadow_modifier) },
                    }
                }
                MaterialColor::MediumText => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(208.0, 0.29, 0.25 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(020.0, 0.29, 0.25 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(214.0, 0.17, 0.80 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(080.0, 0.17, 0.80 + shadow_modifier) },
                    }
                }
                MaterialColor::WeakText => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(208.0, 0.29, 0.40 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(020.0, 0.29, 0.40 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(214.0, 0.17, 0.65 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(080.0, 0.17, 0.65 + shadow_modifier) },
                    }
                }
    
                // standard colors
                MaterialColor::Crimson => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(000.0, 0.90, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(000.0, 0.90, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(000.0, 0.90, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(000.0, 0.90, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Salmon => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(012.0, 1.00, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(012.0, 1.00, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(012.0, 1.00, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(012.0, 1.00, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Amber => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(035.0, 1.00, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(035.0, 1.00, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(035.0, 1.00, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(035.0, 1.00, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Citrus => {
                    
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(060.0, 0.85, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(060.0, 0.85, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(060.0, 0.85, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(060.0, 0.85, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Fern => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(100.0, 0.55, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(100.0, 0.55, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(100.0, 0.55, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(100.0, 0.55, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Sage => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(135.0, 0.42, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(135.0, 0.42, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(135.0, 0.42, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(135.0, 0.42, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Mint => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(155.0, 0.67, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(155.0, 0.67, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(155.0, 0.67, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(155.0, 0.67, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Teal => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(175.0, 0.65, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(175.0, 0.65, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(175.0, 0.65, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(175.0, 0.65, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Aqua => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(192.0, 0.67, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(192.0, 0.67, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(192.0, 0.67, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(192.0, 0.67, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Sky => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(210.0, 0.67, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(210.0, 0.67, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(210.0, 0.67, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(210.0, 0.67, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Cobalt => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(225.0, 0.78, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(225.0, 0.78, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(225.0, 0.78, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(225.0, 0.78, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Iris => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(250.0, 0.75, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(250.0, 0.75, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(250.0, 0.75, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(250.0, 0.75, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Lavender => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(270.0, 0.65, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(270.0, 0.65, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(270.0, 0.65, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(270.0, 0.65, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Plum => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(285.0, 0.55, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(285.0, 0.55, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(285.0, 0.55, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(285.0, 0.55, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Orchid => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(315.0, 0.62, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(315.0, 0.62, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(315.0, 0.62, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(315.0, 0.62, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Rose => {
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.75, 0.70 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.75, 0.70 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.75, 0.28 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.75, 0.28 + shadow_modifier) },
                    }
                }
            }
        }
        
        /// Gets the list of standard colors.
        #[must_use]
        pub fn standard_colors() -> Vec<MaterialColor> {
            vec![
                MaterialColor::Crimson,
                MaterialColor::Salmon,
                MaterialColor::Amber,
                MaterialColor::Citrus,
                MaterialColor::Fern,
                MaterialColor::Sage,
                MaterialColor::Mint,
                MaterialColor::Teal,
                MaterialColor::Aqua,
                MaterialColor::Sky,
                MaterialColor::Cobalt,
                MaterialColor::Iris,
                MaterialColor::Lavender,
                MaterialColor::Plum,
                MaterialColor::Orchid,
                MaterialColor::Rose,
            ]
        }
        
        /// Returns a random standard color.
        #[must_use]
        pub fn random() -> MaterialColor {
            use rand::prelude::*;
            
            let mut rng = rand::rng();
            let colors = MaterialColor::standard_colors();
            let random_index_result = (0..colors.len()).choose(&mut rng);
            let random_index = random_index_result.unwrap_or(0);
            colors[random_index]
        }
        
    
        
        // Color shorthand functions
        /// Gets the theme's background color.
        #[must_use]
        pub fn background() -> MaterialColor { MaterialColor::Background }
    
        /// Gets the theme's primary text color.
        #[must_use]
        pub fn primary_text() -> MaterialColor { MaterialColor::StrongText }
        
        /// Gets the theme's secondary text color.
        #[must_use]
        pub fn secondary_text() -> MaterialColor { MaterialColor::WeakText }
    
        /// Gets the theme's primary color.
        #[must_use]
        pub fn primary() -> MaterialColor { MaterialColor::CardContent }
        
        /// Gets the theme's secondary color.
        #[must_use]
        pub fn secondary() -> MaterialColor { MaterialColor::CardHollowContent }
    
        /// Gets the theme's success color.
        #[must_use]
        pub fn success() -> MaterialColor { MaterialColor::Fern }
    
        /// Gets the theme's warning color.
        #[must_use]
        pub fn warning() -> MaterialColor { MaterialColor::Amber }
    
        /// Gets the theme's danger color.
        #[must_use]
        pub fn danger() -> MaterialColor { MaterialColor::Crimson }
    }
    /// The different themes available.
    #[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
    pub enum MaterialTheme {
        Peach,
        Sunrise,
        Midnight,
        DarkForest,
    }
    impl MaterialTheme {
        /// Gets the theme's name.
        #[must_use]
        pub fn name(&self) -> String {
            match self {
                MaterialTheme::Peach => "Peach".to_string(),
                MaterialTheme::Midnight => "Midnight".to_string(),
                MaterialTheme::Sunrise => "Sunrise".to_string(),
                MaterialTheme::DarkForest => "Dark Forest".to_string(),
            }
        }
    
        /// Gets the theme's background color.
        #[must_use]
        pub fn background(self) -> CoreColor { MaterialColor::background().materialized(Material::Plastic, Depth::Flat, false, self) }
    
        /// Gets the theme's primary text color.
        #[must_use]
        pub fn primary_text(self) -> CoreColor { MaterialColor::primary_text().materialized(Material::Plastic, Depth::Flat, false, self) }
        
        /// Gets the theme's secondart text color.
        #[must_use]
        pub fn secondary_text(self) -> CoreColor { MaterialColor::secondary_text().materialized(Material::Plastic, Depth::Flat, false, self) }
    
        /// Gets the theme's primary color.
        #[must_use]
        pub fn primary(self) -> CoreColor { MaterialColor::primary().materialized(Material::Plastic, Depth::Flat, false, self) }
    
        /// Gets the theme's secondary color.
        #[must_use]
        pub fn secondary(self) -> CoreColor { MaterialColor::secondary().materialized(Material::Plastic, Depth::Flat, false, self) }
        
        /// Gets the theme's success color.
        #[must_use]
        pub fn success(self) -> CoreColor { MaterialColor::success().materialized(Material::Plastic, Depth::Flat, false, self) }
    
        /// Gets the theme's warning color.
        #[must_use]
        pub fn warning(self) -> CoreColor { MaterialColor::warning().materialized(Material::Plastic, Depth::Flat, false, self) }
    
        /// Gets the theme's danger color.
        #[must_use]
        pub fn danger(self) -> CoreColor { MaterialColor::danger().materialized(Material::Plastic, Depth::Flat, false, self) }
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// COLORING //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//