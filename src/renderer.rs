use cosmic_text::{Attrs, Buffer, Color as CosmicColor, Family, FontSystem, Metrics, Shaping, SwashCache};
use tiny_skia::{Paint, Pixmap, Rect as SkiaRect, Transform};

use crate::{
    Color, NeoUltrUIError, Point, Rect, UIContent,
    ui_content::Widget,
    widgets::{ButtonStyle, TextStyle},
};

/// CPU renderer used by the initial desktop backend.
///
/// The rendering interface is kept separate so a GPU backend can be introduced
/// without changing the public widget API.
pub struct Renderer {
    font_system: FontSystem,
    swash_cache: SwashCache,
}
impl Default for Renderer {
    fn default() -> Self { Self::new() }
}
impl Renderer {
    /// Create a renderer and load the operating system's font database.
    pub fn new() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
        }
    }

    /// Render the UI into an RGB frame suitable for the native presentation surface.
    pub fn render(&mut self, ui: &UIContent, width: u32, height: u32) -> Result<Vec<u32>, NeoUltrUIError> {
        let mut pixmap = Pixmap::new(width.max(1), height.max(1))
            .ok_or_else(|| NeoUltrUIError::Rendering("could not allocate the frame buffer".into()))?;
        pixmap.fill(ui.background_color().to_skia());

        for widget in ui.AssetManager.snapshot() {
            match widget {
                Widget::Panel(panel) => {
                    let style = panel.snapshot();
                    fill_rect(&mut pixmap, style.bounds, style.background);
                }
                Widget::Text(text) => {
                    let (value, style) = text.snapshot();
                    self.draw_text(&mut pixmap, &value, &style, width, height);
                }
                Widget::Button(button) => {
                    let (label, style) = button.snapshot();
                    draw_button(&mut pixmap, &style);
                    let text_style = TextStyle {
                        font: crate::Fonts::SYSTEM,
                        size: style.font_size,
                        color: style.text_color,
                        position: Point::new(style.bounds.x + 12.0, style.bounds.y + 8.0),
                        max_width: Some((style.bounds.width - 24.0).max(1.0)),
                    };
                    self.draw_text(&mut pixmap, &label, &text_style, width, height);
                }
            }
        }

        let mut output = Vec::with_capacity((width as usize).saturating_mul(height as usize));
        for rgba in pixmap.data().chunks_exact(4).take((width as usize).saturating_mul(height as usize)) {
            output.push(((rgba[0] as u32) << 16) | ((rgba[1] as u32) << 8) | rgba[2] as u32);
        }
        Ok(output)
    }

    fn draw_text(&mut self, pixmap: &mut Pixmap, value: &str, style: &TextStyle, width: u32, height: u32) {
        if value.is_empty() { return; }
        let available_width = style.max_width.unwrap_or_else(|| (width as f32 - style.position.x).max(1.0));
        let available_height = (height as f32 - style.position.y).max(1.0);
        let line_height = (style.size * 1.35).max(1.0);
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(style.size.max(1.0), line_height));
        buffer.set_size(Some(available_width.max(1.0)), Some(available_height));
        let attrs = Attrs::new().family(Family::Name(style.font.name()));
        buffer.set_text(value, &attrs, Shaping::Advanced, None);
        let color = CosmicColor::rgba(style.color.r, style.color.g, style.color.b, style.color.a);
        let origin = style.position;
        buffer.draw(&mut self.font_system, &mut self.swash_cache, color, |x, y, w, h, glyph_color| {
            let Some(rect) = SkiaRect::from_xywh(
                origin.x + x as f32,
                origin.y + y as f32,
                w as f32,
                h as f32,
            ) else { return; };
            let mut paint = Paint::default();
            paint.set_color(tiny_skia::Color::from_rgba8(
                glyph_color.r(), glyph_color.g(), glyph_color.b(), glyph_color.a(),
            ));
            pixmap.fill_rect(&rect, &paint, Transform::identity(), None);
        });
    }
}

fn fill_rect(pixmap: &mut Pixmap, rect: Rect, color: Color) {
    let Some(rect) = SkiaRect::from_xywh(rect.x, rect.y, rect.width.max(0.0), rect.height.max(0.0)) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color.to_skia());
    pixmap.fill_rect(&rect, &paint, Transform::identity(), None);
}
fn draw_button(pixmap: &mut Pixmap, style: &ButtonStyle) {
    fill_rect(pixmap, style.bounds, style.background);
}
