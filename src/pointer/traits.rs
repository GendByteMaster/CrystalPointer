use crate::core::engine::Command;

#[derive(Debug)]
pub struct PointerCommandError {
    pub message: String,
}

pub trait PointerBackend {
    fn handle_command(&mut self, command: Command) -> Result<(), PointerCommandError>;
}

