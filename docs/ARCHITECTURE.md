# Architecture

CrystalPointer is a tick-based cursor engine. The core is platform-agnostic and
is wired to OS-specific input and pointer backends.

## Data Flow

[ Input Backend ] -> [ Keymap ] -> [ Core Engine ] -> [ Pointer Backend ]

1) `InputBackend::poll_events` returns `KeyEvent` values.
2) `Keymap::map_event` translates events into engine `Action`s.
3) `Engine::handle_action` mutates state and may emit `Command`s.
4) `Engine::tick` is called on a fixed cadence and emits movement commands.
5) `PointerBackend::handle_command` injects OS-specific mouse events.

## Core Modules

- `src/core/engine.rs` owns the motion configuration and emits commands.
- `src/core/state.rs` tracks active direction, modifiers, and selected button.
- `src/core/accel.rs` models acceleration while a direction is held.
- `src/core/motion.rs` converts direction + speed into per-tick deltas.
- `src/core/timing.rs` accumulates elapsed time into fixed ticks.
- `src/mapping/keymap.rs` resolves key bindings into actions.

## Timing

The runtime keeps a `TickTimer` configured by `tick_hz`. Each update call:

- drains input events and applies mapped actions
- advances the timer and runs `Engine::tick` for each elapsed step
- dispatches commands to the pointer backend

## Coordinate System

Engine motion uses +Y as up. The Windows pointer backend inverts Y before
calling `SendInput`, which expects +Y down.

## UI Integration

The Slint UI binds to engine state via properties and callbacks. On Windows,
the UI thread sends `Action` messages to a background engine thread and receives
state updates for the status view.
