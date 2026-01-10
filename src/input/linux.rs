//! Linux input backend placeholder.

use super::traits::{InputBackend, KeyEvent};

/// Placeholder Linux backend (not yet implemented).
pub struct LinuxInput;

impl LinuxInput {
    /// Create a new Linux input backend.
    pub fn new() -> Self {
        Self
    }
}

impl InputBackend for LinuxInput {
    /// Returns no events until the backend is implemented.
    fn poll_events(&mut self) -> Vec<KeyEvent> {
        Vec::new()
    }
}
