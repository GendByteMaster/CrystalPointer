//! Tick timing helper for fixed-step simulation.

/// Fixed-step timer that converts elapsed time into whole ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TickTimer {
    tick_dt: f32,
    accumulator: f32,
}

impl TickTimer {
    /// Create a timer configured for the given tick rate (Hz).
    pub fn new(tick_hz: u32) -> Self {
        let tick_dt = 1.0 / tick_hz as f32;
        Self {
            tick_dt,
            accumulator: 0.0,
        }
    }

    /// Duration of a single tick, in seconds.
    pub fn tick_dt(&self) -> f32 {
        self.tick_dt
    }

    /// Add elapsed time and return how many ticks should be processed.
    pub fn advance(&mut self, elapsed: f32) -> usize {
        self.accumulator += elapsed;
        if self.accumulator < self.tick_dt {
            return 0;
        }

        let ticks = (self.accumulator / self.tick_dt).floor() as usize;
        self.accumulator -= ticks as f32 * self.tick_dt;
        ticks
    }
}

#[cfg(test)]
mod tests {
    use super::TickTimer;

    #[test]
    fn accumulates_ticks() {
        let mut timer = TickTimer::new(10);
        assert_eq!(timer.advance(0.05), 0);
        assert_eq!(timer.advance(0.05), 1);
    }
}
