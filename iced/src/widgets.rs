//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// STANDARD //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod standard {
    use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material, MaterialStyle}, traits::ThemeProvider};
    use iced::{Color, Element, Length, Theme, widget::{button, container, space}};
    use crate::{components::{options::{ButtonShape, Orientation}, sizing::{BorderThickness, CornerRadius, Height, Padding, Spacing, TextSize, Width}}, tooling::IntoIcedColor};
    
    /// Defines what a `Widget` needs to have.
    #[must_use = "Widgets do nothing unless added to the view."]
    pub trait Widget<'a, Signal, App: ThemeProvider> {
        /// Mimics an existing widget. Please note that only formatting and styling information is copied in most situations.
        fn mimic(&self) -> Self;
        /// Assembles the completed widget into an `iced::Element` view object.
        fn build(self, app: &'a App) -> Element<'a, Signal>;
    }


    
    /// A standard spacing widget.
    /// Please note that these will compete for space in a layout when set to Fill when there are more than one.
    /// In a layout such as row![spacer(Fill), content, spacer(Fill)], each spacer will take 1/3 of the available space,
    /// even if the content is set to be larger than its 1/3 slice, shrinking the container.
    pub struct Spacer {
        orientation: Orientation,
        size: Spacing,
    }
    impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for Spacer {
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
    
    
    
    /// A basic text UI element.
    pub struct Text {
        text: String,
        color: MaterialColor,
        size: TextSize,
    }
    // gives widget functionality to the text
    impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for Text {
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
        // constructing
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
    impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for Panel<'a, Signal> {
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
        // tools
        /// Returns a standard rounded background style.
        fn style(app: &impl ThemeProvider, material_style: MaterialStyle, corner_radius: CornerRadius) -> impl Fn(&Theme) -> container::Style {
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
    
    
    
        // constructing
        /// Creates a basic `Panel`.
        pub fn new() -> Panel<'a, Signal> {
            Panel {
                material: Material::Plastic,
                color: MaterialColor::CardContent,
                depth: Depth::Flat,
                width: Width::Shrink,
                height: Height::Shrink,
                corner_radius: CornerRadius::Medium,
                internal_padding: Padding::Medium,
                content: None,
            }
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
    impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for Button<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                material: self.material,
                color: self.color,
                depth: self.depth,
                shape: self.shape,
                is_active: self.is_active,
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
        // tools
        /// Returns a standard button style.
        fn style(app: &impl ThemeProvider, material_style: MaterialStyle) -> impl Fn(&Theme, button::Status) -> button::Style {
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
    
    
    
        // constructing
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
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// STANDARD //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//






//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// COMPOUND //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//
pub mod compound {
    use beachstone_core::materials::{traits::ThemeProvider};
    use iced::{Element};
    use iced::widget::column;
    use iced::widget::row;
    use iced::widget::scrollable;
    use iced::widget::scrollable::{Direction, Scrollbar};
    use crate::{components::{options::{Orientation}, sizing::{Spacing}}, widgets::standard::{Spacer, Widget}};
    
    /// A general scrolling UI component.
    pub struct Scroll<'a, Signal> {
        orientation: Orientation,
        leading_space: Spacing,
        trailing_space: Spacing,
        content_spacing: Spacing,
        hide_scrollbar: bool,
        content: Vec<Element<'a, Signal>>,
    }
    impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for Scroll<'a, Signal> {
        fn mimic(&self) -> Self {
            Self {
                orientation: self.orientation,
                leading_space: self.leading_space,
                trailing_space: self.trailing_space,
                content_spacing: self.content_spacing,
                hide_scrollbar: self.hide_scrollbar,
                content: Vec::new(),
            }
        }
        
        fn build(self, app: &'a App) -> Element<'a, Signal> {
            ComplexScroll::new()
                .orientation(self.orientation)
                .leading_space(self.leading_space)
                .trailing_space(self.trailing_space)
                .content_spacing(self.content_spacing)
                .hide_scrollbar(self.hide_scrollbar)
                .content(self.content)
                .build(app)
        }
    }
    impl<'a, Signal> Scroll<'a, Signal> {
        /// Creates a basic `Scroll`.
        pub fn new() -> Self {
            Self {
                orientation: Orientation::Vertical,
                leading_space: Spacing::Small,
                trailing_space: Spacing::Small,
                content_spacing: Spacing::Small,
                hide_scrollbar: false,
                content: Vec::new(),
            }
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

        /// Sets the `hide_scrollbar` value of the `Scroll`.
        pub fn hide_scrollbar(mut self, hide_scrollbar: bool) -> Self { self.hide_scrollbar = hide_scrollbar; self }

        /// Sets the content of the `Scroll`.
        pub fn content(mut self, content: Vec<Element<'a, Signal>>) -> Self { self.content = content; self }
    }



    /// Splits a the content into a `Scroll` with multiple rows/columns.
    pub struct ComplexScroll<'a, Signal> {
        orientation: Orientation,
        leading_space: Spacing,
        trailing_space: Spacing,
        content_spacing: Spacing,
        list_gap: Spacing,
        hide_scrollbar: bool,
        content: Vec<Element<'a, Signal>>,
        count: u32,
    }
    impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for ComplexScroll<'a, Signal> {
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
                        .into()
                    }

                    // shown scrollbar
                    else {
                        scrollable({
                            row(columns)
                            .spacing(self.list_gap.size())
                        })
                        .direction(Direction::Vertical(Scrollbar::default()))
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
                        .into()
                    }

                    // shown scrollbar
                    else {
                        scrollable({
                            column(rows)
                            .spacing(self.list_gap.size())
                        })
                        .direction(Direction::Horizontal(Scrollbar::default()))
                        .into()
                    }
                }
            }
        }
    }
    impl<'a, Signal> ComplexScroll<'a, Signal> {
        /// Creates a basic `ComplexScroll`.
        pub fn new() -> Self {
            Self {
                orientation: Orientation::Vertical,
                leading_space: Spacing::Small,
                trailing_space: Spacing::Small,
                content_spacing: Spacing::Small,
                list_gap: Spacing::Small,
                hide_scrollbar: false,
                content: Vec::new(),
                count: 1,
            }
        }

        /// Sets the orientation of the `ComplexScroll`.
        pub fn orientation(mut self, orientation: Orientation) -> Self { self.orientation = orientation; self }

        /// Sets the leading space of the `ComplexScroll`.
        pub fn leading_space(mut self, leading_space: Spacing) -> Self { self.leading_space = leading_space; self }

        /// Sets the trailing space of the `ComplexScroll`.
        pub fn trailing_space(mut self, trailing_space: Spacing) -> Self { self.trailing_space = trailing_space; self }

        /// Sets the leading and trailing space of the `ComplexScroll`.
        pub fn leading_trailing_space(self, space: Spacing) -> Self { self.leading_space(space).trailing_space(space) }

        /// Sets the content spacing of the `ComplexScroll`.
        pub fn content_spacing(mut self, content_spacing: Spacing) -> Self { self.content_spacing = content_spacing; self }

        /// Sets the list gap of the `ComplexScroll`.
        pub fn list_gap(mut self, list_gap: Spacing) -> Self { self.list_gap = list_gap; self }

        /// Sets the `hide_scrollbar` value of the `ComplexScroll`.
        pub fn hide_scrollbar(mut self, hide_scrollbar: bool) -> Self { self.hide_scrollbar = hide_scrollbar; self }

        /// Sets the content of the `ComplexScroll`.
        pub fn content(mut self, content: Vec<Element<'a, Signal>>) -> Self { self.content = content; self }

        /// Sets the count of the `ComplexScroll`.
        pub fn count(mut self, count: u32) -> Self { self.count = count; self }
    }
}
//=//=//=//=//=//=//=//=//=//=//=//=//=//=//=// COMPOUND //=//=//=//=//=//=//=//=//=//=//=//=//=//=//=//