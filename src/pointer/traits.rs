//! Pointer backend traits for cursor and button emission.

use crate::core::engine::Command;

/// Error returned when a pointer command fails to emit.
#[derive(Debug)]
pub struct PointerCommandError {
    pub message: String,
}

/// Platform-specific cursor/mouse command emitter.
pub trait PointerBackend {
    /// Handle a single engine command.
    fn handle_command(&mut self, command: Command) -> Result<(), PointerCommandError>;
}
