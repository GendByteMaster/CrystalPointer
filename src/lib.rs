//! CrystalPointer core library.
//!
//! This crate exposes the platform-agnostic engine plus input and pointer
//! backend traits so the binary and any UI can orchestrate the loop.

pub mod core;
pub mod input;
pub mod mapping;
pub mod pointer;
pub mod app;
pub mod config;
pub mod util;
