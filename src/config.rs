use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::core::engine::EngineConfig;
use crate::input::KeyCode;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub tick_hz: u32,
    pub engine: EngineSettings,
    pub bindings: KeyBindingsConfig,
}

#[derive(Debug)]
pub struct ConfigError {
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EngineSettings {
    pub base_speed: f32,
    pub accel_rate: f32,
    pub max_speed: f32,
    pub fast_multiplier: f32,
    pub slow_multiplier: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeyBindingsConfig {
    pub toggle: String,
    pub up: String,
    pub down: String,
    pub left: String,
    pub right: String,
    pub up_left: String,
    pub up_right: String,
    pub down_left: String,
    pub down_right: String,
    pub click: String,
    pub button_down: String,
    pub button_up: String,
    pub select_left: String,
    pub select_right: String,
    pub select_middle: String,
    pub fast_modifier: String,
    pub slow_modifier: String,
}

#[derive(Debug, Clone)]
pub struct KeyBindings {
    pub toggle: KeyCode,
    pub up: KeyCode,
    pub down: KeyCode,
    pub left: KeyCode,
    pub right: KeyCode,
    pub up_left: KeyCode,
    pub up_right: KeyCode,
    pub down_left: KeyCode,
    pub down_right: KeyCode,
    pub click: KeyCode,
    pub button_down: KeyCode,
    pub button_up: KeyCode,
    pub select_left: KeyCode,
    pub select_right: KeyCode,
    pub select_middle: KeyCode,
    pub fast_modifier: KeyCode,
    pub slow_modifier: KeyCode,
}

impl Config {
    pub fn load_from_path<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path.as_ref()).map_err(|err| ConfigError {
            message: format!("failed to read config: {err}"),
        })?;
        toml::from_str(&content).map_err(|err| ConfigError {
            message: format!("failed to parse config: {err}"),
        })
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tick_hz: 120,
            engine: EngineSettings {
                base_speed: 600.0,
                accel_rate: 1200.0,
                max_speed: 2400.0,
                fast_multiplier: 2.5,
                slow_multiplier: 0.25,
            },
            bindings: KeyBindingsConfig {
                toggle: "NumLock".to_string(),
                up: "Numpad8".to_string(),
                down: "Numpad2".to_string(),
                left: "Numpad4".to_string(),
                right: "Numpad6".to_string(),
                up_left: "Numpad7".to_string(),
                up_right: "Numpad9".to_string(),
                down_left: "Numpad1".to_string(),
                down_right: "Numpad3".to_string(),
                click: "Numpad5".to_string(),
                button_down: "Numpad0".to_string(),
                button_up: "NumpadDecimal".to_string(),
                select_left: "NumpadDivide".to_string(),
                select_right: "NumpadMultiply".to_string(),
                select_middle: "NumpadSubtract".to_string(),
                fast_modifier: "Shift".to_string(),
                slow_modifier: "Ctrl".to_string(),
            },
        }
    }
}

impl EngineSettings {
    pub fn to_engine_config(&self) -> EngineConfig {
        EngineConfig {
            base_speed: self.base_speed,
            accel_rate: self.accel_rate,
            max_speed: self.max_speed,
            fast_multiplier: self.fast_multiplier,
            slow_multiplier: self.slow_multiplier,
        }
    }
}

