# CrystalPointer Agents Guide

This file is a lightweight orientation for anyone working in this repo.
Keep it concise and up to date as the project evolves.

## Project summary
- Cross-platform, numpad-based cursor control engine written in Rust.
- Windows Mouse Keys style behavior: continuous movement, diagonals, clicks, drag.
- Tick-based motion (not key repeat driven).
- Core logic is platform-independent; OS backends are adapters.

## Architecture
[ Input Backend ] -> [ Core Engine ] -> [ Pointer Backend ]

- Core: state, timing, motion, acceleration, mapping.
- Input backends: keyboard event capture per OS.
- Pointer backends: cursor/mouse event emission per OS.

## Repo structure
- `src/core/`: platform-independent logic (engine/state/motion/accel).
- `src/input/`: input backends per OS.
- `src/pointer/`: pointer backends per OS.
- `src/mapping/`: keymap from numpad to actions.
- `config/`: default TOML config.

## Conventions
- Keep core free of OS-specific code.
- Use tick-loop for movement; modifiers apply dynamically.
- Normalize diagonal speed.

## Common commands
- Build: `cargo build`
- Test: `cargo test`

