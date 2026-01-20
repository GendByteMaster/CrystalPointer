//! Windows input backend using a low-level keyboard hook plus polling.

#[cfg(windows)]
mod imp {
    use std::sync::{Mutex, OnceLock};
    use std::thread;

    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, GetKeyState, VK_ADD, VK_CLEAR, VK_CONTROL, VK_DECIMAL, VK_DELETE,
        VK_DIVIDE, VK_DOWN, VK_END, VK_HOME, VK_INSERT, VK_LCONTROL, VK_LEFT, VK_LSHIFT,
        VK_MENU, VK_MULTIPLY, VK_NEXT, VK_NUMLOCK, VK_NUMPAD0, VK_NUMPAD1, VK_NUMPAD2,
        VK_NUMPAD3, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_NUMPAD7, VK_NUMPAD8, VK_NUMPAD9,
        VK_PRIOR, VK_RCONTROL, VK_RSHIFT, VK_RIGHT, VK_SHIFT, VK_SUBTRACT, VK_UP,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, SetWindowsHookExW,
        TranslateMessage, HC_ACTION, LLKHF_EXTENDED, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
        WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    use super::super::traits::{InputBackend, KeyCode, KeyEvent, KeyState};

    /// Shared queue for events captured in the hook thread.
    static EVENT_QUEUE: OnceLock<Mutex<Vec<KeyEvent>>> = OnceLock::new();

    /// Keys that are polled each frame to avoid missing state changes.
    const POLLED_KEYS: [KeyCode; 18] = [
        KeyCode::Numpad0,
        KeyCode::Numpad1,
        KeyCode::Numpad2,
        KeyCode::Numpad3,
        KeyCode::Numpad4,
        KeyCode::Numpad5,
        KeyCode::Numpad6,
        KeyCode::Numpad7,
        KeyCode::Numpad8,
        KeyCode::Numpad9,
        KeyCode::NumpadDecimal,
        KeyCode::NumpadDivide,
        KeyCode::NumpadMultiply,
        KeyCode::NumpadSubtract,
        KeyCode::NumpadAdd,
        KeyCode::NumLock,
        KeyCode::Shift,
        KeyCode::Ctrl,
    ];

    /// Windows input backend with a hook thread and cached key states.
    pub struct WindowsInput {
        _thread: thread::JoinHandle<()>,
        last_states: [bool; POLLED_KEYS.len()],
    }

