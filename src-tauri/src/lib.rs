pub mod backup;
pub mod commands;
pub mod covers;
pub mod error;
pub mod images;
pub mod launch;
pub mod library;
pub mod paths;
pub mod scan;
pub mod settings;
pub mod state;
pub mod stats;

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use antropic_core::{db, instance::create_ui_mutex};
use chrono::Utc;
use state::AppState;
use tauri::{Emitter, Manager};

pub fn run() {
    if let Err(err) = run_inner() {
        eprintln!("launcher: {err}");
        show_fatal(&err.to_string());
        std::process::exit(1);
    }
}

#[cfg(windows)]
fn show_fatal(message: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

    fn wide(value: &str) -> Vec<u16> {
        OsStr::new(value).encode_wide().chain(Some(0)).collect()
    }

    let text = wide(message);
    let title = wide("Entropy");
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_fatal(message: &str) {
    eprintln!("{message}");
}

#[cfg(windows)]
fn apply_dark_titlebar(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = hwnd.0;
    let dark: i32 = 1;
    let caption: u32 = 0x0016_110f;
    let text: u32 = 0x00f2_eeec;
    unsafe {
        DwmSetWindowAttribute(
            raw,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as *const core::ffi::c_void,
            4,
        );
        DwmSetWindowAttribute(
            raw,
            DWMWA_CAPTION_COLOR as u32,
            &caption as *const _ as *const core::ffi::c_void,
            4,
        );
        DwmSetWindowAttribute(
            raw,
            DWMWA_TEXT_COLOR as u32,
            &text as *const _ as *const core::ffi::c_void,
            4,
        );
    }
}

#[cfg(not(windows))]
fn apply_dark_titlebar(_window: &tauri::WebviewWindow) {}

fn run_inner() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if let Some(pid) = launch::parse_wait_pid(&args) {
        wait_for_process_exit(pid, Duration::from_secs(10));
    }

    let paths::DataDir {
        path: data_dir,
        migrated_from,
    } = paths::ensure_data_dir()?;
    init_logging(&data_dir);

    let db_path = data_dir.join("library.db");
    let mut conn = db::open(&db_path).map_err(|err| {
        std::io::Error::other(format!(
            "Не удалось открыть библиотеку {}: {err}",
            db_path.display()
        ))
    })?;
    db::migrate(&mut conn).map_err(|err| {
        std::io::Error::other(format!(
            "Не удалось обновить библиотеку {}: {err}",
            db_path.display()
        ))
    })?;
    if let Some(old) = migrated_from {
        if let Err(err) = db::rewrite_cover_prefix(&conn, &old, &data_dir) {
            tracing::warn!(error = %err, "cover path migration failed");
        }
    }
    if let Err(err) = db::reconcile_sessions(&conn, Utc::now()) {
        tracing::warn!(error = %err, "session reconciliation failed");
    }
    if let Err(err) = db::import_pending(&conn, &data_dir.join("pending")) {
        tracing::warn!(error = %err, "pending session import failed");
    }
    if let Err(err) = backup::ensure_daily_backup(&conn, &data_dir, Utc::now(), false) {
        tracing::warn!(error = %err, "daily backup failed");
    }

    let started_at = Instant::now();
    let initial_route = launch::parse_initial_route(&args);
    let ui_mutex = create_ui_mutex()?;

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
            let route = launch::parse_initial_route(&args);
            if let Some(game_id) = route.game_id {
                let _ = app.emit("open-game", game_id);
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(move |app| {
            app.manage(AppState {
                db: Mutex::new(conn),
                db_path: db_path.clone(),
                data_dir: data_dir.clone(),
                started_at,
                initial_route: initial_route.clone(),
                scan_cancel: Arc::new(AtomicBool::new(false)),
                scan_running: Arc::new(AtomicBool::new(false)),
                covers_cancel: Arc::new(AtomicBool::new(false)),
                covers_running: Arc::new(AtomicBool::new(false)),
                _ui_mutex: ui_mutex,
            });
            if let Some(window) = app.get_webview_window("main") {
                apply_dark_titlebar(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::launch_game,
            commands::ui_ready,
            commands::initial_route,
            commands::list_games,
            commands::list_collections,
            commands::create_collection,
            commands::rename_collection,
            commands::delete_collection,
            commands::set_game_collections,
            commands::get_game,
            commands::update_game,
            commands::set_game_cover,
            commands::choose_exe,
            commands::relink_game,
            commands::delete_game,
            commands::get_settings,
            commands::set_settings,
            commands::get_stats,
            commands::scan_library,
            commands::refresh_covers,
            commands::refresh_cover,
            commands::refresh_install_size,
            commands::launch_untracked,
            commands::restart_elevated,
            commands::make_backup,
            commands::open_data_folder,
            commands::open_game_folder,
            commands::open_logs
        ])
        .run(tauri::generate_context!())?;

    Ok(())
}

#[cfg(windows)]
fn wait_for_process_exit(pid: u32, timeout: Duration) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};

    let deadline = Instant::now() + timeout;
    loop {
        let handle = unsafe { OpenProcess(0x0010_0000, 0, pid) };
        if !handle.is_null() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let millis = remaining.as_millis().min(u32::MAX as u128) as u32;
            let result = unsafe { WaitForSingleObject(handle, millis) };
            unsafe {
                CloseHandle(handle);
            }
            if result == 0 || Instant::now() >= deadline {
                return;
            }
            continue;
        }
        if Instant::now() >= deadline {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(not(windows))]
fn wait_for_process_exit(_pid: u32, _timeout: Duration) {}

fn init_logging(data_dir: &std::path::Path) {
    let logs = data_dir.join("logs");
    let _ = std::fs::create_dir_all(&logs);
    let appender = tracing_appender::rolling::daily(logs, "launcher.log");
    let _ = tracing_subscriber::fmt()
        .with_writer(appender)
        .with_ansi(false)
        .try_init();
}
