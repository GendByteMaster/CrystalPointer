//! Linux pointer backend placeholder.

use crate::core::engine::Command;
use super::traits::{PointerBackend, PointerCommandError};

/// Placeholder Linux pointer backend (not yet implemented).
pub struct LinuxPointer;

impl LinuxPointer {
    /// Create a new Linux pointer backend.
    pub fn new() -> Self {
        Self
    }
}

impl PointerBackend for LinuxPointer {
    /// Returns Ok until the backend is implemented.
    fn handle_command(&mut self, _command: Command) -> Result<(), PointerCommandError> {
        Ok(())
    }
}
