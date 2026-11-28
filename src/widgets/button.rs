use std::{cell::RefCell, rc::Rc};

use crate::{Color, Rect};

/// Visual configuration for a button.
#[derive(Clone, Debug)]
pub struct ButtonStyle {
    /// Button bounds.
    pub bounds: Rect,
    /// Button background.
    pub background: Color,
    /// Label color.
    pub text_color: Color,
    /// Label size in logical pixels.
    pub font_size: f32,
}
impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            bounds: Rect::new(24.0, 72.0, 164.0, 42.0),
            background: Color::from_argb(0xFF246BFD),
            text_color: Color::WHITE,
            font_size: 15.0,
        }
    }
}
struct ButtonData {
    label: String,
    style: ButtonStyle,
    on_click: Option<Box<dyn FnMut()>>,
}

/// A cloneable handle to an interactive button.
#[derive(Clone)]
pub struct Button {
    inner: Rc<RefCell<ButtonData>>,
}
impl Button {
    /// Change the button's visual properties.
    pub fn set<F>(&self, configure: F) -> &Self
    where F: FnOnce(&mut ButtonStyle) {
        configure(&mut self.inner.borrow_mut().style);
        self
    }
    /// Set the button bounds.
    pub fn bounds(&self, x: f32, y: f32, width: f32, height: f32) -> &Self {
        self.inner.borrow_mut().style.bounds = Rect::new(x, y, width, height);
        self
    }
    /// Register a callback invoked when the button is clicked.
    pub fn on_click<F>(&self, callback: F) -> &Self
    where F: FnMut() + 'static {
        self.inner.borrow_mut().on_click = Some(Box::new(callback));
        self
    }
    pub(crate) fn snapshot(&self) -> (String, ButtonStyle) {
        let data = self.inner.borrow();
        (data.label.clone(), data.style.clone())
    }
    pub(crate) fn click(&self, x: f32, y: f32) -> bool {
        let callback = {
            let mut data = self.inner.borrow_mut();
            if !data.style.bounds.contains(crate::Point::new(x, y)) {
                return false;
            }
            data.on_click.take()
        };
        if let Some(mut callback) = callback {
            callback();
            let mut data = self.inner.borrow_mut();
            if data.on_click.is_none() {
                data.on_click = Some(callback);
            }
        }
        true
    }
}

/// Factory exposed as ui.Button.
pub struct ButtonFactory;
impl ButtonFactory {
    /// Create a button. Register it with the UI asset manager to display it.
    pub fn new(&self, label: impl Into<String>) -> Button {
        Button {
            inner: Rc::new(RefCell::new(ButtonData {
                label: label.into(),
                style: ButtonStyle::default(),
                on_click: None,
            })),
        }
    }
}
