//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// STANDARD //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod standard {
    use beachstone_core::materials::coloring::MaterialColor;
    use beachstone_core::materials::material::{Depth, Material, MaterialStyle};
    use beachstone_core::materials::traits::AppFunctions;
    use iced::widget::text_editor::{Action, Content};
    use iced::{Color, Element, Length, Theme};
    use iced::widget::{button, container, space, text_editor, text_input};
    use crate::components::options::ButtonShape;
    use crate::components::sizing::{BorderThickness, CornerRadius, Height, Padding, TextSize, Width};
    use crate::preset::button::ButtonPreset;
    use crate::preset::panel::PanelPreset;
    use crate::preset::panel_text_editor::PanelTextEditorPreset;
    use crate::preset::panel_text_input::PanelTextInputPreset;
    use crate::tooling::IntoIcedColor;
    use crate::{components::{options::{Orientation}, sizing::{Spacing}}};

    /// Defines what a `Widget` needs to have.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub trait Widget<'a, Signal, App: AppFunctions<Signal>> {
        /// Mimics an existing widget. Please note that only formatting and styling information is copied in most situations.
        fn mimic(&self) -> Self;
        
        /// Assembles the completed widget into an `iced::Element` view object.
        fn build(self, app: &'a App) -> Element<'a, Signal>;
    }


    
    /// A standard spacing widget.
    /// Please note that these will compete for space in a layout when set to Fill when there are more than one.
    /// In a layout such as row![spacer(Fill), content, spacer(Fill)], each spacer will take 1/3 of the available space,
    /// even if the content is set to be larger than its 1/3 slice, shrinking the container.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct Spacer {
        orientation: Orientation,
        size: Spacing,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for Spacer {
        fn mimic(&self) -> Self {
            Self {
                orientation: self.orientation,
                size: self.size,
            }
        }
        
        fn build(self, _app: &'a App) -> Element<'a, Signal> {
            match self.orientation {
                Orientation::Horizontal => {
                    match self.size {
                        Spacing::Fill => { space::horizontal().into() }
                        _ => { space().width(self.size.size()).into() }
                    }
                }
                Orientation::Vertical => {
                    match self.size {
                        Spacing::Fill => { space::vertical().into() }
                        _ => { space().height(self.size.size()).into() }
                    }
                }
            }
        }
    }
    impl Spacer {
        /// Creates a basic `Spacer`.
        pub fn new(orientation: Orientation, size: Spacing) -> Spacer { Spacer { orientation, size } }
    }



    /// Adds space around a UI element.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct Pad<'a, Signal> {
        padding: Padding,
        content: Option<Element<'a, Signal>>,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for Pad<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                padding: self.padding,
                content: None,
            }
        }

        fn build(self, _app: &'a App) -> Element<'a, Signal> {
            container(self.content)
                .padding(self.padding.size())
                .into()
        }
    }
    impl<'a, Signal> Pad<'a, Signal> {
        /// Creates a basic `Pad`.
        pub fn new(padding: Padding) -> Pad<'a, Signal> { Pad { padding, content: None } }

        /// Sets the content of the `Pad`.
        pub fn content(mut self, content: Element<'a, Signal>) -> Self { self.content = Some(content); self }
    }
    
    
    
    /// A basic text UI element.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct Text {
        text: String,
        color: MaterialColor,
        size: TextSize,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for Text {
        fn mimic(&self) -> Self {
            Self {
                text: "void".to_string(),
                color: self.color,
                size: self.size,
            }
        }
        
        fn build(self, app: &'a App) -> Element<'a, Signal> {
            iced::widget::Text::new(self.text)
                .size(self.size.size())
                .style(move |_theme| {
                    iced::widget::text::Style { color: Some(self.color.materialized(Material::Plastic, Depth::Flat, false, app.material_theme()).iced()) }
                }).into()
        }
    }
    impl Text {
        /// Creates a basic `Panel`.
        pub fn new(text: &str) -> Text {
            Text {
                text: text.to_string(),
                color: MaterialColor::StrongText,
                size: TextSize::Body,
            }
        }
    
        /// Sets the color of the `Text`.
        pub fn color(mut self, color: MaterialColor) -> Self { self.color = color; self }
    
        /// Sets the size of the `Text`.
        pub fn size(mut self, size: TextSize) -> Self { self.size = size; self }
    }
    
    
    
    /// A basic rounded rectangle UI element.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct Panel<'a, Signal> {
        material: Material,
        color: MaterialColor,
        depth: Depth,
        width: Width,
        height: Height,
        corner_radius: CornerRadius,
        internal_padding: Padding,
        content: Option<Element<'a, Signal>>,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for Panel<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                material: self.material,
                color: self.color,
                depth: self.depth,
                width: self.width,
                height: self.height,
                corner_radius: self.corner_radius,
                internal_padding: self.internal_padding,
                content: None,
            }
        }
        
        fn build(self, app: &'a App) -> Element<'a, Signal> {
            // getting the internal content
            let content: Element<'a, Signal> = match self.content {
                Some(con) => con,
                None => space().width(Spacing::Nano.size()).into()
            };
    
            // building the panel
            container(
                container(content)
                    .padding(self.internal_padding.size())
                    .style(Panel::<'a, Signal>::style(app, MaterialStyle {
                        material: self.material,
                        color: self.color,
                        depth: self.depth,
                    }, self.corner_radius))
                    .width(match self.width {
                        Width::Shrink => { Length::Shrink }
                        Width::Fill => { Length::Fill }
                        _ => { Length::Fixed(self.width.size()) }
                    })
                    .height(match self.height {
                        Height::Shrink => { Length::Shrink }
                        Height::Fill => { Length::Fill }
                        _ => { Length::Fixed(self.height.size()) }
                    })
            )
            .padding(Padding::Micro.size())
            .into()
        }
    }
    impl<'a, Signal> Panel<'a, Signal> {
        /// Returns a standard rounded background style.
        fn style(app: &impl AppFunctions<Signal>, material_style: MaterialStyle, corner_radius: CornerRadius) -> impl Fn(&Theme) -> container::Style {
            move |_| container::Style {
                background: Some(
                    material_style.color.materialized(
                        material_style.material,
                        material_style.depth,
                        false,
                        app.material_theme(),
                    ).iced().into()
                ),
                
                border: iced::Border::default()
                    .rounded(corner_radius.size())
                    .width(0)
                    .color(Color::TRANSPARENT),
                
                shadow: iced::Shadow {
                    color: if material_style.casts_shadow() {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            true,
                            app.material_theme(),
                        ).iced()
                    }
                    else { Color::TRANSPARENT },
                    offset: if material_style.depth == Depth::Proud { iced::Vector::new(0.0, 4.0) } else { iced::Vector::new(0.0, -4.0) },
                    blur_radius: 0.0,
                },
                
                text_color: Some(
                    MaterialColor::primary_text().materialized(
                        material_style.material,
                        material_style.depth,
                        false,
                        app.material_theme(),
                    ).iced()
                ),
                
                snap: false,
            }
        }
    
        /// Creates a basic `Panel`.
        pub fn new() -> Panel<'a, Signal> {
            Panel {
                material: Material::Plastic,
                color: MaterialColor::CardContent,
                depth: Depth::Flat,
                width: Width::Shrink,
                height: Height::Shrink,
                corner_radius: CornerRadius::Medium,
                internal_padding: Padding::Small,
                content: None,
            }
        }
        
        /// Conforms a `Panel` to a given `PanelPreset`.
        pub fn preset(self, preset: PanelPreset) -> Self {
            let mut panel = self;
            if let Some(material) = preset.material { panel = panel.material(material) }
            if let Some(color) = preset.color { panel = panel.color(color); }
            if let Some(depth) = preset.depth { panel = panel.depth(depth) }
            if let Some(width) = preset.width { panel = panel.width(width); }
            if let Some(height) = preset.height { panel = panel.height(height); }
            if let Some(corner_radius) = preset.corner_radius { panel = panel.corner_radius(corner_radius); }
            if let Some(internal_padding) = preset.internal_padding { panel = panel.internal_padding(internal_padding); }
            panel
        }
    
        /// Sets the material of the `Panel`.
        pub fn material(mut self, material: Material) -> Self { self.material = material; self }
    
        /// Sets the color of the `Panel`.
        pub fn color(mut self, color: MaterialColor) -> Self { self.color = color; self }
    
        /// Sets the depth of the `Panel`.
        pub fn depth(mut self, depth: Depth) -> Self { self.depth = depth; self }
    
        /// Sets the width of the `Panel`.
        pub fn width(mut self, width: Width) -> Self { self.width = width; self }
    
        /// Sets the height of the `Panel`.
        pub fn height(mut self, height: Height) -> Self { self.height = height; self }
    
        /// Sets the coner radius of the `Panel`.
        pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self { self.corner_radius = corner_radius; self }
    
        /// Sets the internal padding of the `Panel`.
        pub fn internal_padding(mut self, internal_padding: Padding) -> Self { self.internal_padding = internal_padding; self }
    
        /// Sets the content of the `Panel`.
        pub fn content(mut self, content: Element<'a, Signal>) -> Self { self.content = Some(content); self }
    }
    
    
    
    /// A basic button UI component.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct Button<'a, Signal> {
        material: Material,
        color: MaterialColor,
        depth: Depth,
        shape: ButtonShape,
        is_active: bool,
        signal: Option<Signal>,
        content: Option<Element<'a, Signal>>,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for Button<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                material: self.material,
                color: self.color,
                depth: self.depth,
                shape: self.shape,
                is_active: true,
                signal: None,
                content: None,
            }
        }
        
        fn build(self, app: &'a App) -> Element<'a, Signal> {
            // getting the internal content
            let content: Element<'a, Signal> = match self.content {
                Some(con) => con,
                None => space().width(Spacing::Nano.size()).into()
            };
    
            // building the button
            let button = button(content)
                .style(Button::<'a, Signal>::style(app, MaterialStyle {
                    material: self.material,
                    color: self.color,
                    depth: self.depth,
                }))
                .padding(match self.shape {
                    ButtonShape::LowProfile => { [Padding::Micro.size(), Padding::Small.size()] }
                    ButtonShape::Minimal => { [Padding::Small.size(), Padding::Small.size()] }
                    ButtonShape::Bloated => { [Padding::Small.size(), Padding::Medium.size()] }
                    ButtonShape::Standard => { [Padding::Small.size(), Padding::Large.size()] }
                    ButtonShape::Wide => { [Padding::Small.size(), Padding::Ginormous.size()] }
                });
            
            container(
                if let Some(signal) = self.signal && self.is_active { button.on_press(signal) }
                else { button }
            )
            .padding(Padding::Micro.size())
            .into()
        }
    }
    impl<'a, Signal: 'a> Button<'a, Signal> {
        /// Returns a standard button style.
        fn style(app: &impl AppFunctions<Signal>, material_style: MaterialStyle) -> impl Fn(&Theme, button::Status) -> button::Style {
            move |_, status| button::Style {
                background: Some(match status {
                    button::Status::Active | button::Status::Hovered => {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            false,
                            app.material_theme(),
                        ).iced().into()
                    }
                    
                    button::Status::Pressed | button::Status::Disabled => {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            true,
                            app.material_theme(),
                        ).iced().into()
                    }
                }),
                
                border: iced::Border::default()
                    .rounded(CornerRadius::Medium.size())
                    .width(BorderThickness::Thin.size())
                    .color(match status {
                        button::Status::Active => {
                            material_style.color.materialized(
                                material_style.material,
                                material_style.depth,
                                false,
                                app.material_theme(),
                            ).iced()
                        }
                        
                        button::Status::Hovered | button::Status::Pressed | button::Status::Disabled=> {
                            material_style.color.materialized(
                                material_style.material,
                                material_style.depth,
                                true,
                                app.material_theme(),
                            ).iced()
                        }
                    }),
                
                shadow: iced::Shadow {
                    color: if material_style.casts_shadow() {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            true,
                            app.material_theme(),
                        ).iced()
                    }
                    else { Color::TRANSPARENT },
                    offset: if material_style.depth == Depth::Proud { iced::Vector::new(0.0, 4.0) } else { iced::Vector::new(0.0, -4.0) },
                    blur_radius: 0.0,
                },
                
                text_color: {
                    MaterialColor::StrongText.materialized(
                        material_style.material,
                        material_style.depth,
                        false,
                        app.material_theme(),
                    ).iced()
                },
                
                snap: false,
            }
        }

        /// Conforms a `Button` to a given `ButtonPreset`.
        pub fn preset(self, preset: ButtonPreset) -> Self {
            let mut button = self;
            if let Some(material) = preset.material { button = button.material(material) }
            if let Some(color) = preset.color { button = button.color(color); }
            if let Some(depth) = preset.depth { button = button.depth(depth) }
            if let Some(shape) = preset.shape { button = button.shape(shape); }
            button
        }
        
        /// Creates a basic `Button`.
        pub fn new() -> Button<'a, Signal> {
            Button {
                material: Material::Plastic,
                color: MaterialColor::CardContent,
                depth: Depth::Flat,
                shape: ButtonShape::Standard,
                is_active: true,
                signal: None,
                content: None,
            }
        }
    
        /// Sets the material of the `Button`.
        pub fn material(mut self, material: Material) -> Self { self.material = material; self }
    
        /// Sets the color of the `Button`.
        pub fn color(mut self, color: MaterialColor) -> Self { self.color = color; self }
    
        /// Sets the depth of the `Button`.
        pub fn depth(mut self, depth: Depth) -> Self { self.depth = depth; self }
    
        /// Sets the shape of the `Button`.
        pub fn shape(mut self, shape: ButtonShape) -> Self { self.shape = shape; self }
    
        /// Sets the `is_active` value of the `Button`.
        pub fn is_active(mut self, is_active: bool) -> Self { self.is_active = is_active; self }
    
        /// Sets the signal of the `Button`.
        pub fn signal(mut self, signal: Signal) -> Self { self.signal = Some(signal); self }
    
        /// Sets the content of the `Button`.
        pub fn content(mut self, content: Element<'a, Signal>) -> Self { self.content = Some(content); self }
    }


    
    /// A simple text input inside of a `Panel`.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct PanelTextInput<'a, Signal> {
        material: Material,
        color: MaterialColor,
        depth: Depth,
        width: Width,
        height: Height,
        corner_radius: CornerRadius,
        internal_padding: Padding,
        placeholder: String,
        value: String,
        on_change: Option<Box<dyn Fn(String) -> Signal + 'a>>,
        on_submit: Option<Signal>,
        can_submit: bool,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for PanelTextInput<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                material: self.material,
                color: self.color,
                depth: self.depth,
                width: self.width,
                height: self.height,
                corner_radius: self.corner_radius,
                internal_padding: self.internal_padding,
                placeholder: String::new(),
                value: String::new(),
                on_change: None,
                on_submit: None,
                can_submit: false,
            }
        }

        fn build(self, app: &'a App) -> Element<'a, Signal> {
            Panel::new()
                .material(self.material)
                .color(self.color)
                .depth(self.depth)
                .width(self.width)
                .height(self.height)
                .corner_radius(self.corner_radius)
                .internal_padding(self.internal_padding)
                .content(
                    // if the on change signal has been populated
                    if let Some(on_change_signal) = self.on_change {
                        if let Some(submit_signal) = self.on_submit && self.can_submit {
                            text_input(&self.placeholder, &self.value)
                                .style(Self::style(app, MaterialStyle { material: self.material, color: self.color, depth: self.depth }, self.corner_radius))
                                .on_input(on_change_signal)
                                .on_submit(submit_signal)
                                .into()
                        }
                        else {
                            text_input(&self.placeholder, &self.value)
                                .style(Self::style(app, MaterialStyle { material: self.material, color: self.color, depth: self.depth }, self.corner_radius))
                                .on_input(on_change_signal)
                                .into()
                        }
                    }
                    
                    // if the on change signal has NOT been populated
                    else {
                        if let Some(submit_signal) = self.on_submit && self.can_submit {
                            text_input(&self.placeholder, &self.value)
                                .style(Self::style(app, MaterialStyle { material: self.material, color: self.color, depth: self.depth }, self.corner_radius))
                                .on_submit(submit_signal)
                                .into()
                        }
                        else {
                            text_input(&self.placeholder, &self.value)
                                .style(Self::style(app, MaterialStyle { material: self.material, color: self.color, depth: self.depth }, self.corner_radius))
                                .into()
                        }
                    }
                )
                .build(app)
        }
    }
    impl<'a, Signal> PanelTextInput<'a, Signal> {
        /// Returns a standard text input style.
        fn style(app: &impl AppFunctions<Signal>, material_style: MaterialStyle, corner_radius: CornerRadius) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
            move |_, status| text_input::Style {
                background: match status {
                    text_input::Status::Active | text_input::Status::Hovered | text_input::Status::Focused { is_hovered: true | false } => {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            false,
                            app.material_theme(),
                        ).iced().into()
                    }
                    
                    text_input::Status::Disabled => {
                        MaterialColor::Unavailable.materialized(
                            material_style.material,
                            material_style.depth,
                            true,
                            app.material_theme(),
                        ).iced().into()
                    }
                },
                
                border: iced::Border::default()
                    .rounded(corner_radius.size())
                    .width(BorderThickness::Thin.size())
                    .color(match status {
                        text_input::Status::Active => {
                            material_style.color.materialized(
                                material_style.material,
                                material_style.depth,
                                false,
                                app.material_theme(),
                            ).iced()
                        }
                        
                        text_input::Status::Hovered | text_input::Status::Focused { is_hovered: true | false } | text_input::Status::Disabled => {
                            material_style.color.materialized(
                                material_style.material,
                                material_style.depth,
                                true,
                                app.material_theme(),
                            ).iced()
                        }
                    }),
                
                icon: MaterialColor::CardContent.materialized(
                    material_style.material,
                    material_style.depth,
                    false,
                    app.material_theme(),
                ).iced().into(),
                
                placeholder: MaterialColor::MediumText.materialized(Material::Plastic, Depth::Flat, true, app.material_theme()).iced(),
                
                value: MaterialColor::StrongText.materialized(Material::Plastic, Depth::Flat, false, app.material_theme()).iced(),
                
                selection: MaterialColor::accent(app.material_theme()).materialized(Material::Plastic, Depth::Flat, false, app.material_theme()).iced(),
            }
        }
        
        /// Creates a basic `PanelTextInput`.
        pub fn new() -> PanelTextInput<'a, Signal> {
            PanelTextInput {
                material: Material::Plastic,
                color: MaterialColor::CardContent,
                depth: Depth::Flat,
                width: Width::MediumField,
                height: Height::Shrink,
                corner_radius: CornerRadius::Medium,
                internal_padding: Padding::Micro,
                placeholder: String::new(),
                value: String::new(),
                on_change: None,
                on_submit: None,
                can_submit: false,
            }
        }
    
        /// Conforms a `PanelTextInput` to a given `PanelTextInputPreset`.
        pub fn preset(self, preset: PanelTextInputPreset) -> Self {
            let mut panel_text_input = self;
            if let Some(material) = preset.material { panel_text_input = panel_text_input.material(material) }
            if let Some(color) = preset.color { panel_text_input = panel_text_input.color(color) }
            if let Some(depth) = preset.depth { panel_text_input = panel_text_input.depth(depth) }
            if let Some(width) = preset.width { panel_text_input = panel_text_input.width(width) }
            if let Some(height) = preset.height { panel_text_input = panel_text_input.height(height) }
            if let Some(corner_radius) = preset.corner_radius { panel_text_input = panel_text_input.corner_radius(corner_radius) }
            if let Some(internal_padding) = preset.internal_padding { panel_text_input = panel_text_input.internal_padding(internal_padding) }
            panel_text_input
        }
        
        /// Sets the material of the `PanelTextInput`.
        pub fn material(mut self, material: Material) -> Self { self.material = material; self }
    
        /// Sets the color of the `PanelTextInput`.
        pub fn color(mut self, color: MaterialColor) -> Self { self.color = color; self }
    
        /// Sets the depth of the `PanelTextInput`.
        pub fn depth(mut self, depth: Depth) -> Self { self.depth = depth; self }
    
        /// Sets the width of the `PanelTextInput`.
        pub fn width(mut self, width: Width) -> Self { self.width = width; self }
    
        /// Sets the height of the `PanelTextInput`.
        pub fn height(mut self, height: Height) -> Self { self.height = height; self }
    
        /// Sets the coner radius of the `PanelTextInput`.
        pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self { self.corner_radius = corner_radius; self }
    
        /// Sets the internal padding of the `PanelTextInput`.
        pub fn internal_padding(mut self, internal_padding: Padding) -> Self { self.internal_padding = internal_padding; self }

        /// Sets the placeholder of the `PanelTextInput`.
        pub fn placeholder(mut self, placeholder: &str) -> Self { self.placeholder = placeholder.to_string(); self }

        /// Sets the value of the `PanelTextInput`.
        pub fn value(mut self, value: &str) -> Self { self.value = value.to_string(); self }

        /// Sets the on change signal of the `PanelTextInput`.
        pub fn on_change(mut self, on_change: impl Fn(String) -> Signal + 'a) -> Self { self.on_change = Some(Box::new(on_change)); self }

        /// Sets the on submit signal of the `PanelTextInput`.
        pub fn on_submit(mut self, on_submit: Signal) -> Self { self.on_submit = Some(on_submit); self }

        /// Sets the can submit value of the `PanelTextInput`.
        pub fn can_submit(mut self, can_submit: bool) -> Self { self.can_submit = can_submit; self }
    }



    /// A simple text editor inside of a `Panel`.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct PanelTextEditor<'a, Signal> {
        material: Material,
        color: MaterialColor,
        depth: Depth,
        width: Width,
        height: Height,
        corner_radius: CornerRadius,
        internal_padding: Padding,
        content: Option<&'a Content>,
        on_change: Option<Box<dyn Fn(Action) -> Signal + 'a>>,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for PanelTextEditor<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                material: self.material,
                color: self.color,
                depth: self.depth,
                width: self.width,
                height: self.height,
                corner_radius: self.corner_radius,
                internal_padding: self.internal_padding,
                content: None,
                on_change: None,
            }
        }

        fn build(self, app: &'a App) -> Element<'a, Signal> {
            // assuming that the content has been set
            if let Some(content) = self.content {
                Panel::new()
                    .material(self.material)
                    .color(self.color)
                    .depth(self.depth)
                    .width(self.width)
                    .height(self.height)
                    .corner_radius(self.corner_radius)
                    .internal_padding(self.internal_padding)
                    .content(
                        // if the on change signal has been populated
                        if let Some(on_change_signal) = self.on_change {
                            text_editor(content)
                                .style(Self::style(app, MaterialStyle { material: self.material, color: self.color, depth: self.depth }))
                                .on_action(on_change_signal)
                                .into()
                        }
                        
                        // if the on change signal has NOT been populated
                        else {
                            text_editor(content)
                                .style(Self::style(app, MaterialStyle { material: self.material, color: self.color, depth: self.depth }))
                                .into()
                        }
                    )
                    .build(app)
            }

            // fallback in case it is not
            else {
                Panel::new()
                    .material(self.material)
                    .color(self.color)
                    .depth(self.depth)
                    .width(self.width)
                    .height(self.height)
                    .corner_radius(self.corner_radius)
                    .internal_padding(self.internal_padding)
                    .content(
                        Text::new("NO CONTENT SET")
                            .size(TextSize::LargeHeading)
                            .build(app)
                    )
                    .build(app)
            }
        }
    }
    impl<'a, Signal> PanelTextEditor<'a, Signal> {
        /// Returns a standard text editor style.
        fn style(app: &impl AppFunctions<Signal>, material_style: MaterialStyle) -> impl Fn(&Theme, text_editor::Status) -> text_editor::Style {
            move |_, status| text_editor::Style {
                background: match status {
                    text_editor::Status::Active | text_editor::Status::Hovered | text_editor::Status::Focused { is_hovered: true | false } => {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            false,
                            app.material_theme(),
                        ).iced().into()
                    }
                    
                    text_editor::Status::Disabled => {
                        MaterialColor::Unavailable.materialized(
                            material_style.material,
                            material_style.depth,
                            true,
                            app.material_theme(),
                        ).iced().into()
                    }
                },
                
                border: iced::Border::default()
                    .rounded(CornerRadius::Medium.size())
                    .width(BorderThickness::Thin.size())
                    .color(match status {
                        text_editor::Status::Active => {
                            material_style.color.materialized(
                                material_style.material,
                                material_style.depth,
                                false,
                                app.material_theme(),
                            ).iced()
                        }
                        
                        text_editor::Status::Hovered | text_editor::Status::Focused { is_hovered: true | false } | text_editor::Status::Disabled => {
                            material_style.color.materialized(
                                material_style.material,
                                material_style.depth,
                                true,
                                app.material_theme(),
                            ).iced()
                        }
                    }),
                
                placeholder: MaterialColor::StrongText.materialized(Material::Plastic, Depth::Flat, true, app.material_theme()).iced(),
                
                value: MaterialColor::StrongText.materialized(Material::Plastic, Depth::Flat, false, app.material_theme()).iced(),
                
                selection: MaterialColor::accent(app.material_theme()).materialized(Material::Plastic, Depth::Flat, false, app.material_theme()).iced(),
            }
        }
        
        /// Creates a basic `PanelTextEditor`.
        pub fn new() -> PanelTextInput<'a, Signal> {
            PanelTextInput {
                material: Material::Plastic,
                color: MaterialColor::CardContent,
                depth: Depth::Flat,
                width: Width::MediumField,
                height: Height::Shrink,
                corner_radius: CornerRadius::Medium,
                internal_padding: Padding::Micro,
                placeholder: String::new(),
                value: String::new(),
                on_change: None,
                on_submit: None,
                can_submit: false,
            }
        }
        
        /// Conforms a `PanelTextEditor` to a given `PanelTextEditorPreset`.
        pub fn preset(self, preset: PanelTextEditorPreset) -> Self {
            let mut panel_editor_input = self;
            if let Some(material) = preset.material { panel_editor_input = panel_editor_input.material(material) }
            if let Some(color) = preset.color { panel_editor_input = panel_editor_input.color(color) }
            if let Some(depth) = preset.depth { panel_editor_input = panel_editor_input.depth(depth) }
            if let Some(width) = preset.width { panel_editor_input = panel_editor_input.width(width) }
            if let Some(height) = preset.height { panel_editor_input = panel_editor_input.height(height) }
            if let Some(corner_radius) = preset.corner_radius { panel_editor_input = panel_editor_input.corner_radius(corner_radius) }
            if let Some(internal_padding) = preset.internal_padding { panel_editor_input = panel_editor_input.internal_padding(internal_padding) }
            panel_editor_input
        }
        
        /// Sets the material of the `PanelTextEditor`.
        pub fn material(mut self, material: Material) -> Self { self.material = material; self }
    
        /// Sets the color of the `PanelTextEditor`.
        pub fn color(mut self, color: MaterialColor) -> Self { self.color = color; self }
    
        /// Sets the depth of the `PanelTextEditor`.
        pub fn depth(mut self, depth: Depth) -> Self { self.depth = depth; self }
    
        /// Sets the width of the `PanelTextEditor`.
        pub fn width(mut self, width: Width) -> Self { self.width = width; self }
    
        /// Sets the height of the `PanelTextEditor`.
        pub fn height(mut self, height: Height) -> Self { self.height = height; self }
    
        /// Sets the coner radius of the `PanelTextEditor`.
        pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self { self.corner_radius = corner_radius; self }
    
        /// Sets the internal padding of the `PanelTextEditor`.
        pub fn internal_padding(mut self, internal_padding: Padding) -> Self { self.internal_padding = internal_padding; self }

        /// Sets the content of the `PanelTextEditor`.
        pub fn content(mut self, content: &'a Content) -> Self { self.content = Some(content); self }

        /// Sets the on change signal of the `PanelTextEditor`.
        pub fn on_change(mut self, on_change: impl Fn(Action) -> Signal + 'a) -> Self { self.on_change = Some(Box::new(on_change)); self }
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// STANDARD //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//






//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// COMPOUND //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod compound {
    use beachstone_core::materials::coloring::MaterialColor;
    use beachstone_core::materials::material::{Depth, Material};
    use beachstone_core::materials::traits::{AppFunctions, PageCapsule};
    use iced::alignment::Vertical::Center;
    use iced::{Element, Length};
    use iced::widget::{column, container, stack};
    use iced::widget::row;
    use iced::widget::scrollable;
    use iced::widget::scrollable::{Direction, Scrollbar};
    use crate::components::options::ButtonShape;
    use crate::components::sizing::{CornerRadius, Height, Padding, TextSize, Width};
    use crate::preset::panel::CARD_PANEL_PRESET;
    use crate::preset::panel_scroll::PanelScrollPreset;
    use crate::preset::scroll::ScrollPreset;
    use iced_font_awesome::fa_icon_solid as icon;
    use crate::widgets::standard::{Button, Pad, Panel, Text};
    use crate::{components::{options::{Orientation}, sizing::{Spacing}}, widgets::standard::{Spacer, Widget}};

    /// Splits a the content into a `Scroll` with multiple rows/columns.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct Scroll<'a, Signal> {
        orientation: Orientation,
        leading_space: Spacing,
        trailing_space: Spacing,
        content_spacing: Spacing,
        list_gap: Spacing,
        hide_scrollbar: bool,
        content: Vec<Element<'a, Signal>>,
        count: u32,
        width: Width,
        height: Height,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for Scroll<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                orientation: self.orientation,
                leading_space: self.leading_space,
                trailing_space: self.trailing_space,
                content_spacing: self.content_spacing,
                list_gap: self.list_gap,
                hide_scrollbar: self.hide_scrollbar,
                content: Vec::new(),
                count: self.count,
                width: self.width,
                height: self.height,
            }
        }
        
        fn build(mut self, app: &'a App) -> Element<'a, Signal> {
            // creating as many lists as there are in self.count
            let mut collections: Vec<Vec<Element<'a, Signal>>> = Vec::new();
            for _ in 0..self.count { collections.push(Vec::new()); }

            // splitting self.content into the lists
            for i in 0..self.content.len() {
                for n in 0..self.count {
                    if i % self.count as usize == n as usize {
                        collections[n as usize].push(self.content.remove(0));
                        break;
                    }
                }
            }

            // adding spacing to the lists
            for n in 0..(self.count as usize) {
                // adding spacing between the elements
                let n_len = collections[n].len();
                for i in (1..n_len).rev() {
                    collections[n].insert(i, Spacer::new(self.orientation, self.content_spacing).build(app));
                }
                // adding leading and trailing space
                collections[n].insert(0, Spacer::new(self.orientation, self.leading_space).build(app));
                collections[n].push(Spacer::new(self.orientation, self.trailing_space).build(app));
            }

            // building the lists
            match self.orientation {
                // vertical scroll
                Orientation::Vertical => {
                    let columns: Vec<Element<'a, Signal>> = collections
                        .into_iter()
                        .map(|collection| column(collection).spacing(0).into())
                        .collect();
                    
                    // hidden scrollbar
                    if self.hide_scrollbar {
                        scrollable({
                            row(columns)
                            .spacing(self.list_gap.size())
                        })
                        .direction(Direction::Vertical(Scrollbar::hidden()))
                        .width(self.width.size())
                        .height(self.height.size())
                        .into()
                    }

                    // shown scrollbar
                    else {
                        scrollable({
                            row(columns)
                            .spacing(self.list_gap.size())
                        })
                        .direction(Direction::Vertical(Scrollbar::default()))
                        .width(self.width.size())
                        .height(self.height.size())
                        .into()
                    }
                }

                // horizontal scroll
                Orientation::Horizontal => {
                    let rows: Vec<Element<'a, Signal>> = collections
                        .into_iter()
                        .map(|collection| row(collection).spacing(0).into())
                        .collect();

                    // hidden scrollbar
                    if self.hide_scrollbar {
                        scrollable({
                            column(rows)
                            .spacing(self.list_gap.size())
                        })
                        .direction(Direction::Horizontal(Scrollbar::hidden()))
                        .width(self.width.size())
                        .height(self.height.size())
                        .into()
                    }

                    // shown scrollbar
                    else {
                        scrollable({
                            column(rows)
                            .spacing(self.list_gap.size())
                        })
                        .direction(Direction::Horizontal(Scrollbar::default()))
                        .width(self.width.size())
                        .height(self.height.size())
                        .into()
                    }
                }
            }
        }
    }
    impl<'a, Signal> Scroll<'a, Signal> {
        /// Creates a basic `Scroll`.
        pub fn new() -> Scroll<'a, Signal> {
            Self {
                orientation: Orientation::Vertical,
                leading_space: Spacing::Small,
                trailing_space: Spacing::Small,
                content_spacing: Spacing::Small,
                list_gap: Spacing::Small,
                hide_scrollbar: false,
                content: Vec::new(),
                count: 1,
                width: Width::Fill,
                height: Height::Fill
            }
        }

        /// Conforms a `Scroll` to a given `ScrollPreset`.
        pub fn preset(self, preset: ScrollPreset) -> Self {
            let mut scroll = self;
            if let Some(orientation) = preset.orientation { scroll = scroll.orientation(orientation) }
            if let Some(leading_space) = preset.leading_space { scroll = scroll.leading_space(leading_space) }
            if let Some(trailing_space) = preset.trailing_space { scroll = scroll.trailing_space(trailing_space) }
            if let Some(content_spacing) = preset.content_spacing { scroll = scroll.content_spacing(content_spacing) }
            if let Some(list_gap) = preset.list_gap { scroll = scroll.list_gap(list_gap) }
            if let Some(hide_scrollbar) = preset.hide_scrollbar { scroll = scroll.hide_scrollbar(hide_scrollbar) }
            if let Some(count) = preset.count { scroll = scroll.count(count) }
            if let Some(width) = preset.width { scroll = scroll.width(width) }
            if let Some(height) = preset.height { scroll = scroll.height(height) }
            scroll
        }

        /// Sets the orientation of the `Scroll`.
        pub fn orientation(mut self, orientation: Orientation) -> Self { self.orientation = orientation; self }

        /// Sets the leading space of the `Scroll`.
        pub fn leading_space(mut self, leading_space: Spacing) -> Self { self.leading_space = leading_space; self }

        /// Sets the trailing space of the `Scroll`.
        pub fn trailing_space(mut self, trailing_space: Spacing) -> Self { self.trailing_space = trailing_space; self }

        /// Sets the leading and trailing space of the `Scroll`.
        pub fn leading_trailing_space(self, space: Spacing) -> Self { self.leading_space(space).trailing_space(space) }

        /// Sets the content spacing of the `Scroll`.
        pub fn content_spacing(mut self, content_spacing: Spacing) -> Self { self.content_spacing = content_spacing; self }

        /// Sets the list gap of the `Scroll`.
        pub fn list_gap(mut self, list_gap: Spacing) -> Self { self.list_gap = list_gap; self }

        /// Sets the `hide_scrollbar` value of the `Scroll`.
        pub fn hide_scrollbar(mut self, hide_scrollbar: bool) -> Self { self.hide_scrollbar = hide_scrollbar; self }

        /// Sets the content of the `Scroll`.
        pub fn content(mut self, content: Vec<Element<'a, Signal>>) -> Self { self.content = content; self }

        /// Sets the count of the `Scroll`.
        pub fn count(mut self, count: u32) -> Self { self.count = count; self }
        
        /// Sets the width of the `Scroll`.
        pub fn width(mut self, width: Width) -> Self { self.width = width; self }
    
        /// Sets the height of the `Scroll`.
        pub fn height(mut self, height: Height) -> Self { self.height = height; self }
    
    }



    /// A simpler way to make a `Scroll` nested in a `Panel`
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct PanelScroll<'a, Signal> {
        orientation: Orientation,
        leading_space: Spacing,
        trailing_space: Spacing,
        content_spacing: Spacing,
        list_gap: Spacing,
        cross_leading_space: Spacing,
        cross_trailing_space: Spacing,
        hide_scrollbar: bool,
        content: Vec<Element<'a, Signal>>,
        count: u32,
        panel_material: Material,
        panel_color: MaterialColor,
        panel_depth: Depth,
        panel_width: Width,
        panel_height: Height,
        panel_corner_radius: CornerRadius,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for PanelScroll<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                orientation: self.orientation,
                leading_space: self.leading_space,
                trailing_space: self.trailing_space,
                content_spacing: self.content_spacing,
                list_gap: self.list_gap,
                cross_leading_space: self.cross_leading_space,
                cross_trailing_space: self.cross_trailing_space,
                hide_scrollbar: self.hide_scrollbar,
                content: Vec::new(),
                count: self.count,
                panel_material: self.panel_material,
                panel_color: self.panel_color,
                panel_depth: self.panel_depth,
                panel_width: self.panel_width,
                panel_height: self.panel_height,
                panel_corner_radius: self.panel_corner_radius,
            }
        }

        fn build(self, app: &'a App) -> Element<'a, Signal> {
            Panel::new()
                .material(self.panel_material)
                .color(self.panel_color)
                .depth(self.panel_depth)
                .width(self.panel_width)
                .height(self.panel_height)
                .corner_radius(self.panel_corner_radius)
                .internal_padding(Padding::None)
                .content({
                    let scroll = Scroll::new()
                        .orientation(self.orientation)
                        .leading_space(self.leading_space)
                        .trailing_space(self.trailing_space)
                        .content_spacing(self.content_spacing)
                        .list_gap(self.list_gap)
                        .hide_scrollbar(self.hide_scrollbar)
                        .content(self.content)
                        .count(self.count)
                        .build(app);
                    
                    match self.orientation {
                        Orientation::Vertical => {
                            row![
                                Spacer::new(Orientation::Horizontal, self.cross_leading_space).build(app),
                                scroll,
                                Spacer::new(Orientation::Horizontal, self.cross_trailing_space).build(app),
                            ]
                            .spacing(0)
                            .into()
                        }

                        Orientation::Horizontal => {
                            column![
                                Spacer::new(Orientation::Vertical, self.cross_leading_space).build(app),
                                scroll,
                                Spacer::new(Orientation::Vertical, self.cross_trailing_space).build(app),
                            ]
                            .spacing(0)
                            .into()
                        }
                    }
                })
                .build(app)
        }
    }
    impl<'a, Signal> PanelScroll<'a, Signal> {
        /// Creates a basic `PanelScroll`.
        pub fn new() -> PanelScroll<'a, Signal> {
            Self {
                orientation: Orientation::Vertical,
                leading_space: Spacing::Small,
                trailing_space: Spacing::Small,
                content_spacing: Spacing::Small,
                list_gap: Spacing::Small,
                cross_leading_space: Spacing::Small,
                cross_trailing_space: Spacing::Small,
                hide_scrollbar: false,
                content: Vec::new(),
                count: 1,
                panel_material: Material::Plastic,
                panel_color: MaterialColor::CardHollow,
                panel_depth: Depth::Recessed,
                panel_width: Width::MediumCard,
                panel_height: Height::MediumCard,
                panel_corner_radius: CornerRadius::Medium,
            }
        }

        /// Conforms a `PanelScroll` to a given `PanelScrollPreset`.
        pub fn preset(self, preset: PanelScrollPreset) -> Self {
            let mut panel_scroll = self;
            if let Some(orientation) = preset.orientation { panel_scroll = panel_scroll.orientation(orientation) }
            if let Some(leading_space) = preset.leading_space { panel_scroll = panel_scroll.leading_space(leading_space) }
            if let Some(trailing_space) = preset.trailing_space { panel_scroll = panel_scroll.trailing_space(trailing_space) }
            if let Some(content_spacing) = preset.content_spacing { panel_scroll = panel_scroll.content_spacing(content_spacing) }
            if let Some(list_gap) = preset.list_gap { panel_scroll = panel_scroll.list_gap(list_gap) }
            if let Some(cross_leading_space) = preset.cross_leading_space { panel_scroll = panel_scroll.cross_leading_space(cross_leading_space) }
            if let Some(cross_trailing_space) = preset.cross_trailing_space { panel_scroll = panel_scroll.cross_trailing_space(cross_trailing_space) }
            if let Some(hide_scrollbar) = preset.hide_scrollbar { panel_scroll = panel_scroll.hide_scrollbar(hide_scrollbar) }
            if let Some(count) = preset.count { panel_scroll = panel_scroll.count(count) }
            if let Some(panel_material) = preset.panel_material { panel_scroll = panel_scroll.panel_material(panel_material) }
            if let Some(panel_color) = preset.panel_color { panel_scroll = panel_scroll.panel_color(panel_color) }
            if let Some(panel_depth) = preset.panel_depth { panel_scroll = panel_scroll.panel_depth(panel_depth) }
            if let Some(panel_width) = preset.panel_width { panel_scroll = panel_scroll.panel_width(panel_width) }
            if let Some(panel_height) = preset.panel_height { panel_scroll = panel_scroll.panel_height(panel_height) }
            if let Some(panel_corner_radius) = preset.panel_corner_radius { panel_scroll = panel_scroll.panel_corner_radius(panel_corner_radius) }
            panel_scroll
        }

        /// Sets the orientation of the `PanelScroll`.
        pub fn orientation(mut self, orientation: Orientation) -> Self { self.orientation = orientation; self }

        /// Sets the leading space of the `PanelScroll`.
        pub fn leading_space(mut self, leading_space: Spacing) -> Self { self.leading_space = leading_space; self }

        /// Sets the trailing space of the `PanelScroll`.
        pub fn trailing_space(mut self, trailing_space: Spacing) -> Self { self.trailing_space = trailing_space; self }

        /// Sets the leading and trailing space of the `PanelScroll`.
        pub fn leading_trailing_space(self, space: Spacing) -> Self { self.leading_space(space).trailing_space(space) }

        /// Sets the content spacing of the `PanelScroll`.
        pub fn content_spacing(mut self, content_spacing: Spacing) -> Self { self.content_spacing = content_spacing; self }

        /// Sets the list gap of the `PanelScroll`.
        pub fn list_gap(mut self, list_gap: Spacing) -> Self { self.list_gap = list_gap; self }

        /// Sets the cross leading space of the `PanelScroll`.
        pub fn cross_leading_space(mut self, cross_leading_space: Spacing) -> Self { self.cross_leading_space = cross_leading_space; self }

        /// Sets the cross trailing space of the `PanelScroll`.
        pub fn cross_trailing_space(mut self, cross_trailing_space: Spacing) -> Self { self.cross_trailing_space = cross_trailing_space; self }

        /// Sets the cross leading and trailing space of the `PanelScroll`.
        pub fn cross_leading_trailing_space(self, space: Spacing) -> Self { self.cross_leading_space(space).cross_trailing_space(space) }

        /// Sets the `hide_scrollbar` value of the `PanelScroll`.
        pub fn hide_scrollbar(mut self, hide_scrollbar: bool) -> Self { self.hide_scrollbar = hide_scrollbar; self }

        /// Sets the content of the `PanelScroll`.
        pub fn content(mut self, content: Vec<Element<'a, Signal>>) -> Self { self.content = content; self }

        /// Sets the count of the `PanelScroll`.
        pub fn count(mut self, count: u32) -> Self { self.count = count; self }

        /// Sets the panel material of the `PanelScroll`.
        pub fn panel_material(mut self, panel_material: Material) -> Self { self.panel_material = panel_material; self }

        /// Sets the panel color of the `PanelScroll`.
        pub fn panel_color(mut self, panel_color: MaterialColor) -> Self { self.panel_color = panel_color; self }

        /// Sets the panel depth of the `PanelScroll`.
        pub fn panel_depth(mut self, panel_depth: Depth) -> Self { self.panel_depth = panel_depth; self }

        /// Sets the panel width of the `PanelScroll`.
        pub fn panel_width(mut self, panel_width: Width) -> Self { self.panel_width = panel_width; self }

        /// Sets the panel height of the `PanelScroll`.
        pub fn panel_height(mut self, panel_height: Height) -> Self { self.panel_height = panel_height; self }

        /// Sets the panel corner radius of the `PanelScroll`.
        pub fn panel_corner_radius(mut self, panel_corner_radius: CornerRadius) -> Self { self.panel_corner_radius = panel_corner_radius; self }
    }



    /// A simple page header.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct BasicPageHeader<'a, Signal> {
        additional_content: Vec<Element<'a, Signal>>,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for BasicPageHeader<'a, Signal> {
        fn mimic(&self) -> Self { Self { additional_content: Vec::new() } }

        fn build(self, app: &'a App) -> Element<'a, Signal> {
            let mut positioned_addition_content = self.additional_content;
            positioned_addition_content.insert(0, Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app));

            Pad::new(Padding::Micro).content(
                Panel::new()
                    .material(Material::Acrylic)
                    .width(Width::Fill)
                    .color(MaterialColor::Card)
                    .depth(Depth::Proud)
                    .internal_padding(Padding::Small)
                    .content({
                        // this holds the title and the additional content all within the main header background bar
                        stack![
                            // additional content
                            container(
                                row(positioned_addition_content)
                                .align_y(Center)
                                .spacing(Spacing::Large.size())
                            )
                            .height(Length::Fill)
                            .align_y(Center),
        
                            // main content
                            container(
                                row![
                                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
        
                                    Panel::new()
                                        .material(Material::Plastic)
                                        .width(Width::Shrink)
                                        .color(MaterialColor::CardContent)
                                        .depth(Depth::Proud)
                                        .internal_padding(Padding::Small)
                                        .content({
                                            row![
                                                Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                                                icon(&app.current_page_capsule().icon),
                                                Spacer::new(Orientation::Horizontal, Spacing::Small).build(app),
                                                Text::new(&app.current_page_capsule().name)
                                                    .size(TextSize::LargeHeading)
                                                    .build(app),
                                                Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                                            ]
                                            .align_y(Center)
                                            .spacing(Spacing::None.size())
                                            .into()
                                        })
                                        .build(app),
        
                                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                                ]
                                .align_y(Center)
                                .spacing(Spacing::Large.size())
                            )
                            .height(Length::Fill)
                            .align_y(Center),
                        ]
                        .into()
                    })
                    .build(app)
            )
            .build(app)
        }
    }
    impl<'a, Signal> BasicPageHeader<'a, Signal> {
        /// Creates a basic `BasicPageHeader`.
        pub fn new() -> BasicPageHeader<'a, Signal> { BasicPageHeader { additional_content: Vec::new() } }
        
        /// Sets the additional content of the `BasicPageHeader`.
        pub fn additional_content(mut self, additional_content: Vec<Element<'a, Signal>>) -> Self { self.additional_content = additional_content; self }

    }


    
    /// A simple navigation side panel.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub struct BasicNavigationPanel {
        include_header_space: bool,
    }
    impl<'a, Signal: 'a + Clone, App: AppFunctions<Signal>> Widget<'a, Signal, App> for BasicNavigationPanel {
        fn mimic(&self) -> Self {
            Self {
                include_header_space: self.include_header_space,
            }
        }

        fn build(self, app: &'a App) -> Element<'a, Signal> {
            // if header space is being included
            if self.include_header_space {
                column![
                    Spacer::new(Orientation::Vertical, Spacing::BasicHeader).build(app),
                    
                    Pad::new(Padding::Micro).content(
                        Panel::new()
                            .preset(CARD_PANEL_PRESET)
                            .width(Width::Shrink)
                            .height(Height::Fill)
                            .internal_padding(Padding::Small)
                            .content(
                                column(BasicNavigationPanel::page_pointers(app))
                                .spacing(Spacing::Small.size())
                                .into()
                            )
                            .build(app),
                    )
                    .build(app)
                ]
                .spacing(0)
                .into()
            }

            // if there is no header space being included
            else {
                Pad::new(Padding::Micro).content(
                    Panel::new()
                        .preset(CARD_PANEL_PRESET)
                        .width(Width::Shrink)
                        .height(Height::Fill)
                        .internal_padding(Padding::Small)
                        .content(
                            column(BasicNavigationPanel::page_pointers(app))
                            .spacing(Spacing::Small.size())
                            .into()
                        )
                        .build(app),
                )
                .build(app)
            }
        }
    }
    impl BasicNavigationPanel {
        /// A button that navigates to a specific page.
        #[must_use]
        fn page_pointer<'a, Signal: 'a + Clone, App: AppFunctions<Signal>>(app: &'a App, page_capsule: PageCapsule<Signal>, is_active: bool) -> Element<'a, Signal> {
            let is_selected = page_capsule.name == app.current_page_capsule().name;
            let color = if is_selected { MaterialColor::accent(app.material_theme()) } else { MaterialColor::CardContent };
    
            Button::new()
                .material(Material::Plastic)
                .depth(Depth::Proud)
                .color(color)
                .shape(ButtonShape::Wide)
                .is_active(is_active)
                .signal(page_capsule.navigate_signal)
                .content(
                    row![
                        icon(&page_capsule.icon),
                        Text::new(&page_capsule.name)
                            .size(TextSize::Interactable)
                            .color(MaterialColor::StrongText)
                            .build(app),
                    ]
                    .spacing(Spacing::Large.size())
                    .into(),
                )
                .build(app)
        }
        
        /// All page pointers.
        #[must_use]
        fn page_pointers<'a, Signal: 'a + Clone, App: AppFunctions<Signal>>(app: &'a App) -> Vec<Element<'a, Signal>> {
            let standard_page_capsules = app.standard_page_capsules();
            let developer_mode_page_capsules = app.developer_mode_page_capsules();
    
            let pages = if app.developer_mode() {
                let mut combined = standard_page_capsules.clone();
                combined.extend(developer_mode_page_capsules);
                combined
            }
            else {
                standard_page_capsules
            };
            
            let page_pionters: Vec<_> = pages
                .into_iter()
                .map(|page| BasicNavigationPanel::page_pointer(app, page, true))
                .collect();
            page_pionters
        }
        
        /// Creates a basic `BasicNavigationPanel`.
        pub fn new() -> BasicNavigationPanel {
            Self {
                include_header_space: false,
            }
        }

        /// Sets the include header space value of the `BasicNavigationPanel`.
        pub fn include_header_space(mut self, include_header_space: bool) -> Self { self.include_header_space = include_header_space; self }
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// COMPOUND //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//