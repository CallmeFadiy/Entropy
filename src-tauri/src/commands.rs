use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::Duration;

use antropic_core::db;
use antropic_core::models::{InstallationStatus, Session, SessionStatus};
use chrono::Utc;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::backup;
use crate::error::AppError;
use crate::launch::{
    build_request, resolve_tracker_path, wait_for_start, write_request_atomic, InitialRoute,
    LaunchResultDto, StartOutcome,
};
use crate::library::{GameCardDto, GamePageDto, UpdateGameDto};
use crate::scan::service::run_scan;
use crate::scan::ScanSummary;
use crate::settings::{SettingsDto, SettingsPatchDto};
use crate::state::AppState;
use crate::stats::StatsPageDto;

fn lock_db<'a>(
    state: &'a AppState,
) -> Result<std::sync::MutexGuard<'a, rusqlite::Connection>, AppError> {
    state
        .db
        .lock()
        .map_err(|_| AppError::new("db_locked", "database mutex is poisoned"))
}

#[tauri::command]
pub fn launch_game(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<LaunchResultDto, AppError> {
    let (session_id, request_path) = {
        let conn = lock_db(&state)?;
        let _game = db::get_game(&conn, &game_id)?
            .ok_or_else(|| AppError::new("not_found", "game does not exist"))?;
        let installation = db::installation_for_game(&conn, &game_id)?
            .ok_or_else(|| AppError::new("not_found", "installation does not exist"))?;
        if installation.status != InstallationStatus::Installed {
            return Err(AppError::new(
                "not_installed",
                "game is not installed or its exe is not chosen",
            ));
        }

        let session_id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let session = Session {
            id: session_id.clone(),
            game_id: game_id.clone(),
            installation_id: Some(installation.id.clone()),
            started_at: now,
            ended_at: None,
            last_heartbeat: now,
            duration_sec: 0,
            exit_code: None,
            status: SessionStatus::Starting,
            error: None,
            tracker_pid: None,
            created_at: now,
        };
        db::insert_session(&conn, &session)?;

        let ui_exe = std::env::current_exe()?;
        let return_after_game =
            crate::settings::get_settings(&conn, &state.data_dir, env!("CARGO_PKG_VERSION"))
                .map(|settings| settings.return_after_game)
                .unwrap_or(true);
        let request = build_request(
            &state.db_path,
            &session_id,
            &game_id,
            &installation,
            &ui_exe,
            return_after_game,
        );
        let path = write_request_atomic(&state.data_dir.join("requests"), &request)?;
        (session_id, path)
    };

    let tracker = resolve_tracker_path(
        std::env::var_os("ANTROPIC_TRACKER").map(PathBuf::from),
        &std::env::current_exe()?,
        Path::new(env!("CARGO_MANIFEST_DIR")),
    );
    if !tracker.exists() {
        mark_failed(&state, &session_id, "tracker executable was not found");
        return Err(AppError::new(
            "tracker_missing",
            format!("tracker executable was not found at {}", tracker.display()),
        ));
    }

    let mut command = Command::new(&tracker);
    command.arg("--request").arg(&request_path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    if let Err(err) = command.spawn() {
        mark_failed(
            &state,
            &session_id,
            &format!("could not start tracker: {err}"),
        );
        return Err(AppError::new(
            "tracker_spawn",
            format!("could not start tracker: {err}"),
        ));
    }

    match wait_for_start(&state.db_path, &session_id, Duration::from_secs(3))? {
        StartOutcome::Running => Ok(LaunchResultDto {
            status: "running".into(),
            session_id,
            error: None,
        }),
        StartOutcome::Failed(error) => Ok(LaunchResultDto {
            status: "failed".into(),
            session_id,
            error: Some(error),
        }),
        StartOutcome::Timeout => {
            mark_failed_if_starting(
                &state,
                &session_id,
                "tracker did not confirm the launch in time",
            );
            Ok(LaunchResultDto {
                status: "timeout".into(),
                session_id,
                error: Some("tracker did not confirm the launch in time".into()),
            })
        }
    }
}

fn mark_failed(state: &AppState, session_id: &str, message: &str) {
    if let Ok(conn) = state.db.lock() {
        let _ = db::finish_session(
            &conn,
            session_id,
            Utc::now(),
            0,
            None,
            SessionStatus::Failed,
            Some(message),
        );
    }
}

fn mark_failed_if_starting(state: &AppState, session_id: &str, message: &str) {
    if let Ok(conn) = state.db.lock() {
        if let Ok(Some(session)) = db::get_session(&conn, session_id) {
            if session.status == SessionStatus::Starting {
                let _ = db::finish_session(
                    &conn,
                    session_id,
                    Utc::now(),
                    0,
                    None,
                    SessionStatus::Failed,
                    Some(message),
                );
            }
        }
    }
}

#[tauri::command]
pub fn ui_ready(state: State<'_, AppState>) {
    tracing::info!(
        cold_start_ms = state.started_at.elapsed().as_millis() as u64,
        "ui ready"
    );
}

#[tauri::command]
pub fn initial_route(state: State<'_, AppState>) -> InitialRoute {
    state.initial_route.clone()
}

#[tauri::command]
pub fn list_games(state: State<'_, AppState>) -> Result<Vec<GameCardDto>, AppError> {
    let conn = lock_db(&state)?;
    crate::library::list_games(&conn, &state.data_dir)
}

#[tauri::command]
pub fn list_collections(
    state: State<'_, AppState>,
) -> Result<Vec<crate::library::CollectionDto>, AppError> {
    let conn = lock_db(&state)?;
    crate::library::list_collections(&conn)
}

#[tauri::command]
pub fn create_collection(
    state: State<'_, AppState>,
    name: String,
) -> Result<crate::library::CollectionDto, AppError> {
    let conn = lock_db(&state)?;
    crate::library::create_collection(&conn, &name, Utc::now())
}

#[tauri::command]
pub fn rename_collection(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<crate::library::CollectionDto, AppError> {
    let conn = lock_db(&state)?;
    crate::library::rename_collection(&conn, &id, &name, Utc::now())
}

#[tauri::command]
pub fn delete_collection(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    crate::library::delete_collection(&conn, &id)
}

#[tauri::command]
pub fn set_game_collections(
    state: State<'_, AppState>,
    game_id: String,
    collection_ids: Vec<String>,
) -> Result<crate::library::GamePageDto, AppError> {
    let mut conn = lock_db(&state)?;
    crate::library::set_game_collections(
        &mut conn,
        &game_id,
        &collection_ids,
        Utc::now(),
        &state.data_dir,
    )
}

#[tauri::command]
pub fn get_game(state: State<'_, AppState>, id: String) -> Result<GamePageDto, AppError> {
    let conn = lock_db(&state)?;
    crate::library::get_game_page(&conn, &id, &state.data_dir)
}

#[tauri::command]
pub fn update_game(
    state: State<'_, AppState>,
    id: String,
    patch: UpdateGameDto,
) -> Result<GamePageDto, AppError> {
    let conn = lock_db(&state)?;
    crate::library::update_game(&conn, &id, &patch, Utc::now(), &state.data_dir)
}

#[tauri::command]
pub fn set_game_cover(
    state: State<'_, AppState>,
    id: String,
    path: String,
) -> Result<GamePageDto, AppError> {
    let conn = lock_db(&state)?;
    crate::library::set_game_cover(&conn, &id, Path::new(&path), &state.data_dir, Utc::now())
}

#[tauri::command]
pub fn choose_exe(
    state: State<'_, AppState>,
    id: String,
    path: String,
) -> Result<GamePageDto, AppError> {
    let mut conn = lock_db(&state)?;
    crate::library::choose_exe(
        &mut conn,
        &id,
        Path::new(&path),
        Utc::now(),
        &state.data_dir,
    )
}

#[tauri::command]
pub fn relink_game(
    state: State<'_, AppState>,
    id: String,
    exe: String,
) -> Result<GamePageDto, AppError> {
    let mut conn = lock_db(&state)?;
    crate::library::relink_game(&mut conn, &id, Path::new(&exe), Utc::now(), &state.data_dir)
}

#[tauri::command]
pub fn delete_game(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    crate::library::delete_game(&conn, &id)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<SettingsDto, AppError> {
    let conn = lock_db(&state)?;
    crate::settings::get_settings(&conn, &state.data_dir, env!("CARGO_PKG_VERSION"))
}

#[tauri::command]
pub fn set_settings(
    state: State<'_, AppState>,
    patch: SettingsPatchDto,
) -> Result<SettingsDto, AppError> {
    if patch.download_covers == Some(false) {
        state.covers_cancel.store(true, Ordering::SeqCst);
    }
    let conn = lock_db(&state)?;
    crate::settings::set_settings(&conn, &patch, &state.data_dir, env!("CARGO_PKG_VERSION"))
}

#[tauri::command]
pub fn get_stats(
    state: State<'_, AppState>,
    period_days: Option<i64>,
) -> Result<StatsPageDto, AppError> {
    let conn = lock_db(&state)?;
    crate::stats::get_stats(&conn, period_days, Utc::now())
}

#[tauri::command]
pub fn scan_library(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    if state.scan_running.swap(true, Ordering::SeqCst) {
        return Err(AppError::new("scan_running", "a scan is already running"));
    }
    let db_path = state.db_path.clone();
    let data_dir = state.data_dir.clone();
    let cancel = state.scan_cancel.clone();
    let running = state.scan_running.clone();
    let covers_running = state.covers_running.clone();
    let covers_cancel = state.covers_cancel.clone();
    cancel.store(false, Ordering::SeqCst);
    let app = app.clone();

    std::thread::spawn(move || {
        let result = (|| -> Result<ScanSummary, crate::scan::ScanError> {
            let settings_conn = db::open(&db_path)?;
            let settings =
                crate::settings::get_settings(&settings_conn, &data_dir, env!("CARGO_PKG_VERSION"))
                    .map_err(|err| crate::scan::ScanError::Parse(err.to_string()))?;
            let root = settings
                .root_path
                .ok_or_else(|| crate::scan::ScanError::Parse("root folder is not set".into()))?;
            let mut conn = db::open(&db_path)?;
            run_scan(
                &mut conn,
                Path::new(&root),
                &data_dir,
                &cancel,
                |progress| {
                    let _ = app.emit("scan:progress", progress);
                },
                Utc::now(),
            )
        })();

        let scan_ok = result.is_ok();
        match result {
            Ok(summary) => {
                let _ = app.emit("scan:done", summary.clone());
                if !summary.errors.is_empty() {
                    let mut detail = summary
                        .errors
                        .iter()
                        .take(3)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("; ");
                    if summary.errors.len() > 3 {
                        detail.push_str(&format!("; и ещё {} ошибок", summary.errors.len() - 3));
                    }
                    let _ = app.emit("scan:error", detail);
                }
            }
            Err(err) => {
                let _ = app.emit("scan:error", err.to_string());
            }
        }
        if scan_ok {
            crate::covers::worker::start_cover_worker(
                app.clone(),
                db_path.clone(),
                data_dir.clone(),
                covers_running,
                covers_cancel,
                None,
                false,
            );
        }
        running.store(false, Ordering::SeqCst);
    });

    Ok(())
}

#[tauri::command]
pub fn refresh_covers(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    start_cover_refresh(&app, &state, None)
}

#[tauri::command]
pub fn refresh_cover(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), AppError> {
    start_cover_refresh(&app, &state, Some(game_id))
}

fn start_cover_refresh(
    app: &AppHandle,
    state: &State<'_, AppState>,
    game_id: Option<String>,
) -> Result<(), AppError> {
    let started = crate::covers::worker::start_cover_worker(
        app.clone(),
        state.db_path.clone(),
        state.data_dir.clone(),
        state.covers_running.clone(),
        state.covers_cancel.clone(),
        game_id,
        true,
    );
    if !started {
        return Err(AppError::new(
            "covers_running",
            "a cover refresh is already running",
        ));
    }
    Ok(())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct GameSizeEvent {
    game_id: String,
    bytes: Option<u64>,
}

#[tauri::command]
pub fn refresh_install_size(app: AppHandle, state: State<'_, AppState>, game_id: String) {
    let db_path = state.db_path.clone();
    let app = app.clone();
    std::thread::spawn(move || {
        let Ok(conn) = db::open(&db_path) else {
            return;
        };
        match crate::stats::refresh_install_size(&conn, &game_id, Utc::now()) {
            Ok(bytes) => {
                let _ = app.emit("game:size", GameSizeEvent { game_id, bytes });
            }
            Err(err) => tracing::warn!(error = %err, "folder size refresh failed"),
        }
    });
}

#[tauri::command]
pub fn launch_untracked(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    let installation = db::installation_for_game(&conn, &id)?
        .ok_or_else(|| AppError::new("not_found", "installation does not exist"))?;
    drop(conn);
    shell_execute_runas(&installation.exe_path, &installation.working_dir)
}

#[tauri::command]
pub fn restart_elevated(state: State<'_, AppState>, game_id: String) -> Result<(), AppError> {
    {
        let conn = lock_db(&state)?;
        db::get_game(&conn, &game_id)?
            .ok_or_else(|| AppError::new("not_found", "game does not exist"))?;
    }

    let exe = std::env::current_exe()?;
    let cwd = exe.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
    let params = format!(
        "--game-id {game_id} --admin-restart --launch --wait-for-pid {}",
        std::process::id()
    );
    shell_execute_runas_with_args(&exe, &cwd, &params)?;

    // The elevated instance waits for this PID, so release the UI mutex and
    // exit only after ShellExecute has actually spawned it.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(500));
        std::process::exit(0);
    });
    Ok(())
}

#[tauri::command]
pub fn make_backup(state: State<'_, AppState>) -> Result<String, AppError> {
    let conn = lock_db(&state)?;
    let path = backup::ensure_daily_backup(&conn, &state.data_dir, Utc::now(), true)?
        .ok_or_else(|| AppError::new("backup", "backup was not created"))?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn open_data_folder(state: State<'_, AppState>) -> Result<(), AppError> {
    open_path(&state.data_dir)
}

#[tauri::command]
pub fn open_game_folder(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let conn = lock_db(&state)?;
    let installation = db::installation_for_game(&conn, &id)?
        .ok_or_else(|| AppError::new("not_found", "installation does not exist"))?;
    drop(conn);
    open_path(&installation.root_path)
}

#[tauri::command]
pub fn open_logs(state: State<'_, AppState>) -> Result<(), AppError> {
    let logs = state.data_dir.join("logs");
    std::fs::create_dir_all(&logs)?;
    open_path(&logs)
}

fn open_path(path: &Path) -> Result<(), AppError> {
    Command::new("explorer").arg(path).spawn()?;
    Ok(())
}

#[cfg(windows)]
fn shell_execute_runas(exe: &Path, cwd: &Path) -> Result<(), AppError> {
    shell_execute_runas_with_args(exe, cwd, "")
}

fn shell_execute_runas_with_args(exe: &Path, cwd: &Path, args: &str) -> Result<(), AppError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(Some(0)).collect()
    }

    let operation = wide(OsStr::new("runas"));
    let file = wide(exe.as_os_str());
    let parameters = wide(OsStr::new(args));
    let directory = wide(cwd.as_os_str());
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            file.as_ptr(),
            parameters.as_ptr(),
            directory.as_ptr(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err(AppError::new(
            "shell_execute",
            format!("ShellExecuteW failed with code {}", result as isize),
        ))
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn shell_execute_runas(_exe: &Path, _cwd: &Path) -> Result<(), AppError> {
    Err(AppError::new("unsupported", "Windows only"))
}

#[cfg(not(windows))]
fn shell_execute_runas_with_args(_exe: &Path, _cwd: &Path, _args: &str) -> Result<(), AppError> {
    Err(AppError::new("unsupported", "Windows only"))
}
