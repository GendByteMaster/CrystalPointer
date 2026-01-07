#[cfg(windows)]
mod imp {
    use std::sync::{Mutex, OnceLock};
    use std::thread;

    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        VK_ADD, VK_CONTROL, VK_DECIMAL, VK_DIVIDE, VK_LCONTROL, VK_LSHIFT, VK_MENU, VK_MULTIPLY,
        VK_NUMLOCK, VK_NUMPAD0, VK_NUMPAD1, VK_NUMPAD2, VK_NUMPAD3, VK_NUMPAD4, VK_NUMPAD5,
        VK_NUMPAD6, VK_NUMPAD7, VK_NUMPAD8, VK_NUMPAD9, VK_RCONTROL, VK_RSHIFT, VK_SHIFT,
        VK_SUBTRACT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, SetWindowsHookExW,
        TranslateMessage, HC_ACTION, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
        WM_SYSKEYUP,
    };

    use super::super::traits::{InputBackend, KeyCode, KeyEvent, KeyState};

    static EVENT_QUEUE: OnceLock<Mutex<Vec<KeyEvent>>> = OnceLock::new();

    pub struct WindowsInput {
        _thread: thread::JoinHandle<()>,
    }

    impl WindowsInput {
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

            Self { _thread: thread }
        }
    }

    impl InputBackend for WindowsInput {
        fn poll_events(&mut self) -> Vec<KeyEvent> {
            let Some(queue) = EVENT_QUEUE.get() else {
                return Vec::new();
            };
            let mut guard = queue.lock().expect("event queue mutex poisoned");
            let mut drained = Vec::new();
            std::mem::swap(&mut *guard, &mut drained);
            drained
        }
    }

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
                if let Some(code) = map_vk_code(info.vkCode) {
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

    fn map_vk_code(vk: u32) -> Option<KeyCode> {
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
            _ => None,
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::super::traits::{InputBackend, KeyEvent};

    pub struct WindowsInput;

    impl WindowsInput {
        pub fn new() -> Self {
            Self
        }
    }

    impl InputBackend for WindowsInput {
        fn poll_events(&mut self) -> Vec<KeyEvent> {
            Vec::new()
        }
    }
}

pub use imp::WindowsInput;
