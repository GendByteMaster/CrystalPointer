//! Windows pointer backend using SendInput.

use crate::core::engine::Command;
use crate::core::state::MouseButton;
use super::traits::{PointerBackend, PointerCommandError};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEINPUT, MOUSE_EVENT_FLAGS,
};

/// Windows pointer backend with fractional movement accumulation.
pub struct WindowsPointer {
    remainder_x: f32,
    remainder_y: f32,
}

impl WindowsPointer {
    /// Create a new Windows pointer backend.
    pub fn new() -> Self {
        Self {
            remainder_x: 0.0,
            remainder_y: 0.0,
        }
    }

    /// Move the cursor by fractional deltas, accumulating remainder.
    fn move_relative(&mut self, dx: f32, dy: f32) -> Result<(), PointerCommandError> {
        // Accumulate sub-pixel movement so we do not lose small deltas.
        let total_x = dx + self.remainder_x;
        let total_y = dy + self.remainder_y;

        let move_x = total_x.trunc() as i32;
        let move_y = total_y.trunc() as i32;

        self.remainder_x = total_x - move_x as f32;
        self.remainder_y = total_y - move_y as f32;

        if move_x == 0 && move_y == 0 {
            return Ok(());
        }

        // Engine coordinates use +Y as up; Windows expects +Y as down.
        send_mouse_input(MOUSEEVENTF_MOVE, move_x, -move_y, 0)
    }

    /// Map logical buttons to Windows mouse event flags.
    fn button_flags(button: MouseButton, down: bool) -> MOUSE_EVENT_FLAGS {
        match (button, down) {
            (MouseButton::Left, true) => MOUSEEVENTF_LEFTDOWN,
            (MouseButton::Left, false) => MOUSEEVENTF_LEFTUP,
            (MouseButton::Right, true) => MOUSEEVENTF_RIGHTDOWN,
            (MouseButton::Right, false) => MOUSEEVENTF_RIGHTUP,
            (MouseButton::Middle, true) => MOUSEEVENTF_MIDDLEDOWN,
            (MouseButton::Middle, false) => MOUSEEVENTF_MIDDLEUP,
        }
    }
}

impl PointerBackend for WindowsPointer {
    /// Translate engine commands into SendInput calls.
    fn handle_command(&mut self, command: Command) -> Result<(), PointerCommandError> {
        match command {
            Command::Move { dx, dy } => self.move_relative(dx, dy),
            Command::ButtonDown(button) => {
                let flags = Self::button_flags(button, true);
                send_mouse_input(flags, 0, 0, 0)
            }
            Command::ButtonUp(button) => {
                let flags = Self::button_flags(button, false);
                send_mouse_input(flags, 0, 0, 0)
            }
            Command::Click(button) => {
                let down = Self::button_flags(button, true);
                let up = Self::button_flags(button, false);
                send_mouse_inputs(&[
                    build_mouse_input(down, 0, 0, 0),
                    build_mouse_input(up, 0, 0, 0),
                ])
            }
        }
    }
}

/// Build a Windows INPUT struct for mouse events.
fn build_mouse_input(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: u32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Send a single mouse input event.
fn send_mouse_input(
    flags: MOUSE_EVENT_FLAGS,
    dx: i32,
    dy: i32,
    data: u32,
) -> Result<(), PointerCommandError> {
    send_mouse_inputs(&[build_mouse_input(flags, dx, dy, data)])
}

/// Send multiple mouse input events in a single call.
fn send_mouse_inputs(inputs: &[INPUT]) -> Result<(), PointerCommandError> {
    let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent != inputs.len() as u32 {
        return Err(PointerCommandError {
            message: "SendInput failed to inject mouse input".to_string(),
        });
    }
    Ok(())
}
