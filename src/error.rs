//! Typed error definitions for the Panopticon application.

use thiserror::Error;

/// Errors that can occur during Panopticon operations.
#[derive(Debug, Error)]
pub enum PanopticonError {
    /// A DWM thumbnail operation failed.
    #[error("DWM thumbnail error: {0}")]
    Thumbnail(#[from] windows::core::Error),

    /// Persistent settings could not be read or written.
    #[error("settings I/O failed: {0}")]
    SettingsIo(#[from] std::io::Error),

    /// Persistent settings could not be parsed or serialized.
    #[error("settings parse failed: {0}")]
    SettingsParse(String),
}

/// Convenience alias for `Result<T, PanopticonError>`.
pub type Result<T> = std::result::Result<T, PanopticonError>;
