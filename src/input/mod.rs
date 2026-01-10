//! Input backends for platform-specific key capture.

pub mod traits;
pub mod windows;
pub mod linux;
pub mod macos;
pub mod noop;

pub use traits::{InputBackend, KeyCode, KeyEvent, KeyState};
