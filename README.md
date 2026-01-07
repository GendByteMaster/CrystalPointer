# CrystalPointer

CrystalPointer is a cross-platform, numpad-based cursor control engine written
in Rust. It aims to deliver Windows Mouse Keys style behavior with continuous
movement, diagonals, clicks, and drag support, driven by a tick-based loop
rather than key-repeat.

## Status

- Core engine and key mapping are implemented.
- OS input/pointer backends are currently stubbed/no-op.
- The Slint UI is a configuration surface and exposes properties/callbacks for
  integration.

## Features

- Tick-based motion loop with acceleration
- Normalized diagonal speed
- Click, button down/up, and active-button selection
- Fast and precision modifiers
- Configurable TOML keymap
- OS backends as adapters (input and pointer)

## Architecture

[ Input Backend ] -> [ Core Engine ] -> [ Pointer Backend ]

The core holds state, timing, motion, acceleration, and mapping logic. Input
backends capture key events per OS, and pointer backends emit cursor/mouse
commands per OS.

## Repository layout

- `src/core/`: platform-independent logic (engine/state/motion/accel)
- `src/input/`: input backends per OS (currently stubbed)
- `src/pointer/`: pointer backends per OS (currently stubbed)
- `src/mapping/`: keymap from numpad to actions
- `config/`: default TOML config
- `ui/`: Slint UI definitions

## Requirements

- Rust toolchain (stable)
- Cargo

## Build

```bash
cargo build
```

## Run

```bash
cargo run
```

## CLI options

- `--config <path>`: load a custom TOML config
- `--run-for-ms <ms>`: run the engine loop for a fixed duration (headless)

Example:

```bash
cargo run -- --config config/default.toml
cargo run -- --run-for-ms 1000
```

## Configuration

Configuration is loaded from a TOML file (see `config/default.toml`).

### Top-level

- `tick_hz`: tick rate for the engine loop

### `[engine]`

- `base_speed`
- `accel_rate`
- `max_speed`
- `fast_multiplier`
- `slow_multiplier`

### `[bindings]`

Default mapping:

```toml
toggle = "NumLock"
up = "Numpad8"
down = "Numpad2"
left = "Numpad4"
right = "Numpad6"
up_left = "Numpad7"
up_right = "Numpad9"
down_left = "Numpad1"
down_right = "Numpad3"
click = "Numpad5"
button_down = "Numpad0"
button_up = "NumpadDecimal"
select_left = "NumpadDivide"
select_right = "NumpadMultiply"
select_middle = "NumpadSubtract"
fast_modifier = "Shift"
slow_modifier = "Ctrl"
```

Supported key codes include numpad digits, `NumpadDecimal`, `NumpadDivide`,
`NumpadMultiply`, `NumpadSubtract`, `NumpadAdd`, `NumLock`, `Shift`, and `Ctrl`.

## UI

The UI is built with Slint (`ui/main.slint`) and is designed to look and feel
like a native system utility.

## Development

- Build: `cargo build`
- Test: `cargo test`
- Run: `cargo run`
  
## Contributing

Keep core logic OS-agnostic and route platform-specific behavior through input
and pointer backends. Small, focused changes are preferred.
