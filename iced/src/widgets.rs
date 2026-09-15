use iced::Element;

/// Defines what a `Widget` needs to have.
pub trait Widget {
    /// Assembles the completed widget into an `iced::Element` view object.
    fn build<'a, Signal>(&self) -> Element<'a, Signal>;
}