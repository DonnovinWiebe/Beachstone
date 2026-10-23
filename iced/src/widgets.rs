use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material, MaterialStyle}, traits::ThemeProvider};
use iced::{Color, Element, Length, Theme, widget::{button, container, space}};

use crate::{components::{options::ButtonShapes, sizing::{CornerRadius, Height, Padding, Spacing, Width}}, tooling::IntoIcedColor};

/// Defines what a `Widget` needs to have.
pub trait Widget<'a, Signal, App: ThemeProvider> {
    /// Assembles the completed widget into an `iced::Element` view object.
    fn build(self, app: &'a App) -> Element<'a, Signal>;
}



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
impl<'a, Signal: 'a, App: ThemeProvider> Widget<'a, Signal, App> for Panel<'a, Signal> {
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
                }))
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
    fn style(
        app: &impl ThemeProvider,
        material_style: MaterialStyle,
    ) -> impl Fn(&Theme) -> container::Style {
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
                .rounded(CornerRadius::Medium.size())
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

    pub fn material(mut self, material: Material) -> Self {
        self.material = material;
        self
    }

    pub fn color(mut self, color: MaterialColor) -> Self {
        self.color = color;
        self
    }

    pub fn depth(mut self, depth: Depth) -> Self {
        self.depth = depth;
        self
    }

    pub fn width(mut self, width: Width) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Height) -> Self {
        self.height = height;
        self
    }

    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }

    pub fn internal_padding(mut self, internal_padding: Padding) -> Self {
        self.internal_padding = internal_padding;
        self
    }

    pub fn content(mut self, content: Element<'a, Signal>) -> Self {
        self.content = Some(content);
        self
    }
}



pub struct Button<'a, Signal> {
    material: Material,
    color: MaterialColor,
    depth: Depth,
    shape: ButtonShapes,
    is_active: bool,
    signal: Signal,
    content: Option<Element<'a, Signal>>,
}
impl<'a, Signal: 'a, App: ThemeProvider> Widget<'a, Signal, App> for Button<'a, Signal> {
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
                ButtonShapes::LowProfile => { [Padding::Micro.size(), Padding::Small.size()] }
                ButtonShapes::Minimal => { [Padding::Small.size(), Padding::Small.size()] }
                ButtonShapes::Bloated => { [Padding::Small.size(), Padding::Medium.size()] }
                ButtonShapes::Standard => { [Padding::Small.size(), Padding::Large.size()] }
                ButtonShapes::Wide => { [Padding::Small.size(), Padding::Ginormous.size()] }
            });
        
        container(
            if self.is_active { button.on_press(signal) }
            else { button }
        )
        .padding(Padding::Micro.size())
        .into()
    }
}
impl<'a, Signal: 'a> Button<'a, Signal> {
    // tools
    /// Returns a standard button style.
    fn style(
        app: &impl ThemeProvider,
        material_style: MaterialStyle,
    ) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_, status| button::Style {
            background: Some(match status {
                button::Status::Active | button::Status::Hovered => {
                    material_style.color.materialized(
                        material_style.material,
                        material_style.depth,
                        false,
                        app.material_theme(),
                    ).into()
                }
                
                button::Status::Pressed | button::Status::Disabled => {
                    material_style.color.materialized(
                        material_style.material,
                        material_style.depth,
                        true,
                        app.material_theme(),
                    ).into()
                }
            }),
            
            border: iced::Border::default()
                .rounded(CornerRadii::Medium.size())
                .width(BorderThickness::Thin.size())
                .color(match status {
                    button::Status::Active => {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            false,
                            app.material_theme(),
                        )
                    }
                    
                    button::Status::Hovered | button::Status::Pressed | button::Status::Disabled=> {
                        material_style.color.materialized(
                            material_style.material,
                            material_style.depth,
                            true,
                            app.material_theme(),
                        )
                    }
                }),
            
            shadow: iced::Shadow {
                color: if material_style.casts_shadow() {
                    material_style.color.materialized(
                        material_style.material,
                        material_style.depth,
                        true,
                        app.material_theme(),
                    )
                }
                else { Color::TRANSPARENT },
                offset: if material_style.depth == Depths::Proud { iced::Vector::new(0.0, 4.0) } else { iced::Vector::new(0.0, -4.0) },
                blur_radius: 0.0,
            },
            
            text_color: {
                MaterialColors::text().materialized(
                    material_style.material,
                    material_style.depth,
                    false,
                    app.material_theme(),
                )
            },
            
            snap: false,
        }
    }
}