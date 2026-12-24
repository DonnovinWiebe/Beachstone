use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material, MaterialStyle}, traits::ThemeProvider};
use iced::{Color, Element, Length, Theme, widget::{button, container, space}};

use crate::{components::{options::ButtonShapes, sizing::{BorderThickness, CornerRadius, Height, Padding, Spacing, TextSize, Width}}, tooling::IntoIcedColor};

/// Defines what a `Widget` needs to have.
#[must_use = "Widgets do nothing unless added to the view."]
pub trait Widget<'a, Signal, App: ThemeProvider> {
    /// Mimics an existing widget. Please note that only formatting and styling information is copied in most situations.
    fn mimic(base: &Self) -> Self;
    /// Assembles the completed widget into an `iced::Element` view object.
    fn build(self, app: &'a App) -> Element<'a, Signal>;
}



/// A basic text UI element.
pub struct Text {
    text: String,
    color: MaterialColor,
    size: TextSize,
}
// gives widget functionality to the text
impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for Text {
    fn mimic(base: &Self) -> Self {
        Self {
            text: "void".to_string(),
            color: base.color,
            size: base.size,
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
    fn mimic(base: &Self) -> Self {
        Self {
            material: base.material,
            color: base.color,
            depth: base.depth,
            width: base.width,
            height: base.height,
            corner_radius: base.corner_radius,
            internal_padding: base.internal_padding,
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
    shape: ButtonShapes,
    is_active: bool,
    signal: Option<Signal>,
    content: Option<Element<'a, Signal>>,
}
impl<'a, Signal: 'a + Clone, App: ThemeProvider> Widget<'a, Signal, App> for Button<'a, Signal> {
    fn mimic(base: &Self) -> Self {
        Self {
            material: base.material,
            color: base.color,
            depth: base.depth,
            shape: base.shape,
            is_active: base.is_active,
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
                ButtonShapes::LowProfile => { [Padding::Micro.size(), Padding::Small.size()] }
                ButtonShapes::Minimal => { [Padding::Small.size(), Padding::Small.size()] }
                ButtonShapes::Bloated => { [Padding::Small.size(), Padding::Medium.size()] }
                ButtonShapes::Standard => { [Padding::Small.size(), Padding::Large.size()] }
                ButtonShapes::Wide => { [Padding::Small.size(), Padding::Ginormous.size()] }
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
            shape: ButtonShapes::Standard,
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
    pub fn shape(mut self, shape: ButtonShapes) -> Self { self.shape = shape; self }

    /// Sets the `is_active` value of the `Button`.
    pub fn is_active(mut self, is_active: bool) -> Self { self.is_active = is_active; self }

    /// Sets the signal of the `Button`.
    pub fn signal(mut self, signal: Signal) -> Self { self.signal = Some(signal); self }

    /// Sets the content of the `Button`.
    pub fn content(mut self, content: Element<'a, Signal>) -> Self { self.content = Some(content); self }
}