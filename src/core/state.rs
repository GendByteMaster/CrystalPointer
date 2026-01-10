use super::direction::DirectionState;

/// Mouse button identifiers used by the engine and pointer backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Preset speed modes for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedMode {
    Precise,
    Normal,
    Fast,
}

impl Default for SpeedMode {
    fn default() -> Self {
        Self::Normal
    }
}

impl SpeedMode {
    /// Convert a UI index into a speed mode.
    pub fn from_index(index: i32) -> Self {
        match index {
            0 => Self::Precise,
            2 => Self::Fast,
            _ => Self::Normal,
        }
    }
}

/// Active modifier flags.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Modifiers {
    pub fast: bool,
    pub slow: bool,
}

/// Snapshot of the engine runtime state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineState {
    pub active: bool,
    pub direction: DirectionState,
    pub modifiers: Modifiers,
    pub active_button: MouseButton,
    pub speed_mode: SpeedMode,
}

impl EngineState {
    /// Create a new engine state with default values.
    pub fn new() -> Self {
        Self {
            active: false,
            direction: DirectionState::default(),
            modifiers: Modifiers::default(),
            active_button: MouseButton::Left,
            speed_mode: SpeedMode::default(),
        }
    }

    /// Clear directional and modifier state when disabling movement.
    pub fn reset_motion(&mut self) {
        self.direction.clear();
        self.modifiers = Modifiers::default();
    }
}
