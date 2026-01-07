use super::traits::{InputBackend, KeyEvent};

pub struct NoopInput;

impl NoopInput {
    pub fn new() -> Self {
        Self
    }
}

impl InputBackend for NoopInput {
    fn poll_events(&mut self) -> Vec<KeyEvent> {
        Vec::new()
    }
}

