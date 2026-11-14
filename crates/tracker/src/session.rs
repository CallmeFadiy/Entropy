use antropic_core::db::{self, SessionJournal};
use antropic_core::launch::LaunchRequest;
use antropic_core::models::{Session, SessionStatus};
use chrono::{DateTime, Utc};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::TrackerError;

pub struct SessionStore {
    db_path: PathBuf,
    conn: Connection,
}

impl SessionStore {
    pub fn open(db_path: &Path) -> Result<Self, TrackerError> {
        let mut conn = db::open(db_path)?;
        db::migrate(&mut conn)?;
        Ok(Self {
            db_path: db_path.to_path_buf(),
            conn,
        })
    }

    pub fn ensure_session(&self, request: &LaunchRequest) -> Result<(), TrackerError> {
        let now = Utc::now();
        let session = Session {
            id: request.session_id.clone(),
            game_id: request.game_id.clone(),
            installation_id: Some(request.installation_id.clone()),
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
        db::insert_session_if_missing(&self.conn, &session)?;
        Ok(())
    }

    pub fn mark_running(
        &self,
        session_id: &str,
        pid: u32,
        started_at: DateTime<Utc>,
    ) -> Result<(), TrackerError> {
        db::update_session_running(&self.conn, session_id, pid, started_at)?;
        Ok(())
    }

    pub fn finish(&self, journal: &SessionJournal) -> Result<(), TrackerError> {
        let journal_path = self.journal_path(&journal.session_id);
        let journal_written = match write_journal(&self.db_path, journal) {
            Ok(path) => {
                debug_assert_eq!(path, journal_path);
                true
            }
            Err(err) => {
                tracing::error!(error = %err, "could not write pending session journal");
                false
            }
        };

        db::finish_session(
            &self.conn,
            &journal.session_id,
            journal.ended_at,
            journal.duration_sec,
            journal.exit_code,
            journal.status,
            journal.error.as_deref(),
        )?;

        if journal_written {
            let _ = std::fs::remove_file(&journal_path);
        }
        Ok(())
    }

    fn journal_path(&self, session_id: &str) -> PathBuf {
        self.db_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("pending")
            .join(format!("session-{session_id}.json"))
    }
}

fn write_journal(db_path: &Path, journal: &SessionJournal) -> Result<PathBuf, TrackerError> {
    let dir = db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("pending");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("session-{}.json", journal.session_id));
    let tmp = dir.join(format!("session-{}.json.tmp", journal.session_id));
    std::fs::write(&tmp, serde_json::to_vec_pretty(journal)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}

pub struct Heartbeat {
    stop: Option<Sender<()>>,
    handle: Option<JoinHandle<()>>,
}

impl Heartbeat {
    pub fn start(
        db_path: PathBuf,
        session_id: String,
        started: Instant,
        interval: Duration,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let handle = thread::spawn(move || {
            let conn = match db::open(&db_path) {
                Ok(conn) => conn,
                Err(err) => {
                    tracing::warn!(error = %err, "heartbeat could not open the database");
                    return;
                }
            };
            loop {
                match rx.recv_timeout(interval) {
                    Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {
                        let elapsed = started.elapsed().as_secs() as i64;
                        if let Err(err) = db::heartbeat(&conn, &session_id, Utc::now(), elapsed) {
                            tracing::warn!(error = %err, "heartbeat write failed");
                        }
                    }
                }
            }
        });
        Self {
            stop: Some(tx),
            handle: Some(handle),
        }
    }

    pub fn stop(&mut self) {
        self.stop.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for Heartbeat {
    fn drop(&mut self) {
        self.stop();
    }
}
