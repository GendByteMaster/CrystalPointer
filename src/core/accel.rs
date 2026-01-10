//! Acceleration modeling for the movement engine.

use crate::util::math::clamp_f32;

/// Input configuration for the acceleration curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccelConfig {
    pub base_speed: f32,
    pub accel_rate: f32,
    pub max_speed: f32,
}

/// Accumulated acceleration state for held movement.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct AccelState {
    held_time: f32,
}

impl AccelState {
    /// Create a new acceleration state with zero hold time.
    pub fn new() -> Self {
        Self { held_time: 0.0 }
    }

    /// Reset the accumulated hold time.
    pub fn reset(&mut self) {
        self.held_time = 0.0;
    }

    /// Advance the hold time by the elapsed delta.
    pub fn advance(&mut self, dt: f32) {
        self.held_time += dt;
    }

    /// Compute the current speed for the accumulated hold time.
    pub fn speed(&self, config: AccelConfig) -> f32 {
        let raw = config.base_speed + config.accel_rate * self.held_time;
        clamp_f32(raw, 0.0, config.max_speed)
    }
}

#[cfg(test)]
mod tests {
    use super::{AccelConfig, AccelState};

    #[test]
    fn speed_clamps_at_max() {
        let mut state = AccelState::new();
        state.advance(10.0);

        let speed = state.speed(AccelConfig {
            base_speed: 100.0,
            accel_rate: 50.0,
            max_speed: 200.0,
        });

        assert_eq!(speed, 200.0);
    }
}
