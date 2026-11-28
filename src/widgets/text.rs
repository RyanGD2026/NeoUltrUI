use std::{cell::RefCell, rc::Rc};

use crate::{Color, FontFamily, Fonts, Point};

/// Styling and positioning information for a text widget.
#[derive(Clone, Debug)]
pub struct TextStyle {
    /// Font family to request from the operating system.
    pub font: FontFamily,
    /// Font size in logical pixels.
    pub size: f32,
    /// Text color, supplied as RGBA channels.
    pub color: Color,
    /// Top-left position in logical pixels.
    pub position: Point,
    /// Maximum text width. None uses the remaining window width.
    pub max_width: Option<f32>,
}
impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font: Fonts::SYSTEM,
            size: 18.0,
            color: Color::BLACK,
            position: Point::new(24.0, 24.0),
            max_width: None,
        }
    }
}
impl TextStyle {
    /// Set the font family.
    pub fn set_font(&mut self, font: FontFamily) -> &mut Self {
        self.font = font;
        self
    }
    /// Set the font size in logical pixels.
    pub fn size(&mut self, size: f32) -> &mut Self {
        self.size = size.max(1.0);
        self
    }
    /// Set the text color using ARGB notation.
    pub fn color(&mut self, argb: u32) -> &mut Self {
        self.color = Color::from_argb(argb);
        self
    }
    /// Set the top-left position.
    pub fn position(&mut self, x: f32, y: f32) -> &mut Self {
        self.position = Point::new(x, y);
        self
    }
    /// Set a maximum text width.
    pub fn max_width(&mut self, width: f32) -> &mut Self {
        self.max_width = Some(width.max(1.0));
        self
    }
}

/// A cloneable handle to a text widget.
#[derive(Clone)]
pub struct Text {
    pub(crate) inner: Rc<RefCell<TextData>>,
}
pub(crate) struct TextData {
    pub text: String,
    pub style: TextStyle,
}
impl Text {
    /// Change the text widget's properties.
    pub fn set<F>(&self, configure: F) -> &Self
    where F: FnOnce(&mut TextStyle) {
        configure(&mut self.inner.borrow_mut().style);
        self
    }
    /// Replace the displayed string.
    pub fn set_text(&self, value: impl Into<String>) -> &Self {
        self.inner.borrow_mut().text = value.into();
        self
    }
    /// Set the font family.
    pub fn set_font(&self, font: FontFamily) -> &Self {
        self.inner.borrow_mut().style.set_font(font);
        self
    }
    /// Set the font size in logical pixels.
    pub fn size(&self, size: f32) -> &Self {
        self.inner.borrow_mut().style.size(size);
        self
    }
    /// Set the text color using ARGB notation.
    pub fn color(&self, argb: u32) -> &Self {
        self.inner.borrow_mut().style.color(argb);
        self
    }
    /// Set the top-left position.
    pub fn position(&self, x: f32, y: f32) -> &Self {
        self.inner.borrow_mut().style.position(x, y);
        self
    }
    pub(crate) fn snapshot(&self) -> (String, TextStyle) {
        let data = self.inner.borrow();
        (data.text.clone(), data.style.clone())
    }
}

/// Factory exposed as ui.Text.
pub struct TextFactory;
impl TextFactory {
    /// Create a text widget. Register it with the UI asset manager to display it.
    pub fn new(&self, value: impl Into<String>) -> Text {
        Text {
            inner: Rc::new(RefCell::new(TextData {
                text: value.into(),
                style: TextStyle::default(),
            })),
        }
    }
}
