//! Platform-agnostic engine primitives and runtime state.
//!
//! The core module hosts the tick-driven motion engine, state tracking,
//! acceleration math, and timing helpers. It is intentionally OS-agnostic.

pub mod accel;
pub mod direction;
pub mod engine;
pub mod motion;
pub mod state;
pub mod timing;
