//! macOS pointer backend placeholder.

use crate::core::engine::Command;
use super::traits::{PointerBackend, PointerCommandError};

/// Placeholder macOS pointer backend (not yet implemented).
pub struct MacosPointer;

impl MacosPointer {
    /// Create a new macOS pointer backend.
    pub fn new() -> Self {
        Self
    }
}

impl PointerBackend for MacosPointer {
    /// Returns Ok until the backend is implemented.
    fn handle_command(&mut self, _command: Command) -> Result<(), PointerCommandError> {
        Ok(())
    }
}
