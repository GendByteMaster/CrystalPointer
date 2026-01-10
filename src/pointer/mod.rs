//! Pointer backends for emitting cursor and button commands.

pub mod traits;
pub mod windows;
pub mod linux;
pub mod macos;
pub mod noop;

pub use traits::{PointerBackend, PointerCommandError};
