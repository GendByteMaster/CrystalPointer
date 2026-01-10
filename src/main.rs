//! CrystalPointer UI entry point and runtime wiring.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc,
};
use std::time::Duration;

use crystal_pointer::app::App;
use crystal_pointer::config::Config;
use crystal_pointer::core::engine::Action;
#[cfg(windows)]
use crystal_pointer::core::state::SpeedMode;
#[cfg(windows)]
use crystal_pointer::core::state::{EngineState, MouseButton};
use crystal_pointer::input::noop::NoopInput;
use crystal_pointer::pointer::noop::NoopPointer;

#[cfg(windows)]
use crystal_pointer::input::windows::WindowsInput;
#[cfg(windows)]
use crystal_pointer::pointer::windows::WindowsPointer;
#[cfg(windows)]
use std::time::Instant;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_NUMLOCK};


slint::include_modules!();

fn main() {
    // CLI parsing: allow overriding config and running headless for a duration.
    let args: Vec<String> = std::env::args().collect();
    let mut config_path = "config/default.toml".to_string();
    let mut run_for_ms: Option<u64> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--config" => {
                if let Some(value) = args.get(i + 1) {
                    config_path = value.clone();
                    i += 1;
                }
            }
            "--run-for-ms" => {
                if let Some(value) = args.get(i + 1) {
                    run_for_ms = value.parse::<u64>().ok();
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let config = Config::load_from_path(&config_path).unwrap_or_else(|err| {
        eprintln!("Config error ({config_path}): {}", err.message);
        Config::default()
    });

    if let Some(ms) = run_for_ms {
        // Headless mode runs the engine loop for a fixed duration with no-op backends.
        let mut app = App::new(config, NoopInput::new(), NoopPointer::new())
            .expect("failed to initialize app");
        let _ = app.run_for(Duration::from_millis(ms));
        return;
    }

    // UI setup and initial property hydration.
    let ui = MainWindow::new().expect("failed to initialize UI");
    apply_config_to_ui(&ui, &config);
    ui.set_toggle_hint(format!("Press {}", config.bindings.toggle).into());
    ui.set_speed_mode_index(1);
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.invoke_focus_tabs();
    ui.set_entrance(0.0);
    let ui_weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(80), move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_entrance(1.0);
        }
    });

    // Wire UI interactions into engine actions via a channel.
    let engine_active = Arc::new(AtomicBool::new(false));
    let (action_tx, action_rx) = mpsc::channel::<Action>();
    let engine_active_for_ui = Arc::clone(&engine_active);
    let action_tx_for_ui = action_tx.clone();
    ui.on_engine_toggle_requested(move |enabled| {
        if enabled != engine_active_for_ui.load(Ordering::Relaxed) {
            let _ = action_tx_for_ui.send(Action::ToggleActive);
        }
    });
    ui.set_engine_enabled(false);

    #[cfg(windows)]
    // On Windows, track NumLock state and run the engine loop in a background thread.
    let _numlock_timer = start_numlock_timer(ui.as_weak());
    #[cfg(windows)]
    let _engine_thread =
        spawn_engine_thread(config.clone(), ui.as_weak(), action_rx, engine_active);
    #[cfg(not(windows))]
    let _ = action_rx;

    ui.on_request_rebind(|action| {
        println!("Rebind requested: {action}");
    });

    let action_tx_for_mode = action_tx.clone();
    ui.on_speed_mode_changed(move |mode| {
        let _ = action_tx_for_mode.send(Action::SetSpeedMode(SpeedMode::from_index(mode)));
    });

    let action_tx_for_base_speed = action_tx.clone();
    ui.on_base_speed_changed(move |value| {
        let _ = action_tx_for_base_speed.send(Action::SetBaseSpeed(value));
    });

    let action_tx_for_accel = action_tx.clone();
    ui.on_accel_rate_changed(move |value| {
        let _ = action_tx_for_accel.send(Action::SetAccelRate(value));
    });

    let action_tx_for_max_speed = action_tx.clone();
    ui.on_max_speed_changed(move |value| {
        let _ = action_tx_for_max_speed.send(Action::SetMaxSpeed(value));
    });

    let action_tx_for_fast_multiplier = action_tx.clone();
    ui.on_fast_multiplier_changed(move |value| {
        let _ = action_tx_for_fast_multiplier.send(Action::SetFastMultiplier(value));
    });

    let action_tx_for_slow_multiplier = action_tx.clone();
    ui.on_slow_multiplier_changed(move |value| {
        let _ = action_tx_for_slow_multiplier.send(Action::SetSlowMultiplier(value));
    });

    let action_tx_for_diagonal = action_tx.clone();
    ui.on_normalize_diagonal_changed(move |enabled| {
        let _ = action_tx_for_diagonal.send(Action::SetNormalizeDiagonal(enabled));
    });

    ui.run().expect("failed to run UI");
}

