//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// OPTIONS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod options {
    /// Allows choosing between two general forward and backward directions (advance and recede).
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Direction {
        Advance,
        Recede,
    }
    
    /// Allows custom `Widget`s to use horizontal or vertical orientation.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Orientation {
        Horizontal,
        Vertical,
    }
    
    /// Allows custom buttons to follow a predefined shape.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum ButtonShape {
        LowProfile,
        Minimal,
        Bloated,
        Standard,
        Wide,
    }
    
    /// The different modes that a date picker can be in.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum DatePickerMode {
        Hidden,
        ShowingDaysInMonth,
        ShowingMonthsInYear,
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// OPTIONS //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//






//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// SIZING //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod sizing {
    /// Allows `Widget`s to be sized with a single size object instead of with separate `Width` and `Height` parameters.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Size {
        pub width: Width,
        pub height: Height,
    }
    
    /// Allows custom `Widget`s to use standardized widths.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Width {
        Shrink,
        Fill,
        NanoCard,
        MicroCard,
        SmallCard,
        MediumCard,
        LargeCard,
        GinormousCard,
        MicroField,
        SmallField,
        MediumField,
        LargeField,
        Other(f32),
    }
    impl Width {
        /// Gets the `Width` as an `f32`.
        #[must_use]
        pub fn size(&self) -> f32 {
            match self {
                Width::Shrink | Width::Fill => { 1.0 }
                Width::NanoCard => { 100.0 }
                Width::MicroCard => { 175.0 }
                Width::SmallCard => { 350.0 }
                Width::MediumCard => { 550.0 }
                Width::LargeCard => { 750.0 }
                Width::GinormousCard => { 1000.0 }
                Width::MicroField => { Width::MicroCard.size() - (Padding::Medium.size() * 2.0) }
                Width::SmallField => { Width::SmallCard.size() - (Padding::Medium.size() * 2.0) }
                Width::MediumField => { Width::MediumCard.size() - (Padding::Medium.size() * 2.0) }
                Width::LargeField => { Width::LargeCard.size() - (Padding::Medium.size() * 2.0) }
                Width::Other(size) => { *size }
            }
        }
    }
    
    /// Allows custom `Widget`s to use standardized heights.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Height {
        Shrink,
        Fill,
        NanoCard,
        MicroCard,
        SmallCard,
        MediumCard,
        LargeCard,
        GinormousCard,
        BasicHeader,
        Other(f32),
    }
    impl Height {
        /// Gets the `Height` as an `f32`.
        #[must_use]
        pub fn size(&self) -> f32 {
            match self {
                Height::Shrink | Height::Fill => { 1.0 }
                Height::NanoCard => { 60.0 }
                Height::MicroCard => { 100.0 }
                Height::SmallCard => { 200.0 }
                Height::MediumCard => { 350.0 }
                Height::LargeCard => { 500.0 }
                Height::GinormousCard => { 700.0 }
                Height::BasicHeader => { 80.0 }
                Height::Other(size) => { *size }
            }
        }
    }
    
    /// Allows custom `Widget`s to use standardized padding.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Padding {
        None,
        Nano,
        Micro,
        Small,
        Medium,
        Large,
        Ginormous,
        Other(f32)
    }
    impl Padding {
        /// Gets the `Padding` as an `f32`.
        #[must_use]
        pub fn size(&self) -> f32 {
            match self {
                Padding::None => { 0.0 }
                Padding::Nano => { 2.0 }
                Padding::Micro => { 4.0 }
                Padding::Small => { 8.0 }
                Padding::Medium => { 16.0 }
                Padding::Large => { 24.0 }
                Padding::Ginormous => { 36.0 }
                Padding::Other(size) => { *size }
            }
        }
    }
    
    /// Allows custom spacing between `Widget`s.
    /// This mirrors `Padding`, but in a more fitting format.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Spacing {
        Fill,
        None,
        Nano,
        Micro,
        Small,
        Medium,
        Large,
        Ginormous,
        BasicHeader,
        Other(f32),
    }
    impl Spacing {
        /// Gets the `Spacing` as an `f32`.
        #[must_use]
        pub fn size(&self) -> f32 {
            match self {
                Spacing::Fill | Spacing::None => { Padding::None.size() }
                Spacing::Nano => { Padding::Nano.size() }
                Spacing::Micro => { Padding::Micro.size() }
                Spacing::Small => { Padding::Small.size() }
                Spacing::Medium => { Padding::Medium.size() }
                Spacing::Large => { Padding::Large.size() }
                Spacing::Ginormous => { Padding::Ginormous.size() }
                Spacing::BasicHeader => { Height::BasicHeader.size() + (Padding::Small.size() * 2.0) }
                Spacing::Other(size) => { Padding::Other(*size).size() }
            }
        }
    }
    
    /// Allows custom `Widget`s to use standardized border thicknesses.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum BorderThickness {
        Disabled,
        Thin,
        Standard,
        Thick,
    }
    impl BorderThickness {
        /// Gets the `BorderThickness` as an `f32`.
        #[must_use]
        pub fn size(&self) -> f32 {
            match self {
                BorderThickness::Disabled => { 0.0 }
                BorderThickness::Thin => { 2.0 }
                BorderThickness::Standard => { 4.0 }
                BorderThickness::Thick => { 6.0 }
            }
        }
    }
    
    /// Allows custom `Widget`s to use standardized corner radius sizes.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum CornerRadius {
        Small,
        Medium,
        Large,
    }
    impl CornerRadius {
        /// Gets the `CornerRadius` as an `f32`.
        #[must_use]
        pub fn size(&self) -> f32 {
            match self {
                CornerRadius::Small => { 8.0 }
                CornerRadius::Medium => { 12.0 }
                CornerRadius::Large => { 16.0 }
            }
        }
    }
    
    /// Allows custom text `Widget`s to use standardized text sizes.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum TextSize {
        Footnote,
        Body,
        SmallHeading,
        LargeHeading,
        Interactable,
        Custom(f32),
    }
    impl TextSize {
        /// Gets the `TextSize` as an `f32`.
        #[must_use]
        pub fn size(&self) -> f32 {
            match self {
                TextSize::Footnote => { 14.0 }
                TextSize::Body => { 16.0 }
                TextSize::SmallHeading => { 20.0 }
                TextSize::LargeHeading => { 28.0 }
                TextSize::Interactable => { 18.0 }
                TextSize::Custom(size) => { *size }
            }
        }
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// SIZING //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//