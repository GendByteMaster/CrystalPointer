use super::accel::{AccelConfig, AccelState};
use super::direction::DirectionKey;
use super::motion::compute_delta;
use super::state::{EngineState, Modifiers, MouseButton};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModifierKey {
    Fast,
    Slow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    ToggleActive,
    DirectionPress(DirectionKey),
    DirectionRelease(DirectionKey),
    ModifierPress(ModifierKey),
    ModifierRelease(ModifierKey),
    SetActiveButton(MouseButton),
    Click,
    ButtonDown,
    ButtonUp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Move { dx: f32, dy: f32 },
    ButtonDown(MouseButton),
    ButtonUp(MouseButton),
    Click(MouseButton),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineConfig {
    pub base_speed: f32,
    pub accel_rate: f32,
    pub max_speed: f32,
    pub fast_multiplier: f32,
    pub slow_multiplier: f32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            base_speed: 600.0,
            accel_rate: 1200.0,
            max_speed: 2400.0,
            fast_multiplier: 2.5,
            slow_multiplier: 0.25,
        }
    }
}

#[derive(Debug)]
pub struct Engine {
    config: EngineConfig,
    state: EngineState,
    accel: AccelState,
}

impl Engine {
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            state: EngineState::new(),
            accel: AccelState::new(),
        }
    }

    pub fn state(&self) -> &EngineState {
        &self.state
    }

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
            Action::Click => self.emit_if_active(Command::Click(self.state.active_button)),
            Action::ButtonDown => {
                self.emit_if_active(Command::ButtonDown(self.state.active_button))
            }
            Action::ButtonUp => self.emit_if_active(Command::ButtonUp(self.state.active_button)),
        }
    }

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
        let (dx, dy) = compute_delta(direction, speed, dt);
        vec![Command::Move { dx, dy }]
    }

    fn emit_if_active(&self, command: Command) -> Vec<Command> {
        if self.state.active {
            vec![command]
        } else {
            Vec::new()
        }
    }
}

fn set_modifier(modifiers: &mut Modifiers, key: ModifierKey, pressed: bool) {
    match key {
        ModifierKey::Fast => modifiers.fast = pressed,
        ModifierKey::Slow => modifiers.slow = pressed,
    }
}

fn apply_modifiers(mut speed: f32, modifiers: Modifiers, config: EngineConfig) -> f32 {
    if modifiers.fast {
        speed *= config.fast_multiplier;
    }
    if modifiers.slow {
        speed *= config.slow_multiplier;
    }
    speed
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
