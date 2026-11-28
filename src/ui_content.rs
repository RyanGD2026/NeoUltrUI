use std::{cell::RefCell, rc::Rc};

use crate::{
    Color,
    widgets::{Button, ButtonFactory, Panel, PanelFactory, Text, TextFactory},
};

/// A renderable widget handle.
#[derive(Clone)]
pub enum Widget {
    /// Text widget.
    Text(Text),
    /// Interactive button.
    Button(Button),
    /// Rectangular panel.
    Panel(Panel),
}
impl From<Text> for Widget { fn from(value: Text) -> Self { Self::Text(value) } }
impl From<Button> for Widget { fn from(value: Button) -> Self { Self::Button(value) } }
impl From<Panel> for Widget { fn from(value: Panel) -> Self { Self::Panel(value) } }

/// Owns the widgets belonging to one UI tree.
#[derive(Clone, Default)]
pub struct AssetManager {
    widgets: Rc<RefCell<Vec<Widget>>>,
}
impl AssetManager {
    /// Register a widget for rendering.
    pub fn add<W: Into<Widget>>(&self, widget: W) {
        self.widgets.borrow_mut().push(widget.into());
    }
    /// Remove all registered widgets.
    pub fn clear(&self) { self.widgets.borrow_mut().clear(); }
    /// Number of registered widgets.
    pub fn len(&self) -> usize { self.widgets.borrow().len() }
    /// Check whether the manager contains no widgets.
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub(crate) fn snapshot(&self) -> Vec<Widget> { self.widgets.borrow().clone() }
}

/// The root content tree passed to the application builder.
#[allow(non_snake_case)]
pub struct UIContent {
    /// Text widget factory.
    pub Text: TextFactory,
    /// Button widget factory.
    pub Button: ButtonFactory,
    /// Panel widget factory.
    pub Panel: PanelFactory,
    /// Widget registry.
    pub AssetManager: AssetManager,
    /// Background color for the window.
    background: Color,
}
impl Default for UIContent {
    fn default() -> Self { Self::new() }
}
impl UIContent {
    /// Create an empty UI content tree.
    pub fn new() -> Self {
        Self {
            Text: TextFactory,
            Button: ButtonFactory,
            Panel: PanelFactory,
            AssetManager: AssetManager::default(),
            background: Color::from_argb(0xFFF6F8FC),
        }
    }
    /// Change the window's clear color using ARGB notation.
    pub fn background(&mut self, argb: u32) -> &mut Self {
        self.background = Color::from_argb(argb);
        self
    }
    /// Get the current background color.
    pub fn background_color(&self) -> Color { self.background }
    /// Dispatch a left-pointer click to the topmost button under the pointer.
    pub fn dispatch_click(&self, x: f32, y: f32) -> bool {
        for widget in self.AssetManager.snapshot().iter().rev() {
            if let Widget::Button(button) = widget {
                if button.click(x, y) { return true; }
            }
        }
        false
    }
}