#[cfg(windows)]
/// Track NumLock state and update the UI indicator.
fn start_numlock_timer(ui_handle: slint::Weak<MainWindow>) -> slint::Timer {
    let mut last_numlock = false;
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(50),
        move || unsafe {
            let state = GetKeyState(VK_NUMLOCK.0 as i32);
            let is_locked = (state & 1) != 0;
            if is_locked != last_numlock {
                last_numlock = is_locked;
                if let Some(ui) = ui_handle.upgrade() {
                    ui.set_numlock_active(is_locked);
                }
            }
        },
    );
    timer
}

#[cfg(windows)]
/// Spawn the engine loop and forward UI-driven actions into it.
fn spawn_engine_thread(
    config: Config,
    ui_handle: slint::Weak<MainWindow>,
    action_rx: mpsc::Receiver<Action>,
    engine_active: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut app = match App::new(config, WindowsInput::new(), WindowsPointer::new()) {
            Ok(app) => app,
            Err(err) => {
                eprintln!("Failed to start engine: {err:?}");
                return;
            }
        };

        let mut last_state = app.engine_state();
        engine_active.store(last_state.active, Ordering::Relaxed);
        update_ui_state(&ui_handle, last_state);

        let mut last = Instant::now();
        loop {
            for action in action_rx.try_iter() {
                if let Err(err) = app.apply_action(action) {
                    eprintln!("Engine action failed: {err:?}");
                }
            }

            let now = Instant::now();
            let elapsed = now.duration_since(last).as_secs_f32();
            last = now;

            if let Err(err) = app.update(elapsed) {
                eprintln!("Engine update failed: {err:?}");
            }

            let state = app.engine_state();
            if state != last_state {
                last_state = state;
                engine_active.store(state.active, Ordering::Relaxed);
                update_ui_state(&ui_handle, state);
            }

            std::thread::sleep(Duration::from_millis(1));
        }
    })
}

#[cfg(windows)]
/// Reflect engine state updates back into the UI.
fn update_ui_state(ui_handle: &slint::Weak<MainWindow>, state: EngineState) {
    let label = match state.active_button {
        MouseButton::Left => "Left",
        MouseButton::Right => "Right",
        MouseButton::Middle => "Middle",
    };
    let mode_index = match state.speed_mode {
        SpeedMode::Precise => 0,
        SpeedMode::Normal => 1,
        SpeedMode::Fast => 2,
    };
    let enabled = state.active;
    let _ = ui_handle.upgrade_in_event_loop(move |ui| {
        ui.set_engine_enabled(enabled);
        ui.set_active_button(label.into());
        ui.set_speed_mode_index(mode_index);
    });
}

/// Copy config values into UI properties at startup.
fn apply_config_to_ui(ui: &MainWindow, config: &Config) {
    ui.set_base_speed(config.engine.base_speed);
    ui.set_accel_rate(config.engine.accel_rate);
    ui.set_max_speed(config.engine.max_speed);
    ui.set_fast_multiplier(config.engine.fast_multiplier);
    ui.set_slow_multiplier(config.engine.slow_multiplier);

    ui.set_key_toggle(config.bindings.toggle.clone().into());
    ui.set_key_up(config.bindings.up.clone().into());
    ui.set_key_down(config.bindings.down.clone().into());
    ui.set_key_left(config.bindings.left.clone().into());
    ui.set_key_right(config.bindings.right.clone().into());
    ui.set_key_up_left(config.bindings.up_left.clone().into());
    ui.set_key_up_right(config.bindings.up_right.clone().into());
    ui.set_key_down_left(config.bindings.down_left.clone().into());
    ui.set_key_down_right(config.bindings.down_right.clone().into());
    ui.set_key_click(config.bindings.click.clone().into());
    ui.set_key_double_click(config.bindings.double_click.clone().into());
    ui.set_key_button_down(config.bindings.button_down.clone().into());
    ui.set_key_button_up(config.bindings.button_up.clone().into());
    ui.set_key_select_left(config.bindings.select_left.clone().into());
    ui.set_key_select_right(config.bindings.select_right.clone().into());
    ui.set_key_select_middle(config.bindings.select_middle.clone().into());
    ui.set_key_fast_modifier(config.bindings.fast_modifier.clone().into());
    ui.set_key_slow_modifier(config.bindings.slow_modifier.clone().into());
}
