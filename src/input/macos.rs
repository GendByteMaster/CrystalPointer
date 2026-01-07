use super::traits::{InputBackend, KeyEvent};

pub struct MacosInput;

impl MacosInput {
    pub fn new() -> Self {
        Self
    }
}

impl InputBackend for MacosInput {
    fn poll_events(&mut self) -> Vec<KeyEvent> {
        Vec::new()
    }
}

