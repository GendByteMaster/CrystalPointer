use crate::core::engine::Command;
use super::traits::{PointerBackend, PointerCommandError};

pub struct MacosPointer;

impl MacosPointer {
    pub fn new() -> Self {
        Self
    }
}

impl PointerBackend for MacosPointer {
    fn handle_command(&mut self, _command: Command) -> Result<(), PointerCommandError> {
        Ok(())
    }
}

