use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use antropic_core::db;
use antropic_core::models::{InstallationStatus, Session, SessionStatus};
use chrono::Utc;
use tauri::State;
use uuid::Uuid;

use crate::error::AppError;
use crate::launch::{
    build_request, resolve_tracker_path, wait_for_start, write_request_atomic, InitialRoute,
    LaunchResultDto, StartOutcome,
};
use crate::state::AppState;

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
        let request = build_request(
            &state.db_path,
            &session_id,
            &game_id,
            &installation,
            &ui_exe,
            true,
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
