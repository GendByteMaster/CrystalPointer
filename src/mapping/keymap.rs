//! Translate raw input events into engine actions.

use crate::core::direction::DirectionKey;
use crate::core::engine::{Action, ModifierKey};
use crate::core::state::MouseButton;
use crate::input::{KeyCode, KeyEvent, KeyState};
use crate::config::{Config, KeyBindings};

/// Keymap constructed from configuration.
#[derive(Debug)]
pub struct Keymap {
    bindings: KeyBindings,
}

/// Errors encountered while building the keymap.
#[derive(Debug)]
pub struct KeymapError {
    pub message: String,
}

impl Keymap {
    /// Build a keymap from the loaded configuration.
    pub fn from_config(config: &Config) -> Result<Self, KeymapError> {
        let bindings = KeyBindings::try_from(&config.bindings)?;
        Ok(Self { bindings })
    }

    /// Map a key event into one or more engine actions.
    pub fn map_event(&self, event: KeyEvent) -> Vec<Action> {
        let mut actions = Vec::new();

        if event.code == self.bindings.toggle && event.state == KeyState::Pressed {
            actions.push(Action::ToggleActive);
            return actions;
        }

        let direction_actions = map_direction(event, &self.bindings);
        if !direction_actions.is_empty() {
            actions.extend(direction_actions);
            return actions;
        }

        if let Some(action) = map_modifier(event, &self.bindings) {
            actions.push(action);
            return actions;
        }

        if event.state == KeyState::Pressed {
            if event.code == self.bindings.click {
                actions.push(Action::Click);
            } else if event.code == self.bindings.double_click {
                actions.push(Action::DoubleClick);
            } else if event.code == self.bindings.button_down {
                actions.push(Action::ButtonDown);
            } else if event.code == self.bindings.button_up {
                actions.push(Action::ButtonUp);
            } else if event.code == self.bindings.select_left {
                actions.push(Action::SetActiveButton(MouseButton::Left));
            } else if event.code == self.bindings.select_right {
                actions.push(Action::SetActiveButton(MouseButton::Right));
            } else if event.code == self.bindings.select_middle {
                actions.push(Action::SetActiveButton(MouseButton::Middle));
            }
        }

        actions
    }
}

/// Map directional keys to press/release actions.
fn map_direction(event: KeyEvent, bindings: &KeyBindings) -> Vec<Action> {
    let pressed = event.state == KeyState::Pressed;
    let mut dirs = Vec::new();

    if event.code == bindings.up {
        dirs.push(DirectionKey::Up);
    } else if event.code == bindings.down {
        dirs.push(DirectionKey::Down);
    } else if event.code == bindings.left {
        dirs.push(DirectionKey::Left);
    } else if event.code == bindings.right {
        dirs.push(DirectionKey::Right);
    } else if event.code == bindings.up_left {
        dirs.push(DirectionKey::Up);
        dirs.push(DirectionKey::Left);
    } else if event.code == bindings.up_right {
        dirs.push(DirectionKey::Up);
        dirs.push(DirectionKey::Right);
    } else if event.code == bindings.down_left {
        dirs.push(DirectionKey::Down);
        dirs.push(DirectionKey::Left);
    } else if event.code == bindings.down_right {
        dirs.push(DirectionKey::Down);
        dirs.push(DirectionKey::Right);
    }

    if dirs.is_empty() {
        return Vec::new();
    }

    dirs.into_iter()
        .map(|dir| {
            if pressed {
                Action::DirectionPress(dir)
            } else {
                Action::DirectionRelease(dir)
            }
        })
        .collect()
}

/// Map modifier key presses and releases.
fn map_modifier(event: KeyEvent, bindings: &KeyBindings) -> Option<Action> {
    let pressed = event.state == KeyState::Pressed;
    if event.code == bindings.fast_modifier {
        return Some(if pressed {
            Action::ModifierPress(ModifierKey::Fast)
        } else {
            Action::ModifierRelease(ModifierKey::Fast)
        });
    }
    if event.code == bindings.slow_modifier {
        return Some(if pressed {
            Action::ModifierPress(ModifierKey::Slow)
        } else {
            Action::ModifierRelease(ModifierKey::Slow)
        });
    }
    None
}

/// Parse a key binding string into an internal key code.
impl TryFrom<&crate::config::KeyBindingsConfig> for KeyBindings {
    type Error = KeymapError;

