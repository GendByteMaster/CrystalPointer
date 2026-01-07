use super::traits::{InputBackend, KeyEvent};

pub struct LinuxInput;

impl LinuxInput {
    pub fn new() -> Self {
        Self
    }
}

impl InputBackend for LinuxInput {
    fn poll_events(&mut self) -> Vec<KeyEvent> {
        Vec::new()
    }
}

