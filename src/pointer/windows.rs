use crate::core::engine::Command;
use super::traits::{PointerBackend, PointerCommandError};

pub struct WindowsPointer;

impl WindowsPointer {
    pub fn new() -> Self {
        Self
    }
}

impl PointerBackend for WindowsPointer {
    fn handle_command(&mut self, _command: Command) -> Result<(), PointerCommandError> {
        Ok(())
    }
}