    impl WindowsInput {
        /// Spawn the keyboard hook thread and initialize key states.
        pub fn new() -> Self {
            let _ = EVENT_QUEUE.set(Mutex::new(Vec::new()));
            let thread = thread::spawn(|| unsafe {
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), HINSTANCE::default(), 0);
                let Ok(_hook) = hook else {
                    eprintln!("Failed to install keyboard hook.");
                    return;
                };

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).into() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            });

            let mut input = Self {
                _thread: thread,
                last_states: [false; POLLED_KEYS.len()],
            };
            input.sync_states();
            input
        }
    }

    impl InputBackend for WindowsInput {
        /// Drain queued hook events and synthesize any missed transitions.
        fn poll_events(&mut self) -> Vec<KeyEvent> {
            let mut events = Vec::new();
            if let Some(queue) = EVENT_QUEUE.get() {
                let mut guard = queue.lock().expect("event queue mutex poisoned");
                std::mem::swap(&mut *guard, &mut events);
            }

            for event in &events {
                self.update_state(*event);
            }

            self.append_polled_events(&mut events);
            events
        }
    }

    /// Low-level keyboard hook callback.
    unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let message = wparam.0 as u32;
            let state = match message {
                WM_KEYDOWN | WM_SYSKEYDOWN => Some(KeyState::Pressed),
                WM_KEYUP | WM_SYSKEYUP => Some(KeyState::Released),
                _ => None,
            };

            if let Some(state) = state {
                let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
                let is_extended = (info.flags & LLKHF_EXTENDED).0 != 0;
                if let Some(code) = map_vk_code(info.vkCode, is_extended) {
                    if let Some(queue) = EVENT_QUEUE.get() {
                        queue
                            .lock()
                            .expect("event queue mutex poisoned")
                            .push(KeyEvent { code, state });
                    }
                }
            }
        }

        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }

    /// Map Windows virtual key codes to internal key codes.
    fn map_vk_code(vk: u32, is_extended: bool) -> Option<KeyCode> {
        match vk {
            code if code == VK_NUMPAD0.0 as u32 => Some(KeyCode::Numpad0),
            code if code == VK_NUMPAD1.0 as u32 => Some(KeyCode::Numpad1),
            code if code == VK_NUMPAD2.0 as u32 => Some(KeyCode::Numpad2),
            code if code == VK_NUMPAD3.0 as u32 => Some(KeyCode::Numpad3),
            code if code == VK_NUMPAD4.0 as u32 => Some(KeyCode::Numpad4),
            code if code == VK_NUMPAD5.0 as u32 => Some(KeyCode::Numpad5),
            code if code == VK_NUMPAD6.0 as u32 => Some(KeyCode::Numpad6),
            code if code == VK_NUMPAD7.0 as u32 => Some(KeyCode::Numpad7),
            code if code == VK_NUMPAD8.0 as u32 => Some(KeyCode::Numpad8),
            code if code == VK_NUMPAD9.0 as u32 => Some(KeyCode::Numpad9),
            code if code == VK_DECIMAL.0 as u32 => Some(KeyCode::NumpadDecimal),
            code if code == VK_DIVIDE.0 as u32 => Some(KeyCode::NumpadDivide),
            code if code == VK_MULTIPLY.0 as u32 => Some(KeyCode::NumpadMultiply),
            code if code == VK_SUBTRACT.0 as u32 => Some(KeyCode::NumpadSubtract),
            code if code == VK_ADD.0 as u32 => Some(KeyCode::NumpadAdd),
            code if code == VK_NUMLOCK.0 as u32 => Some(KeyCode::NumLock),
            code if code == VK_SHIFT.0 as u32 || code == VK_LSHIFT.0 as u32 || code == VK_RSHIFT.0 as u32 => {
                Some(KeyCode::Shift)
            }
            code if code == VK_CONTROL.0 as u32 || code == VK_LCONTROL.0 as u32 || code == VK_RCONTROL.0 as u32 => {
                Some(KeyCode::Ctrl)
            }
            code if code == VK_MENU.0 as u32 => None,
            _ => {
                let numlock_on = numlock_is_on();
                // Allow extended navigation VKs when NumLock is off so keypad still maps.
                if is_extended && numlock_on {
                    return None;
                }
                match vk {
                    code if code == VK_INSERT.0 as u32 => Some(KeyCode::Numpad0),
                    code if code == VK_END.0 as u32 => Some(KeyCode::Numpad1),
                    code if code == VK_DOWN.0 as u32 => Some(KeyCode::Numpad2),
                    code if code == VK_NEXT.0 as u32 => Some(KeyCode::Numpad3),
                    code if code == VK_LEFT.0 as u32 => Some(KeyCode::Numpad4),
                    code if code == VK_CLEAR.0 as u32 => Some(KeyCode::Numpad5),
                    code if code == VK_RIGHT.0 as u32 => Some(KeyCode::Numpad6),
                    code if code == VK_HOME.0 as u32 => Some(KeyCode::Numpad7),
                    code if code == VK_UP.0 as u32 => Some(KeyCode::Numpad8),
                    code if code == VK_PRIOR.0 as u32 => Some(KeyCode::Numpad9),
                    code if code == VK_DELETE.0 as u32 => Some(KeyCode::NumpadDecimal),
                    _ => None,
                }
            }
        }
    }

    impl WindowsInput {
        /// Snapshot the current key states for the polled key set.
        fn sync_states(&mut self) {
            let numlock_on = numlock_is_on();
            for (index, code) in POLLED_KEYS.iter().enumerate() {
                self.last_states[index] = key_is_down(*code, numlock_on);
            }
        }

        /// Update cached state for keys observed via hook events.
        fn update_state(&mut self, event: KeyEvent) {
            if let Some(index) = key_index(event.code) {
                self.last_states[index] = event.state == KeyState::Pressed;
            }
        }

        /// Add synthesized events when polling detects a state change.
        fn append_polled_events(&mut self, events: &mut Vec<KeyEvent>) {
            let numlock_on = numlock_is_on();
            for (index, code) in POLLED_KEYS.iter().enumerate() {
                let is_down = key_is_down(*code, numlock_on);
                let was_down = self.last_states[index];
                if is_down != was_down {
                    self.last_states[index] = is_down;
                    events.push(KeyEvent {
                        code: *code,
                        state: if is_down {
                            KeyState::Pressed
                        } else {
                            KeyState::Released
                        },
                    });
                }
            }
        }
    }

    /// Read async key state and normalize by numlock mode.
    fn key_is_down(code: KeyCode, numlock_on: bool) -> bool {
        let primary_vk = vk_for_code(code, numlock_on);
        let state = unsafe { GetAsyncKeyState(primary_vk) } as u16;
        if (state & 0x8000) != 0 {
            return true;
        }
        if numlock_on {
            return false;
        }
        let fallback_vk = vk_for_code(code, true);
        if fallback_vk == primary_vk {
            return false;
        }
        let fallback_state = unsafe { GetAsyncKeyState(fallback_vk) } as u16;
        (fallback_state & 0x8000) != 0
    }

    /// Resolve the index into the polled key array, if tracked.
    fn key_index(code: KeyCode) -> Option<usize> {
        POLLED_KEYS.iter().position(|&key| key == code)
    }

    /// Map internal codes to Windows virtual key codes.
    fn vk_for_code(code: KeyCode, numlock_on: bool) -> i32 {
        match code {
            KeyCode::Numpad0 => {
                if numlock_on {
                    VK_NUMPAD0.0 as i32
                } else {
                    VK_INSERT.0 as i32
                }
            }
            KeyCode::Numpad1 => {
                if numlock_on {
                    VK_NUMPAD1.0 as i32
                } else {
                    VK_END.0 as i32
                }
            }
            KeyCode::Numpad2 => {
                if numlock_on {
                    VK_NUMPAD2.0 as i32
                } else {
                    VK_DOWN.0 as i32
                }
            }
            KeyCode::Numpad3 => {
                if numlock_on {
                    VK_NUMPAD3.0 as i32
                } else {
                    VK_NEXT.0 as i32
                }
            }
            KeyCode::Numpad4 => {
                if numlock_on {
                    VK_NUMPAD4.0 as i32
                } else {
                    VK_LEFT.0 as i32
                }
            }
            KeyCode::Numpad5 => {
                if numlock_on {
                    VK_NUMPAD5.0 as i32
                } else {
                    VK_CLEAR.0 as i32
                }
            }
            KeyCode::Numpad6 => {
                if numlock_on {
                    VK_NUMPAD6.0 as i32
                } else {
                    VK_RIGHT.0 as i32
                }
            }
            KeyCode::Numpad7 => {
                if numlock_on {
                    VK_NUMPAD7.0 as i32
                } else {
                    VK_HOME.0 as i32
                }
            }
            KeyCode::Numpad8 => {
                if numlock_on {
                    VK_NUMPAD8.0 as i32
                } else {
                    VK_UP.0 as i32
                }
            }
            KeyCode::Numpad9 => {
                if numlock_on {
                    VK_NUMPAD9.0 as i32
                } else {
                    VK_PRIOR.0 as i32
                }
            }
            KeyCode::NumpadDecimal => {
                if numlock_on {
                    VK_DECIMAL.0 as i32
                } else {
                    VK_DELETE.0 as i32
                }
            }
            KeyCode::NumpadDivide => VK_DIVIDE.0 as i32,
            KeyCode::NumpadMultiply => VK_MULTIPLY.0 as i32,
            KeyCode::NumpadSubtract => VK_SUBTRACT.0 as i32,
            KeyCode::NumpadAdd => VK_ADD.0 as i32,
            KeyCode::NumLock => VK_NUMLOCK.0 as i32,
            KeyCode::Shift => VK_SHIFT.0 as i32,
            KeyCode::Ctrl => VK_CONTROL.0 as i32,
        }
    }

    /// Check whether NumLock is currently enabled.
    fn numlock_is_on() -> bool {
        let state = unsafe { GetKeyState(VK_NUMLOCK.0 as i32) };
        (state & 1) != 0
    }
}

#[cfg(not(windows))]
mod imp {
    use super::super::traits::{InputBackend, KeyEvent};

    /// Placeholder Windows input for non-Windows targets.
    pub struct WindowsInput;

    impl WindowsInput {
        /// Construct a no-op Windows input backend.
        pub fn new() -> Self {
            Self
        }
    }

    impl InputBackend for WindowsInput {
        /// Returns no events on non-Windows targets.
        fn poll_events(&mut self) -> Vec<KeyEvent> {
            Vec::new()
        }
    }
}

pub use imp::WindowsInput;
