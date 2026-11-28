use crate::{Point, Rect, Size};

/// Direction used by the basic linear layout helper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutDirection {
    /// Place items from top to bottom.
    Vertical,
    /// Place items from left to right.
    Horizontal,
}

/// A small layout calculator for placing fixed-size widgets in a row or column.
#[derive(Clone, Copy, Debug)]
pub struct LinearLayout {
    /// Item flow direction.
    pub direction: LayoutDirection,
    /// Space between adjacent items.
    pub gap: f32,
    /// Inner padding on each side.
    pub padding: f32,
}
impl LinearLayout {
    /// Create a vertical layout.
    pub const fn vertical(gap: f32) -> Self {
        Self { direction: LayoutDirection::Vertical, gap, padding: 0.0 }
    }
    /// Create a horizontal layout.
    pub const fn horizontal(gap: f32) -> Self {
        Self { direction: LayoutDirection::Horizontal, gap, padding: 0.0 }
    }
    /// Set equal padding on all sides.
    pub const fn with_padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }
    /// Calculate item rectangles from an origin and a list of desired sizes.
    pub fn arrange(self, origin: Point, items: &[Size]) -> Vec<Rect> {
        let mut cursor = self.padding;
        items.iter().map(|size| {
            let rect = match self.direction {
                LayoutDirection::Vertical => Rect::new(
                    origin.x + self.padding,
                    origin.y + cursor,
                    size.width,
                    size.height,
                ),
                LayoutDirection::Horizontal => Rect::new(
                    origin.x + cursor,
                    origin.y + self.padding,
                    size.width,
                    size.height,
                ),
            };
            cursor += match self.direction {
                LayoutDirection::Vertical => size.height,
                LayoutDirection::Horizontal => size.width,
            } + self.gap;
            rect
        }).collect()
    }
}
