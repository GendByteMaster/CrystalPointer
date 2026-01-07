use crate::core::engine::Command;
use super::traits::{PointerBackend, PointerCommandError};

pub struct LinuxPointer;

impl LinuxPointer {
    pub fn new() -> Self {
        Self
    }
}

impl PointerBackend for LinuxPointer {
    fn handle_command(&mut self, _command: Command) -> Result<(), PointerCommandError> {
        Ok(())
    }
}

