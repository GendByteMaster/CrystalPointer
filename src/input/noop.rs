//! No-op input backend for headless or unsupported platforms.

use super::traits::{InputBackend, KeyEvent};

/// Input backend that never emits events.
pub struct NoopInput;

impl NoopInput {
    /// Create a new no-op input backend.
    pub fn new() -> Self {
        Self
    }
}

impl InputBackend for NoopInput {
    /// Always returns an empty event list.
    fn poll_events(&mut self) -> Vec<KeyEvent> {
        Vec::new()
    }
}
