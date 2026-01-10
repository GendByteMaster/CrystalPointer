//! macOS input backend placeholder.

use super::traits::{InputBackend, KeyEvent};

/// Placeholder macOS backend (not yet implemented).
pub struct MacosInput;

impl MacosInput {
    /// Create a new macOS input backend.
    pub fn new() -> Self {
        Self
    }
}

impl InputBackend for MacosInput {
    /// Returns no events until the backend is implemented.
    fn poll_events(&mut self) -> Vec<KeyEvent> {
        Vec::new()
    }
}
