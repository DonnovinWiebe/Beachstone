pub mod panel {
    use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material}};
    use crate::components::sizing::{CornerRadius, Height, Padding, Width};

    /// Defines a preset for `Panel`s.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PanelPreset {
        pub material: Option<Material>,
        pub color: Option<MaterialColor>,
        pub depth: Option<Depth>,
        pub width: Option<Width>,
        pub height: Option<Height>,
        pub corner_radius: Option<CornerRadius>,
        pub internal_padding: Option<Padding>,
    }

    pub const CARD_PANEL_PRESET: PanelPreset = PanelPreset {
        material: Some(Material::Plastic),
        color: Some(MaterialColor::Card),
        depth: Some(Depth::Proud),
        width: None,
        height: None,
        corner_radius: None,
        internal_padding: None,
    };

    pub const RECESSED_PANEL_PRESET: PanelPreset = PanelPreset {
        material: Some(Material::Plastic),
        color: Some(MaterialColor::CardHollow),
        depth: Some(Depth::Recessed),
        width: None,
        height: None,
        corner_radius: None,
        internal_padding: None,
    };
}



pub mod button {
    use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material}};
    use crate::components::options::ButtonShape;

    /// Defines a preset for `Button`s.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct ButtonPreset {
        pub material: Option<Material>,
        pub color: Option<MaterialColor>,
        pub depth: Option<Depth>,
        pub shape: Option<ButtonShape>,
    }

    pub const CARD_BUTTON_PRESET: ButtonPreset = ButtonPreset {
        material: Some(Material::Plastic),
        color: Some(MaterialColor::Card),
        depth: Some(Depth::Proud),
        shape: None,
    };
}