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



pub mod scroll {
    use crate::components::{options::Orientation, sizing::{Height, Spacing, Width}};
    
    /// Defines a preset for `Scroll`s.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct ScrollPreset {
        pub orientation: Option<Orientation>,
        pub leading_space: Option<Spacing>,
        pub trailing_space: Option<Spacing>,
        pub content_spacing: Option<Spacing>,
        pub list_gap: Option<Spacing>,
        pub hide_scrollbar: Option<bool>,
        pub count: Option<u32>,
        pub width: Option<Width>,
        pub height: Option<Height>,
    }
}



pub mod panel_scroll {
    use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material}};
    use crate::components::{options::Orientation, sizing::{CornerRadius, Height, Spacing, Width}};

    /// Defines a preset for `PanelScroll`s.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PanelScrollPreset {
        pub orientation: Option<Orientation>,
        pub leading_space: Option<Spacing>,
        pub trailing_space: Option<Spacing>,
        pub content_spacing: Option<Spacing>,
        pub list_gap: Option<Spacing>,
        pub cross_leading_space: Option<Spacing>,
        pub cross_trailing_space: Option<Spacing>,
        pub hide_scrollbar: Option<bool>,
        pub count: Option<u32>,
        pub panel_material: Option<Material>,
        pub panel_color: Option<MaterialColor>,
        pub panel_depth: Option<Depth>,
        pub panel_width: Option<Width>,
        pub panel_height: Option<Height>,
        pub panel_corner_radius: Option<CornerRadius>,
    }

    pub const RECESSED_PANEL_SCROLL_PRESET: PanelScrollPreset = PanelScrollPreset {
        orientation: None,
        leading_space: None,
        trailing_space: None,
        content_spacing: None,
        list_gap: None,
        cross_leading_space: None,
        cross_trailing_space: None,
        hide_scrollbar: None,
        count: None,
        panel_material: Some(Material::Plastic),
        panel_color: Some(MaterialColor::CardHollow),
        panel_depth: Some(Depth::Recessed),
        panel_width: None,
        panel_height: None,
        panel_corner_radius: None,
    };
}



pub mod panel_text_input {
    use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material}};
    use crate::components::sizing::{CornerRadius, Height, Padding, Width};
    
    /// Defines a preset for `PanelTextInput`s.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PanelTextInputPreset {
        pub material: Option<Material>,
        pub color: Option<MaterialColor>,
        pub depth: Option<Depth>,
        pub width: Option<Width>,
        pub height: Option<Height>,
        pub corner_radius: Option<CornerRadius>,
        pub internal_padding: Option<Padding>,
    }

    pub const CARD_PANEL_TEXT_INPUT_PRESET: PanelTextInputPreset = PanelTextInputPreset {
        material: Some(Material::Plastic),
        color: Some(MaterialColor::Card),
        depth: Some(Depth::Proud),
        width: None,
        height: None,
        corner_radius: None,
        internal_padding: None,
    };
}



pub mod panel_text_editor {
    use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material}};
    use crate::components::sizing::{CornerRadius, Height, Padding, Width};
    
    /// Defines a preset for `PanelTextInput`s.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct PanelTextEditorPreset {
        pub material: Option<Material>,
        pub color: Option<MaterialColor>,
        pub depth: Option<Depth>,
        pub width: Option<Width>,
        pub height: Option<Height>,
        pub corner_radius: Option<CornerRadius>,
        pub internal_padding: Option<Padding>,
    }

    pub const CARD_PANEL_TEXT_EDITOR_PRESET: PanelTextEditorPreset = PanelTextEditorPreset {
        material: Some(Material::Plastic),
        color: Some(MaterialColor::Card),
        depth: Some(Depth::Proud),
        width: None,
        height: None,
        corner_radius: None,
        internal_padding: None,
    };
}