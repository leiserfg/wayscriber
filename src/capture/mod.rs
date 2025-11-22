//! Screenshot capture functionality for wayscriber.
//!
//! This module provides screenshot capture capabilities including:
//! - Full screen capture
//! - Active window capture
//! - Selection-based capture
//! - Clipboard integration
//! - File saving with configurable formats

pub mod clipboard;
pub mod file;
pub mod portal;
pub mod sources;
pub mod types;

mod dependencies;
mod manager;
mod pipeline;
#[cfg(test)]
mod tests;

/// Capture raw image bytes for the given capture type using the configured sources.
pub(crate) async fn capture_image(capture_type: CaptureType) -> Result<Vec<u8>, CaptureError> {
    sources::capture_image(capture_type).await
}

pub use manager::CaptureManager;
#[allow(unused_imports)]
pub use types::{
    CaptureDestination, CaptureError, CaptureOutcome, CaptureResult, CaptureStatus, CaptureType,
};
