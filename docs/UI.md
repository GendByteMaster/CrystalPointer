# UI Integration

The UI is built with Slint in `ui/main.slint`. It exposes properties for the
engine state and callbacks for user actions.

## MainWindow Properties

- Status: `engine_enabled`, `numlock_active`, `active_button`, `speed_mode_index`
- Speed controls: `base_speed`, `accel_rate`, `max_speed`
- Modifiers: `fast_multiplier`, `slow_multiplier`, `normalize_diagonal`
- Keybinds: `key_*` properties for each action
- Metadata: `version`, `toggle_hint`

## Callbacks

- `engine_toggle_requested(enabled)`
- `request_rebind(action)`
- `speed_mode_changed(mode)`
- `base_speed_changed(value)`
- `accel_rate_changed(value)`
- `max_speed_changed(value)`
- `fast_multiplier_changed(value)`
- `slow_multiplier_changed(value)`
- `normalize_diagonal_changed(enabled)`

## Runtime Wiring

`src/main.rs` binds the UI callbacks to engine `Action` messages and updates
UI properties when engine state changes. On Windows, the engine runs on a
background thread; on other platforms, the UI stays visible but the engine
backends are no-op.

## Views

The UI contains three main views:

- Status: engine state, active button, speed mode, NumLock indicator
- Settings: speed, acceleration, and modifier controls
- Keybinds: action mapping view (rebind flow is a placeholder)
