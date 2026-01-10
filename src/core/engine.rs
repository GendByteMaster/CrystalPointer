//! Tick-based motion engine and command generation.
//!
//! The engine consumes actions derived from input events and emits pointer
//! commands on a fixed tick cadence. Movement is velocity based, with optional
//! acceleration, diagonal normalization, and modifier scaling.

use super::accel::{AccelConfig, AccelState};
use super::direction::DirectionKey;
use super::motion::compute_delta;
use super::state::{EngineState, Modifiers, MouseButton, SpeedMode};

/// Logical modifier keys that affect movement speed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModifierKey {
    Fast,
    Slow,
}

/// High-level actions emitted by the keymap and UI.
///
/// Actions mutate engine state or request pointer commands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    ToggleActive,
    DirectionPress(DirectionKey),
    DirectionRelease(DirectionKey),
    ModifierPress(ModifierKey),
    ModifierRelease(ModifierKey),
    SetActiveButton(MouseButton),
    SetSpeedMode(SpeedMode),
    SetBaseSpeed(f32),
    SetAccelRate(f32),
    SetMaxSpeed(f32),
    SetFastMultiplier(f32),
    SetSlowMultiplier(f32),
    SetNormalizeDiagonal(bool),
    Click,
    DoubleClick,
    ButtonDown,
    ButtonUp,
}

/// Output commands forwarded to a pointer backend.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Move { dx: f32, dy: f32 },
    ButtonDown(MouseButton),
    ButtonUp(MouseButton),
    Click(MouseButton),
}

/// Runtime configuration for the motion engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineConfig {
    pub base_speed: f32,
    pub accel_rate: f32,
    pub max_speed: f32,
    pub fast_multiplier: f32,
    pub slow_multiplier: f32,
    pub normalize_diagonal: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            base_speed: 600.0,
            accel_rate: 1200.0,
            max_speed: 2400.0,
            fast_multiplier: 2.5,
            slow_multiplier: 0.25,
            normalize_diagonal: true,
        }
    }
}

/// Tick-driven engine that maintains movement state and emits pointer commands.
#[derive(Debug)]
pub struct Engine {
    config: EngineConfig,
    state: EngineState,
    accel: AccelState,
}

