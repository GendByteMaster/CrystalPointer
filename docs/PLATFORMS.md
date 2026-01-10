# Platform Backends

CrystalPointer uses OS-specific backends for input capture and pointer output.

## Windows

Input backend (`src/input/windows.rs`):

- Installs a low-level keyboard hook for key press/release events.
- Polls a focused list of keys to catch missed transitions.
- Normalizes numpad mappings based on NumLock state.

Pointer backend (`src/pointer/windows.rs`):

- Uses `SendInput` to emit mouse movement and button events.
- Accumulates fractional movement to avoid dropping small deltas.
- Inverts Y to match Windows screen coordinates.

## Linux

`src/input/linux.rs` and `src/pointer/linux.rs` are placeholders. They currently
emit no events and ignore pointer commands.

## macOS

`src/input/macos.rs` and `src/pointer/macos.rs` are placeholders. They currently
emit no events and ignore pointer commands.

## Headless/No-Op

The `noop` backends are used for headless runs (for example, `--run-for-ms`)
and return empty events or `Ok(())` for all commands.
