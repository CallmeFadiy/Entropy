mod job;
mod request;
mod session;
mod ui;

use antropic_core::db::SessionJournal;
use antropic_core::launch::LaunchRequest;
use antropic_core::models::SessionStatus;
use chrono::Utc;
use session::{Heartbeat, SessionStore};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, thiserror::Error)]
pub enum TrackerError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("db: {0}")]
    Db(#[from] antropic_core::db::DbError),
    #[error("windows: {0}")]
    Windows(String),
    #[error("elevation required")]
    ElevationRequired,
    #[error("arguments: {0}")]
    Arguments(String),
}

impl TrackerError {
    fn is_elevation(&self) -> bool {
        matches!(self, Self::ElevationRequired)
    }
}

fn main() {
    init_logging();

    let result = parse_args().and_then(|(request_path, heartbeat_ms)| {
        let request = request::read_request(&request_path)?;
        run(request, heartbeat_ms)
    });

    if let Err(err) = result {
        tracing::error!(error = %err, "tracker failed");
        eprintln!("tracker: {err}");
        std::process::exit(1);
    }
}

fn parse_args() -> Result<(PathBuf, u64), TrackerError> {
    let args: Vec<String> = std::env::args().collect();
    let mut request = None;
    let mut heartbeat_ms = 30_000_u64;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--request" if i + 1 < args.len() => {
                request = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            "--heartbeat-ms" if i + 1 < args.len() => {
                heartbeat_ms = args[i + 1]
                    .parse()
                    .map_err(|_| TrackerError::Arguments("invalid --heartbeat-ms".into()))?;
                i += 1;
            }
            other => {
                return Err(TrackerError::Arguments(format!(
                    "unknown argument: {other}"
                )))
            }
        }
        i += 1;
    }

    request
        .map(|path| (path, heartbeat_ms))
        .ok_or_else(|| TrackerError::Arguments("missing --request <path>".into()))
}

fn run(request: LaunchRequest, heartbeat_ms: u64) -> Result<(), TrackerError> {
    let store = SessionStore::open(&request.db)?;
    store.ensure_session(&request)?;

    let spawned = match job::spawn(&request.exe, &request.cwd, &request.args) {
        Ok(spawned) => spawned,
        Err(err) => {
            let error = if err.is_elevation() {
                "elevation_required".to_string()
            } else {
                err.to_string()
            };
            let journal = SessionJournal {
                session_id: request.session_id.clone(),
                game_id: request.game_id.clone(),
                ended_at: Utc::now(),
                duration_sec: 0,
                exit_code: None,
                status: SessionStatus::Failed,
                error: Some(error),
                tracker_pid: Some(std::process::id()),
            };
            if let Err(write_err) = store.finish(&journal) {
                tracing::error!(error = %write_err, "could not record failed launch");
            }
            let _ = ui::maybe_spawn(&request.ui_exe, &request.game_id, true, true);
            return if err.is_elevation() { Ok(()) } else { Err(err) };
        }
    };

    let started_at = Utc::now();
    let started = Instant::now();
    if let Err(err) = store.mark_running(&request.session_id, spawned.pid, started_at) {
        tracing::warn!(error = %err, "could not mark session running");
    }

    let mut heartbeat = Heartbeat::start(
        request.db.clone(),
        request.session_id.clone(),
        started,
        Duration::from_millis(heartbeat_ms.max(10)),
    );

    let outcome = match spawned.wait() {
        Ok(outcome) => outcome,
        Err(err) => {
            heartbeat.stop();
            let duration = started.elapsed().as_secs() as i64;
            let journal = SessionJournal {
                session_id: request.session_id.clone(),
                game_id: request.game_id.clone(),
                ended_at: Utc::now(),
                duration_sec: duration,
                exit_code: None,
                status: SessionStatus::Interrupted,
                error: Some(err.to_string()),
                tracker_pid: Some(std::process::id()),
            };
            let _ = store.finish(&journal);
            let _ = ui::maybe_spawn(&request.ui_exe, &request.game_id, true, true);
            return Err(err);
        }
    };
    heartbeat.stop();

    let duration = started.elapsed().as_secs() as i64;
    let journal = SessionJournal {
        session_id: request.session_id.clone(),
        game_id: request.game_id.clone(),
        ended_at: Utc::now(),
        duration_sec: duration,
        exit_code: outcome.exit_code,
        status: if outcome.crashed {
            SessionStatus::Crashed
        } else {
            SessionStatus::Ended
        },
        error: outcome.crashed.then(|| "abnormal process exit".to_string()),
        tracker_pid: Some(std::process::id()),
    };
    if let Err(err) = store.finish(&journal) {
        tracing::error!(error = %err, "could not record finished session");
    }

    let _ = ui::maybe_spawn(&request.ui_exe, &request.game_id, false, request.return_ui);
    Ok(())
}

fn init_logging() {
    let root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("AntropicLauncher")
        .join("logs");
    let _ = std::fs::create_dir_all(&root);
    let appender = tracing_appender::rolling::daily(root, "tracker.log");
    let _ = tracing_subscriber::fmt()
        .with_writer(appender)
        .with_ansi(false)
        .try_init();
}