impl Engine {
    /// Create a new engine with the supplied configuration.
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            state: EngineState::new(),
            accel: AccelState::new(),
        }
    }

    /// Read-only access to the current engine state.
    pub fn state(&self) -> &EngineState {
        &self.state
    }

    /// Apply a single action and return any immediate commands.
    pub fn handle_action(&mut self, action: Action) -> Vec<Command> {
        match action {
            Action::ToggleActive => {
                self.state.active = !self.state.active;
                if !self.state.active {
                    self.state.reset_motion();
                    self.accel.reset();
                }
                Vec::new()
            }
            Action::DirectionPress(key) => {
                self.state.direction.set(key, true);
                Vec::new()
            }
            Action::DirectionRelease(key) => {
                self.state.direction.set(key, false);
                Vec::new()
            }
            Action::ModifierPress(key) => {
                set_modifier(&mut self.state.modifiers, key, true);
                Vec::new()
            }
            Action::ModifierRelease(key) => {
                set_modifier(&mut self.state.modifiers, key, false);
                Vec::new()
            }
            Action::SetActiveButton(button) => {
                self.state.active_button = button;
                Vec::new()
            }
            Action::SetSpeedMode(mode) => {
                self.state.speed_mode = mode;
                Vec::new()
            }
            Action::SetBaseSpeed(value) => {
                self.config.base_speed = value;
                Vec::new()
            }
            Action::SetAccelRate(value) => {
                self.config.accel_rate = value;
                Vec::new()
            }
            Action::SetMaxSpeed(value) => {
                self.config.max_speed = value;
                Vec::new()
            }
            Action::SetFastMultiplier(value) => {
                self.config.fast_multiplier = value;
                Vec::new()
            }
            Action::SetSlowMultiplier(value) => {
                self.config.slow_multiplier = value;
                Vec::new()
            }
            Action::SetNormalizeDiagonal(enabled) => {
                self.config.normalize_diagonal = enabled;
                Vec::new()
            }
            Action::Click => self.emit_if_active(Command::Click(self.state.active_button)),
            Action::DoubleClick => {
                if self.state.active {
                    vec![
                        Command::Click(self.state.active_button),
                        Command::Click(self.state.active_button),
                    ]
                } else {
                    Vec::new()
                }
            }
            Action::ButtonDown => {
                self.emit_if_active(Command::ButtonDown(self.state.active_button))
            }
            Action::ButtonUp => self.emit_if_active(Command::ButtonUp(self.state.active_button)),
        }
    }

    /// Advance the engine by one tick and emit movement commands.
    ///
    /// The engine only moves when active and at least one direction is held.
    pub fn tick(&mut self, dt: f32) -> Vec<Command> {
        if !self.state.active {
            return Vec::new();
        }

        let direction = self.state.direction.vector();
        if direction == (0, 0) {
            self.accel.reset();
            return Vec::new();
        }

        self.accel.advance(dt);
        let mut speed = self.accel.speed(AccelConfig {
            base_speed: self.config.base_speed,
            accel_rate: self.config.accel_rate,
            max_speed: self.config.max_speed,
        });

        speed = apply_modifiers(speed, self.state.modifiers, self.config);
        speed *= mode_multiplier(self.state.speed_mode, self.config);
        let (dx, dy) = compute_delta(direction, speed, dt, self.config.normalize_diagonal);
        vec![Command::Move { dx, dy }]
    }

    /// Emit a command only when the engine is active.
    fn emit_if_active(&self, command: Command) -> Vec<Command> {
        if self.state.active {
            vec![command]
        } else {
            Vec::new()
        }
    }
}

/// Update modifier state for press/release actions.
fn set_modifier(modifiers: &mut Modifiers, key: ModifierKey, pressed: bool) {
    match key {
        ModifierKey::Fast => modifiers.fast = pressed,
        ModifierKey::Slow => modifiers.slow = pressed,
    }
}

/// Apply transient modifier scaling to a base speed.
fn apply_modifiers(mut speed: f32, modifiers: Modifiers, config: EngineConfig) -> f32 {
    if modifiers.fast {
        speed *= config.fast_multiplier;
    }
    if modifiers.slow {
        speed *= config.slow_multiplier;
    }
    speed
}

/// Convert a speed mode into a multiplier.
fn mode_multiplier(mode: SpeedMode, config: EngineConfig) -> f32 {
    match mode {
        SpeedMode::Precise => config.slow_multiplier,
        SpeedMode::Normal => 1.0,
        SpeedMode::Fast => config.fast_multiplier,
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, Command, Engine, EngineConfig, ModifierKey};
    use crate::core::direction::DirectionKey;

    #[test]
    fn no_move_when_inactive() {
        let mut engine = Engine::new(EngineConfig::default());
        engine.handle_action(Action::DirectionPress(DirectionKey::Up));
        assert!(engine.tick(0.016).is_empty());
    }

    #[test]
    fn modifiers_adjust_speed() {
        let mut engine = Engine::new(EngineConfig {
            base_speed: 10.0,
            accel_rate: 0.0,
            max_speed: 10.0,
            fast_multiplier: 2.0,
            slow_multiplier: 0.5,
            normalize_diagonal: true,
        });

        engine.handle_action(Action::ToggleActive);
        engine.handle_action(Action::DirectionPress(DirectionKey::Right));
        engine.handle_action(Action::ModifierPress(ModifierKey::Fast));

        let cmds = engine.tick(1.0);
        match cmds.as_slice() {
            [Command::Move { dx, dy: _ }] => assert_eq!(*dx, 20.0),
            _ => panic!("expected move command"),
        }
    }
}
