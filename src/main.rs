use std::time::Duration;

use crystal_pointer::app::App;
use crystal_pointer::config::Config;
use crystal_pointer::input::noop::NoopInput;
use crystal_pointer::pointer::noop::NoopPointer;

#[cfg(windows)]
use crystal_pointer::input::{windows::WindowsInput, InputBackend};
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_NUMLOCK};


slint::include_modules!();

fn main() {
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
        let mut app = App::new(config, NoopInput::new(), NoopPointer::new())
            .expect("failed to initialize app");
        let _ = app.run_for(Duration::from_millis(ms));
        return;
    }

    let ui = MainWindow::new().expect("failed to initialize UI");
    apply_config_to_ui(&ui, &config);
    ui.set_toggle_hint(format!("Press {}", config.bindings.toggle).into());
    ui.set_speed_mode_index(1);
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.invoke_focus_tabs();

    #[cfg(windows)]
    let _key_log_thread = spawn_key_logger(ui.as_weak());

    ui.on_request_rebind(|action| {
        println!("Rebind requested: {action}");
    });

    ui.on_speed_mode_changed(|mode| {
        println!("Speed mode changed: {mode}");
    });

    ui.run().expect("failed to run UI");
}

#[cfg(windows)]
fn spawn_key_logger(ui_handle: slint::Weak<MainWindow>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut input = WindowsInput::new();
        let mut last_numlock = false;

        loop {
            // Poll input events (kept for logging/debug if needed, or remove if unused)
            for _event in input.poll_events() {
                // eprintln!("Key event: {:?}", event);
            }

            // Check NumLock state
            unsafe {
                let state = GetKeyState(VK_NUMLOCK.0 as i32);
                let is_locked = (state & 1) != 0;
                
                if is_locked != last_numlock {
                    last_numlock = is_locked;
                    let _ = ui_handle.upgrade_in_event_loop(move |ui| {
                        ui.set_numlock_active(is_locked);
                    });
                }
            }

            std::thread::sleep(Duration::from_millis(50));
        }
    })
}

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
    ui.set_key_button_down(config.bindings.button_down.clone().into());
    ui.set_key_button_up(config.bindings.button_up.clone().into());
    ui.set_key_select_left(config.bindings.select_left.clone().into());
    ui.set_key_select_right(config.bindings.select_right.clone().into());
    ui.set_key_select_middle(config.bindings.select_middle.clone().into());
    ui.set_key_fast_modifier(config.bindings.fast_modifier.clone().into());
    ui.set_key_slow_modifier(config.bindings.slow_modifier.clone().into());
}
