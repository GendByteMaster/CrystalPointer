use std::time::{Duration, Instant};

use crate::config::{Config, ConfigError};
use crate::core::engine::{Command, Engine};
use crate::core::timing::TickTimer;
use crate::input::InputBackend;
use crate::mapping::{Keymap, KeymapError};
use crate::pointer::{PointerBackend, PointerCommandError};

#[derive(Debug)]
pub enum AppError {
    Config(ConfigError),
    Keymap(KeymapError),
    Pointer(PointerCommandError),
}

pub struct App<I: InputBackend, P: PointerBackend> {
    engine: Engine,
    input: I,
    pointer: P,
    keymap: Keymap,
    timer: TickTimer,
}

impl<I: InputBackend, P: PointerBackend> App<I, P> {
    pub fn new(config: Config, input: I, pointer: P) -> Result<Self, AppError> {
        let keymap = Keymap::from_config(&config).map_err(AppError::Keymap)?;
        let engine = Engine::new(config.engine.to_engine_config());
        let timer = TickTimer::new(config.tick_hz);

        Ok(Self {
            engine,
            input,
            pointer,
            keymap,
            timer,
        })
    }

    pub fn update(&mut self, elapsed: f32) -> Result<(), AppError> {
        let events = self.input.poll_events();
        for event in events {
            eprintln!("Key event: {:?}", event);
            let actions = self.keymap.map_event(event);
            for action in actions {
                let commands = self.engine.handle_action(action);
                self.dispatch(commands)?;
            }
        }

        let ticks = self.timer.advance(elapsed);
        for _ in 0..ticks {
            let commands = self.engine.tick(self.timer.tick_dt());
            self.dispatch(commands)?;
        }

        Ok(())
    }

    pub fn run_for(&mut self, duration: Duration) -> Result<(), AppError> {
        let start = Instant::now();
        let mut last = start;
        while Instant::now().duration_since(start) < duration {
            let now = Instant::now();
            let elapsed = now.duration_since(last).as_secs_f32();
            last = now;
            self.update(elapsed)?;
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }

    fn dispatch(&mut self, commands: Vec<Command>) -> Result<(), AppError> {
        for command in commands {
            self.pointer
                .handle_command(command)
                .map_err(AppError::Pointer)?;
        }
        Ok(())
    }
}

impl From<ConfigError> for AppError {
    fn from(value: ConfigError) -> Self {
        AppError::Config(value)
    }
}
