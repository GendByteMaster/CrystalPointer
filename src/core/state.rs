use super::direction::DirectionState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Modifiers {
    pub fast: bool,
    pub slow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineState {
    pub active: bool,
    pub direction: DirectionState,
    pub modifiers: Modifiers,
    pub active_button: MouseButton,
}

impl EngineState {
    pub fn new() -> Self {
        Self {
            active: false,
            direction: DirectionState::default(),
            modifiers: Modifiers::default(),
            active_button: MouseButton::Left,
        }
    }

    pub fn reset_motion(&mut self) {
        self.direction.clear();
        self.modifiers = Modifiers::default();
    }
}

