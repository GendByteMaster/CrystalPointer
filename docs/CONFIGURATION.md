# Configuration

CrystalPointer loads configuration from a TOML file. The default file lives at
`config/default.toml`.

## Top-Level

- `tick_hz`: engine tick rate in Hz (how often movement updates run)

## `[engine]`

- `base_speed`: starting speed when a direction is first held
- `accel_rate`: acceleration applied while a direction is held
- `max_speed`: clamp for accelerated movement
- `fast_multiplier`: multiplier applied when the fast modifier is held
- `slow_multiplier`: multiplier applied when the slow modifier is held

All speeds are expressed in logical units per second; the pointer backend
converts the resulting per-tick delta into OS-specific cursor movement.

## `[bindings]`

Each entry maps a logical action to a key code string. Supported codes are:

- `Numpad0`..`Numpad9`
- `NumpadDecimal`, `NumpadDivide`, `NumpadMultiply`, `NumpadSubtract`, `NumpadAdd`
- `NumLock`, `Shift`, `Ctrl`
- Digit aliases for numpad keys: `0`..`9`
- Symbol aliases for numpad operators and decimal: `/`, `*`, `-`, `+`, `.`, `,`

Actions include:

- Movement: `up`, `down`, `left`, `right`, and diagonals (`up_left`, etc.)
- Click/drag: `click`, `double_click`, `button_down`, `button_up`
- Button select: `select_left`, `select_right`, `select_middle`
- Modifiers: `fast_modifier`, `slow_modifier`
- Toggle: `toggle`

Diagonal bindings are expanded into two direction actions (for example
`up_left` sends both `Up` and `Left`).

## Notes

- Diagonal normalization is enabled by default in the engine. The UI can
  toggle it at runtime, but it is not yet persisted to TOML.
- Config is read on startup; changing the file requires restarting the app.
