use thiserror::Error;

/// Errors returned while creating or running a NeoUltrUI application.
#[derive(Debug, Error)]
pub enum NeoUltrUIError {
    /// The operating-system event loop could not be created or run.
    #[error("event loop error: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),
    /// The native window could not be created.
    #[error("window creation failed: {0}")]
    Window(String),
    /// The software renderer or presentation surface failed.
    #[error("rendering failed: {0}")]
    Rendering(String),
}
