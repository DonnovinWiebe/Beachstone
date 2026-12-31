//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// APP TRAITS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod traits {
    use crate::materials::coloring::MaterialTheme;

    /// Defines what an app has to have.
    pub trait AppFunctions<Signal> {
        /// Gets the `MaterialThemes` selection.
        #[must_use]
        fn material_theme(&self) -> MaterialTheme;

        /// Checks if the app has developer mode enabled.
        #[must_use]
        fn developer_mode(&self) -> bool;

        /// Gets the `PageCapsule`s for all standard pages in an app.
        #[must_use]
        fn standard_page_capsules(&self) -> Vec<PageCapsule<Signal>>;

        /// Gets the `PageCapsule`s for all developer mode pages in an app.
        #[must_use]
        fn developer_mode_page_capsules(&self) -> Vec<PageCapsule<Signal>>;

        /// Gets the `PageCapsule` for the current page of the app.
        #[must_use]
        fn current_page_capsule(&self) -> PageCapsule<Signal>;
    }



    /// Holds general information about a page.
    #[derive(Debug, Clone, PartialEq)]
    pub struct PageCapsule<Signal> {
        pub name: String,
        pub description: String,
        pub icon: String,
        pub navigate_signal: Signal,
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// APP TRAITS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//






//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// MATERIALS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod material {
    use serde::{Deserialize, Serialize};
    use crate::materials::coloring::MaterialColor;

    /// Defines different material types that can be used to style custom widgets.
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub enum Material {
        /// Defines an opaque material.
        Plastic,
        /// Defines a clear material.
        Acrylic,
        /// Defines a clear, blurred material.
        FrostedGlass,
    }
    impl Default for Material {
        fn default() -> Self { Material::Plastic }
    }
    
    
    
    /// Allows various widgets to be created with a full material style
    /// in a single parameter instead of several parameters.
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub struct MaterialStyle {
        /// The base `Material` being used.
        pub material: Material,
        /// The `MaterialColor` being used.
        pub color: MaterialColor,
        /// The `Depth` being used.
        pub depth: Depth,
    }
    impl Default for MaterialStyle {
        fn default() -> Self {
            MaterialStyle { material: Material::default(), color: MaterialColor::default(), depth: Depth::default() }
        }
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
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub enum Depth {
        /// No protrusion.
        Flat,
        /// Extends outward from the background.
        Proud,
        /// Sinks into the background.
        Recessed,
    }
    impl Default for Depth {
        fn default() -> Self { Depth::Flat }
    }

    /// Used to differential light and dark colors clearly.
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub enum Lightness {
        Light,
        Dark,
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// MATERIALS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//






//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// COLORING //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod coloring {
    use serde::{Deserialize, Serialize};
    use crate::materials::material::{Depth, Lightness, Material};

    /// Defines a framework agnostic base color object.
    /// 
    /// Please note that the values are in the range `0.0..=1.0`.
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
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
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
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
        // reds
        Wine,
        Crimson,
        Brick,
        Salmon,
        Blush,
        Rose,

        // oranges
        Rust,
        Tangerine,
        Amber,
        Gold,
        Citrus,
        Butter,

        // greens
        Olive,
        Moss,
        Fern,
        Forest,
        Sage,
        Mint,
        Pine,

        // blues
        Teal,
        Petrol,
        Aqua,
        Sky,
        Steel,
        Cobalt,
        Navy,
        
        // purples
        Indigo,
        Iris,
        Lavender,
        Plum,
        Eggplant,
        Orchid,
        Mauve,
        Mulberry,

        // earths
        Sand,
        Tan,
        Terracotta,
        Clay,
        Umber,
        Cocoa,

        // neutrals
        Pearl,
        Stone,
        Slate,
        Graphite,
    }
    impl Default for MaterialColor {
        fn default() -> Self { MaterialColor::Card }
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
                // reds
                MaterialColor::Wine => "Wine".to_string(),
                MaterialColor::Crimson => "Crimson".to_string(),
                MaterialColor::Brick => "Brick".to_string(),
                MaterialColor::Salmon => "Salmon".to_string(),
                MaterialColor::Blush => "Blush".to_string(),
                MaterialColor::Rose => "Rose".to_string(),
        
                // oranges
                MaterialColor::Rust => "Rust".to_string(),
                MaterialColor::Tangerine => "Tangerine".to_string(),
                MaterialColor::Amber => "Amber".to_string(),
                MaterialColor::Gold => "Gold".to_string(),
                MaterialColor::Citrus => "Citrus".to_string(),
                MaterialColor::Butter => "Butter".to_string(),
        
                // greens
                MaterialColor::Olive => "Olive".to_string(),
                MaterialColor::Moss => "Moss".to_string(),
                MaterialColor::Fern => "Fern".to_string(),
                MaterialColor::Forest => "Forest".to_string(),
                MaterialColor::Sage => "Sage".to_string(),
                MaterialColor::Mint => "Mint".to_string(),
                MaterialColor::Pine => "Pine".to_string(),
        
                // blues
                MaterialColor::Teal => "Teal".to_string(),
                MaterialColor::Petrol => "Petrol".to_string(),
                MaterialColor::Aqua => "Aqua".to_string(),
                MaterialColor::Sky => "Sky".to_string(),
                MaterialColor::Steel => "Steel".to_string(),
                MaterialColor::Cobalt => "Cobalt".to_string(),
                MaterialColor::Navy => "Navy".to_string(),
        
                // purples
                MaterialColor::Indigo => "Indigo".to_string(),
                MaterialColor::Iris => "Iris".to_string(),
                MaterialColor::Lavender => "Lavender".to_string(),
                MaterialColor::Plum => "Plum".to_string(),
                MaterialColor::Eggplant => "Eggplant".to_string(),
                MaterialColor::Orchid => "Orchid".to_string(),
                MaterialColor::Mauve => "Mauve".to_string(),
                MaterialColor::Mulberry => "Mulberry".to_string(),
        
                // earths
                MaterialColor::Sand => "Sand".to_string(),
                MaterialColor::Tan => "Tan".to_string(),
                MaterialColor::Terracotta => "Terracotta".to_string(),
                MaterialColor::Clay => "Clay".to_string(),
                MaterialColor::Umber => "Umber".to_string(),
                MaterialColor::Cocoa => "Cocoa".to_string(),
        
                // neutrals
                MaterialColor::Pearl => "Pearl".to_string(),
                MaterialColor::Stone => "Stone".to_string(),
                MaterialColor::Slate => "Slate".to_string(),
                MaterialColor::Graphite => "Graphite".to_string(),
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

            let lightness = match theme {
            MaterialTheme::Peach | MaterialTheme::Sunrise => { Lightness::Light }
            MaterialTheme::Midnight | MaterialTheme::DarkForest => { Lightness::Dark }
            };
            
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
                    match theme {
                        MaterialTheme::Peach      => CoreColor { a: alpha, ..CoreColor::from_hsl(040.0, 0.40, 0.55 + shadow_modifier) },
                        MaterialTheme::Sunrise    => CoreColor { a: alpha, ..CoreColor::from_hsl(022.0, 0.40, 0.55 + shadow_modifier) },
                        MaterialTheme::Midnight   => CoreColor { a: alpha, ..CoreColor::from_hsl(203.0, 0.28, 0.15 + shadow_modifier) },
                        MaterialTheme::DarkForest => CoreColor { a: alpha, ..CoreColor::from_hsl(095.0, 0.28, 0.15 + shadow_modifier) },
                    }
                }
                MaterialColor::CardHollowContent => {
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
                // reds
                MaterialColor::Wine => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.55, 0.56 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.55, 0.19 + shadow_modifier) },
                    }
                }
                MaterialColor::Crimson => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(000.0, 0.80, 0.68 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(000.0, 0.80, 0.30 + shadow_modifier) },
                    }
                }
                MaterialColor::Brick => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(007.0, 0.55, 0.60 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(007.0, 0.55, 0.26 + shadow_modifier) },
                    }
                }
                MaterialColor::Salmon => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(012.0, 1.00, 0.72 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(012.0, 1.00, 0.34 + shadow_modifier) },
                    }
                }
                MaterialColor::Blush => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(355.0, 0.55, 0.79 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(355.0, 0.55, 0.40 + shadow_modifier) },
                    }
                }
                MaterialColor::Rose => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.75, 0.71 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(345.0, 0.75, 0.33 + shadow_modifier) },
                    }
                }

                // oranges
                MaterialColor::Rust => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(018.0, 0.72, 0.57 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(018.0, 0.72, 0.24 + shadow_modifier) },
                    }
                }
                MaterialColor::Tangerine => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(025.0, 0.95, 0.66 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(025.0, 0.95, 0.33 + shadow_modifier) },
                    }
                }
                MaterialColor::Amber => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(036.0, 1.00, 0.66 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(036.0, 1.00, 0.30 + shadow_modifier) },
                    }
                }
                MaterialColor::Gold => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(047.0, 0.85, 0.62 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(047.0, 0.85, 0.29 + shadow_modifier) },
                    }
                }
                MaterialColor::Citrus => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(058.0, 0.85, 0.68 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(058.0, 0.85, 0.30 + shadow_modifier) },
                    }
                }
                MaterialColor::Butter => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(052.0, 0.75, 0.80 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(052.0, 0.75, 0.42 + shadow_modifier) },
                    }
                }

                // greens
                MaterialColor::Olive => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(068.0, 0.48, 0.52 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(068.0, 0.48, 0.21 + shadow_modifier) },
                    }
                }
                MaterialColor::Moss => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(088.0, 0.33, 0.56 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(088.0, 0.33, 0.24 + shadow_modifier) },
                    }
                }
                MaterialColor::Fern => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(105.0, 0.52, 0.66 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(105.0, 0.52, 0.29 + shadow_modifier) },
                    }
                }
                MaterialColor::Forest => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(135.0, 0.45, 0.50 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(135.0, 0.45, 0.17 + shadow_modifier) },
                    }
                }
                MaterialColor::Sage => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(130.0, 0.18, 0.67 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(130.0, 0.18, 0.33 + shadow_modifier) },
                    }
                }
                MaterialColor::Mint => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(155.0, 0.65, 0.74 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(155.0, 0.65, 0.34 + shadow_modifier) },
                    }
                }
                MaterialColor::Pine => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(165.0, 0.48, 0.48 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(165.0, 0.48, 0.16 + shadow_modifier) },
                    }
                }

                // blues
                MaterialColor::Teal => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(175.0, 0.65, 0.64 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(175.0, 0.65, 0.27 + shadow_modifier) },
                    }
                }
                MaterialColor::Petrol => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(192.0, 0.65, 0.50 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(192.0, 0.65, 0.18 + shadow_modifier) },
                    }
                }
                MaterialColor::Aqua => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(190.0, 0.70, 0.72 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(190.0, 0.70, 0.33 + shadow_modifier) },
                    }
                }
                MaterialColor::Sky => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(208.0, 0.72, 0.74 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(208.0, 0.72, 0.38 + shadow_modifier) },
                    }
                }
                MaterialColor::Steel => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(210.0, 0.25, 0.63 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(210.0, 0.25, 0.30 + shadow_modifier) },
                    }
                }
                MaterialColor::Cobalt => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(224.0, 0.75, 0.68 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(224.0, 0.75, 0.33 + shadow_modifier) },
                    }
                }
                MaterialColor::Navy => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(228.0, 0.58, 0.57 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(228.0, 0.58, 0.19 + shadow_modifier) },
                    }
                }

                // purples
                MaterialColor::Indigo => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(248.0, 0.48, 0.60 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(248.0, 0.48, 0.22 + shadow_modifier) },
                    }
                }
                MaterialColor::Iris => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(252.0, 0.75, 0.73 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(252.0, 0.75, 0.36 + shadow_modifier) },
                    }
                }
                MaterialColor::Lavender => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(270.0, 0.60, 0.78 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(270.0, 0.60, 0.42 + shadow_modifier) },
                    }
                }
                MaterialColor::Plum => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(286.0, 0.45, 0.62 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(286.0, 0.45, 0.26 + shadow_modifier) },
                    }
                }
                MaterialColor::Eggplant => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(300.0, 0.38, 0.52 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(300.0, 0.38, 0.17 + shadow_modifier) },
                    }
                }
                MaterialColor::Orchid => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(315.0, 0.60, 0.72 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(315.0, 0.60, 0.33 + shadow_modifier) },
                    }
                }
                MaterialColor::Mauve => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(325.0, 0.22, 0.66 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(325.0, 0.22, 0.32 + shadow_modifier) },
                    }
                }
                MaterialColor::Mulberry => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(325.0, 0.55, 0.55 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(325.0, 0.55, 0.21 + shadow_modifier) },
                    }
                }

                // earths
                MaterialColor::Sand => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(040.0, 0.42, 0.73 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(040.0, 0.42, 0.37 + shadow_modifier) },
                    }
                }
                MaterialColor::Tan => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(031.0, 0.42, 0.64 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(031.0, 0.42, 0.30 + shadow_modifier) },
                    }
                }
                MaterialColor::Terracotta => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(016.0, 0.52, 0.63 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(016.0, 0.52, 0.31 + shadow_modifier) },
                    }
                }
                MaterialColor::Clay => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(020.0, 0.30, 0.58 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(020.0, 0.30, 0.28 + shadow_modifier) },
                    }
                }
                MaterialColor::Umber => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(030.0, 0.45, 0.51 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(030.0, 0.45, 0.19 + shadow_modifier) },
                    }
                }
                MaterialColor::Cocoa => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(014.0, 0.35, 0.52 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(014.0, 0.35, 0.17 + shadow_modifier) },
                    }
                }

                // neutrals
                MaterialColor::Pearl => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(045.0, 0.14, 0.84 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(045.0, 0.14, 0.48 + shadow_modifier) },
                    }
                }
                MaterialColor::Stone => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(035.0, 0.09, 0.68 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(035.0, 0.09, 0.34 + shadow_modifier) },
                    }
                }
                MaterialColor::Slate => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(215.0, 0.15, 0.60 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(215.0, 0.15, 0.27 + shadow_modifier) },
                    }
                }
                MaterialColor::Graphite => {
                    match lightness {
                        Lightness::Light => CoreColor { a: alpha, ..CoreColor::from_hsl(225.0, 0.08, 0.49 + shadow_modifier) },
                        Lightness::Dark  => CoreColor { a: alpha, ..CoreColor::from_hsl(225.0, 0.08, 0.18 + shadow_modifier) },
                    }
                }
            }
        }
        
        /// Gets the list of standard colors.
        #[must_use]
        pub fn standard_colors() -> Vec<MaterialColor> {
            vec![
                // reds
                MaterialColor::Wine,
                MaterialColor::Crimson,
                MaterialColor::Brick,
                MaterialColor::Salmon,
                MaterialColor::Blush,
                MaterialColor::Rose,
        
                // oranges
                MaterialColor::Rust,
                MaterialColor::Tangerine,
                MaterialColor::Amber,
                MaterialColor::Gold,
                MaterialColor::Citrus,
                MaterialColor::Butter,
        
                // greens
                MaterialColor::Olive,
                MaterialColor::Moss,
                MaterialColor::Fern,
                MaterialColor::Forest,
                MaterialColor::Sage,
                MaterialColor::Mint,
                MaterialColor::Pine,
        
                // blues
                MaterialColor::Teal,
                MaterialColor::Petrol,
                MaterialColor::Aqua,
                MaterialColor::Sky,
                MaterialColor::Steel,
                MaterialColor::Cobalt,
                MaterialColor::Navy,
        
                // purples
                MaterialColor::Indigo,
                MaterialColor::Iris,
                MaterialColor::Lavender,
                MaterialColor::Plum,
                MaterialColor::Eggplant,
                MaterialColor::Orchid,
                MaterialColor::Mauve,
                MaterialColor::Mulberry,
        
                // earths
                MaterialColor::Sand,
                MaterialColor::Tan,
                MaterialColor::Terracotta,
                MaterialColor::Clay,
                MaterialColor::Umber,
                MaterialColor::Cocoa,
        
                // neutrals
                MaterialColor::Pearl,
                MaterialColor::Stone,
                MaterialColor::Slate,
                MaterialColor::Graphite,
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
    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    pub enum MaterialTheme {
        Peach,
        Sunrise,
        Midnight,
        DarkForest,
    }
    impl Default for MaterialTheme {
        fn default() -> Self { MaterialTheme::Midnight }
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