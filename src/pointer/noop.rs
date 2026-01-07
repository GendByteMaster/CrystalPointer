use crate::core::engine::Command;
use super::traits::{PointerBackend, PointerCommandError};

pub struct NoopPointer;

impl NoopPointer {
    pub fn new() -> Self {
        Self
    }
}

impl PointerBackend for NoopPointer {
    fn handle_command(&mut self, _command: Command) -> Result<(), PointerCommandError> {
        Ok(())
    }
}

