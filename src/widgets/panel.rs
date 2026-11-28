use std::{cell::RefCell, rc::Rc};

use crate::{Color, Rect};

/// Visual configuration for a rectangular panel.
#[derive(Clone, Debug)]
pub struct PanelStyle {
    /// Panel bounds.
    pub bounds: Rect,
    /// Panel background color.
    pub background: Color,
}
impl Default for PanelStyle {
    fn default() -> Self {
        Self {
            bounds: Rect::new(24.0, 132.0, 320.0, 180.0),
            background: Color::from_argb(0xFFE8EDF5),
        }
    }
}

/// A simple rectangular panel widget.
#[derive(Clone)]
pub struct Panel {
    inner: Rc<RefCell<PanelStyle>>,
}
impl Panel {
    /// Change the panel style.
    pub fn set<F>(&self, configure: F) -> &Self
    where F: FnOnce(&mut PanelStyle) {
        configure(&mut self.inner.borrow_mut());
        self
    }
    /// Set panel bounds.
    pub fn bounds(&self, x: f32, y: f32, width: f32, height: f32) -> &Self {
        self.inner.borrow_mut().bounds = Rect::new(x, y, width, height);
        self
    }
    pub(crate) fn snapshot(&self) -> PanelStyle { self.inner.borrow().clone() }
}

/// Factory exposed as ui.Panel.
pub struct PanelFactory;
impl PanelFactory {
    /// Create a panel. Register it with the UI asset manager to display it.
    pub fn new(&self) -> Panel {
        Panel { inner: Rc::new(RefCell::new(PanelStyle::default())) }
    }
}
