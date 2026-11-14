use antropic_core::db::{self, DbError};
use antropic_core::launch::LaunchRequest;
use antropic_core::models::{Installation, SessionStatus};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("tracker missing at {0}")]
    TrackerMissing(PathBuf),
    #[error("spawn failed: {0}")]
    Spawn(String),
    #[error("db: {0}")]
    Db(String),
    #[error("io: {0}")]
    Io(String),
    #[error("json: {0}")]
    Json(String),
    #[error("invalid state: {0}")]
    InvalidState(String),
}

impl From<DbError> for LaunchError {
    fn from(value: DbError) -> Self {
        Self::Db(value.to_string())
    }
}

impl From<std::io::Error> for LaunchError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value.to_string())
    }
}

impl From<serde_json::Error> for LaunchError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOutcome {
    Running,
    Failed(String),
    Timeout,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InitialRoute {
    pub game_id: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResultDto {
    pub status: String,
    pub session_id: String,
    pub error: Option<String>,
}

pub fn build_request(
    db: &Path,
    session_id: &str,
    game_id: &str,
    installation: &Installation,
    ui_exe: &Path,
    return_ui: bool,
) -> LaunchRequest {
    LaunchRequest {
        db: db.to_path_buf(),
        session_id: session_id.to_string(),
        game_id: game_id.to_string(),
        installation_id: installation.id.clone(),
        exe: installation.exe_path.clone(),
        cwd: installation.working_dir.clone(),
        args: installation.args.clone(),
        return_ui,
        ui_exe: ui_exe.to_path_buf(),
    }
}

pub fn wait_for_start(
    db_path: &Path,
    session_id: &str,
    timeout: Duration,
) -> Result<StartOutcome, LaunchError> {
    let conn = db::open(db_path)?;
    let deadline = Instant::now() + timeout;

    loop {
        match db::get_session(&conn, session_id)? {
            Some(session) => match session.status {
                SessionStatus::Running => return Ok(StartOutcome::Running),
                SessionStatus::Failed => {
                    return Ok(StartOutcome::Failed(
                        session.error.unwrap_or_else(|| "launch failed".into()),
                    ))
                }
                _ => {}
            },
            None => {
                return Err(LaunchError::InvalidState(format!(
                    "session {session_id} does not exist"
                )))
            }
        }

        if Instant::now() >= deadline {
            return Ok(StartOutcome::Timeout);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn resolve_tracker_path(
    env_override: Option<PathBuf>,
    current_exe: &Path,
    manifest_dir: &Path,
) -> PathBuf {
    if let Some(path) = env_override {
        return path;
    }

    let current_dir = current_exe.parent().unwrap_or_else(|| Path::new("."));
    let workspace_root = manifest_dir.parent().unwrap_or(manifest_dir);
    let candidates = [
        current_dir.join("antropic-tracker.exe"),
        current_dir.join("antropic-tracker-x86_64-pc-windows-msvc.exe"),
        workspace_root.join("target/debug/antropic-tracker.exe"),
        workspace_root.join("target/release/antropic-tracker.exe"),
    ];

    candidates
        .iter()
        .find(|candidate| candidate.exists())
        .cloned()
        .unwrap_or_else(|| candidates[0].clone())
}

pub fn parse_initial_route(args: &[String]) -> InitialRoute {
    let mut route = InitialRoute::default();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--game-id" && i + 1 < args.len() {
            route.game_id = Some(args[i + 1].clone());
            i += 1;
        } else if let Some(value) = args[i].strip_prefix("--error=") {
            route.error = Some(value.to_string());
        }
        i += 1;
    }
    route
}

pub fn write_request_atomic(
    requests_dir: &Path,
    request: &LaunchRequest,
) -> Result<PathBuf, LaunchError> {
    std::fs::create_dir_all(requests_dir)?;
    let path = requests_dir.join(format!("launch-{}.json", request.session_id));
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(request)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}