    fn try_from(config: &crate::config::KeyBindingsConfig) -> Result<Self, Self::Error> {
        Ok(Self {
            toggle: parse_key_code(&config.toggle)?,
            up: parse_key_code(&config.up)?,
            down: parse_key_code(&config.down)?,
            left: parse_key_code(&config.left)?,
            right: parse_key_code(&config.right)?,
            up_left: parse_key_code(&config.up_left)?,
            up_right: parse_key_code(&config.up_right)?,
            down_left: parse_key_code(&config.down_left)?,
            down_right: parse_key_code(&config.down_right)?,
            click: parse_key_code(&config.click)?,
            double_click: parse_key_code(&config.double_click)?,
            button_down: parse_key_code(&config.button_down)?,
            button_up: parse_key_code(&config.button_up)?,
            select_left: parse_key_code(&config.select_left)?,
            select_right: parse_key_code(&config.select_right)?,
            select_middle: parse_key_code(&config.select_middle)?,
            fast_modifier: parse_key_code(&config.fast_modifier)?,
            slow_modifier: parse_key_code(&config.slow_modifier)?,
        })
    }
}

/// Convert a string such as "Numpad8" into a KeyCode.
fn parse_key_code(value: &str) -> Result<KeyCode, KeymapError> {
    let normalized = value.trim().to_ascii_lowercase();
    let code = match normalized.as_str() {
        "numpad0" | "0" => KeyCode::Numpad0,
        "numpad1" | "1" => KeyCode::Numpad1,
        "numpad2" | "2" => KeyCode::Numpad2,
        "numpad3" | "3" => KeyCode::Numpad3,
        "numpad4" | "4" => KeyCode::Numpad4,
        "numpad5" | "5" => KeyCode::Numpad5,
        "numpad6" | "6" => KeyCode::Numpad6,
        "numpad7" | "7" => KeyCode::Numpad7,
        "numpad8" | "8" => KeyCode::Numpad8,
        "numpad9" | "9" => KeyCode::Numpad9,
        "numpaddecimal" | "." | "," => KeyCode::NumpadDecimal,
        "numpaddivide" | "/" => KeyCode::NumpadDivide,
        "numpadmultiply" | "*" => KeyCode::NumpadMultiply,
        "numpadsubtract" | "-" => KeyCode::NumpadSubtract,
        "numpadadd" | "+" => KeyCode::NumpadAdd,
        "numlock" => KeyCode::NumLock,
        "shift" => KeyCode::Shift,
        "ctrl" => KeyCode::Ctrl,
        _ => {
            return Err(KeymapError {
                message: format!("unknown key code: {value}"),
            })
        }
    };
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::{parse_key_code, Keymap};
    use crate::config::Config;
    use crate::input::{KeyCode, KeyEvent, KeyState};

    #[test]
    fn toggle_maps_to_action() {
        let config = Config::default();
        let keymap = Keymap::from_config(&config).expect("valid keymap");

        let actions = keymap.map_event(KeyEvent {
            code: KeyCode::NumLock,
            state: KeyState::Pressed,
        });

        assert_eq!(actions.len(), 1);
    }

    #[test]
    fn symbol_aliases_parse() {
        let cases = [
            ("/", KeyCode::NumpadDivide),
            ("*", KeyCode::NumpadMultiply),
            ("-", KeyCode::NumpadSubtract),
            ("+", KeyCode::NumpadAdd),
            (".", KeyCode::NumpadDecimal),
            (",", KeyCode::NumpadDecimal),
        ];

        for (input, expected) in cases {
            let code = parse_key_code(input).expect("alias should parse");
            assert_eq!(code, expected, "alias {}", input);
        }
    }

    #[test]
    fn digit_aliases_parse() {
        let cases = [
            ("0", KeyCode::Numpad0),
            ("1", KeyCode::Numpad1),
            ("2", KeyCode::Numpad2),
            ("3", KeyCode::Numpad3),
            ("4", KeyCode::Numpad4),
            ("5", KeyCode::Numpad5),
            ("6", KeyCode::Numpad6),
            ("7", KeyCode::Numpad7),
            ("8", KeyCode::Numpad8),
            ("9", KeyCode::Numpad9),
        ];

        for (input, expected) in cases {
            let code = parse_key_code(input).expect("alias should parse");
            assert_eq!(code, expected, "alias {}", input);
        }
    }
}
