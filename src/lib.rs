//! NeoUltrUI is a native GUI framework built around an approachable Rust API.
//!
//! The first release provides a software-rendered desktop backend, text, buttons,
//! panels, pointer interaction, and small layout primitives.

pub mod app;
pub mod color;
pub mod error;
pub mod fonts;
pub mod geometry;
pub mod layout;
pub mod platform;
pub mod prelude;
pub mod renderer;
pub mod ui_content;
pub mod widgets;

pub use app::{app, App, FrameType, RunApp};
pub use color::Color;
pub use error::NeoUltrUIError;
pub use fonts::{FontFamily, Fonts};
pub use geometry::{Point, Rect, Size};
pub use ui_content::{AssetManager, UIContent, Widget};

/// Framework version from Cargo metadata.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
