//! No-op pointer backend used for headless modes.

use crate::core::engine::Command;
use super::traits::{PointerBackend, PointerCommandError};

/// Pointer backend that drops all commands.
pub struct NoopPointer;

impl NoopPointer {
    /// Create a new no-op pointer backend.
    pub fn new() -> Self {
        Self
    }
}

impl PointerBackend for NoopPointer {
    /// Pretend to handle pointer commands successfully.
    fn handle_command(&mut self, _command: Command) -> Result<(), PointerCommandError> {
        Ok(())
    }
}
