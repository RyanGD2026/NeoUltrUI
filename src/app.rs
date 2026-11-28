use std::{num::NonZeroU32, sync::Arc};

use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    window::{Window, WindowId},
};

use crate::{NeoUltrUIError, Point, UIContent};
use crate::renderer::Renderer;

/// Native window frame style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FrameType {
    /// Standard operating-system title bar and borders.
    #[default]
    NORMAL,
    /// Window without native decorations.
    BORDERLESS,
}

/// Marker for the explicit application runner method.
pub struct RunApp;

#[derive(Clone)]
struct AppConfig {
    title: String,
    width: u32,
    height: u32,
    frame_type: FrameType,
}
impl Default for AppConfig {
    fn default() -> Self {
        Self {
            title: "NeoUltrUI application".into(),
            width: 960,
            height: 640,
            frame_type: FrameType::NORMAL,
        }
    }
}

/// The main NeoUltrUI application.
pub struct App {
    config: AppConfig,
}
impl Default for App {
    fn default() -> Self { Self::new() }
}
impl App {
    /// Create a new application with a 960 × 640 default window.
    pub fn new() -> Self { Self { config: AppConfig::default() } }

    /// Set the native window title.
    pub fn title(&mut self, title: impl Into<String>) -> &mut Self {
        self.config.title = title.into();
        self
    }

    /// Set window dimensions using a string such as 1920x1080.
    ///
    /// Invalid strings are ignored; use size(width, height) when dimensions
    /// are already available as integers.
    pub fn dimension(&mut self, dimension: impl AsRef<str>) -> &mut Self {
        let value = dimension.as_ref().to_ascii_lowercase();
        if let Some((width, height)) = value.split_once('x') {
            if let (Ok(width), Ok(height)) = (width.trim().parse::<u32>(), height.trim().parse::<u32>()) {
                if width > 0 && height > 0 {
                    self.config.width = width;
                    self.config.height = height;
                }
            }
        }
        self
    }

    /// Set window dimensions in logical pixels.
    pub fn size(&mut self, width: u32, height: u32) -> &mut Self {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
        }
        self
    }

    /// Set the native window decoration style.
    pub fn frame_type(&mut self, frame_type: FrameType) -> &mut Self {
        self.config.frame_type = frame_type;
        self
    }

    /// Start the native event loop and build the UI once the window is ready.
    ///
    /// The event loop is blocking and normally runs until the user closes the window.
    pub fn run<F>(&mut self, build_ui: F) -> Result<(), NeoUltrUIError>
    where
        F: FnOnce(&mut UIContent) + 'static,
    {
        let event_loop = EventLoop::new()?;
        let mut handler = AppHandler::new(self.config.clone(), build_ui);
        event_loop.run_app(&mut handler)?;
        if let Some(error) = handler.initialization_error {
            return if handler.window.is_some() {
                Err(NeoUltrUIError::Rendering(error))
            } else {
                Err(NeoUltrUIError::Window(error))
            };
        }
        Ok(())
    }

    /// Explicit runner form, equivalent to run(build_ui).
    pub fn run_app<F>(&mut self, _runner: RunApp, build_ui: F) -> Result<(), NeoUltrUIError>
    where
        F: FnOnce(&mut UIContent) + 'static,
    {
        self.run(build_ui)
    }
}

/// Convenience entry point that creates an App and passes it to a configuration closure.
///
/// This enables the namespace-style form: neoultrui::app(|app| { ... }).
pub fn app<F>(configure: F)
where
    F: FnOnce(&mut App),
{
    let mut application = App::new();
    configure(&mut application);
}

struct AppHandler {
    config: AppConfig,
    build_ui: Option<Box<dyn FnOnce(&mut UIContent)>>,
    ui: UIContent,
    renderer: Renderer,
    window: Option<Arc<Window>>,
    context: Option<Context<OwnedDisplayHandle>>,
    surface: Option<Surface<OwnedDisplayHandle, Arc<Window>>>,
    cursor: Point,
    initialization_error: Option<String>,
}
impl AppHandler {
    fn new<F>(config: AppConfig, build_ui: F) -> Self
    where F: FnOnce(&mut UIContent) + 'static {
        Self {
            config,
            build_ui: Some(Box::new(build_ui)),
            ui: UIContent::new(),
            renderer: Renderer::new(),
            window: None,
            context: None,
            surface: None,
            cursor: Point::default(),
            initialization_error: None,
        }
    }

    fn render_frame(&mut self) -> Result<(), String> {
        let Some(window) = self.window.as_ref() else { return Ok(()); };
        let Some(surface) = self.surface.as_mut() else { return Ok(()); };
        let size = window.inner_size();
        let (Some(width), Some(height)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };

        surface.resize(width, height).map_err(|error| error.to_string())?;
        let pixels = self.renderer.render(&self.ui, size.width, size.height)
            .map_err(|error| error.to_string())?;
        let mut buffer = surface.buffer_mut().map_err(|error| error.to_string())?;
        for (destination, source) in buffer.iter_mut().zip(pixels.into_iter()) {
            *destination = source;
        }
        buffer.present().map_err(|error| error.to_string())
    }
}
impl ApplicationHandler for AppHandler {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::Wait);
        if self.window.is_some() { return; }

        let attributes = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(LogicalSize::new(self.config.width, self.config.height))
            .with_decorations(self.config.frame_type == FrameType::NORMAL);

        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.initialization_error = Some(error.to_string());
                event_loop.exit();
                return;
            }
        };
        let context = match Context::new(event_loop.owned_display_handle()) {
            Ok(context) => context,
            Err(error) => {
                self.initialization_error = Some(error.to_string());
                event_loop.exit();
                return;
            }
        };
        let surface = match Surface::new(&context, window.clone()) {
            Ok(surface) => surface,
            Err(error) => {
                self.initialization_error = Some(error.to_string());
                event_loop.exit();
                return;
            }
        };

        self.window = Some(window.clone());
        self.context = Some(context);
        self.surface = Some(surface);
        if let Some(build_ui) = self.build_ui.take() {
            build_ui(&mut self.ui);
        }
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        if self.window.as_ref().map(|window| window.id()) != Some(window_id) { return; }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                if let Some(window) = self.window.as_ref() { window.request_redraw(); }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = Point::new(position.x as f32, position.y as f32);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if self.ui.dispatch_click(self.cursor.x, self.cursor.y) {
                    if let Some(window) = self.window.as_ref() { window.request_redraw(); }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.render_frame() {
                    self.initialization_error = Some(error);
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }
}
