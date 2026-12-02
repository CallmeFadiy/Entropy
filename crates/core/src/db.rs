use crate::models::*;
use crate::time::{from_db, to_db};
use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const GAME_COLUMNS: &str = "id, title, sort_title, description, notes, cover_path, backdrop_path, accent, developer, release_year, tags, favorite, hidden, manual_fields, created_at, updated_at";
const INSTALL_COLUMNS: &str = "id, game_id, root_path, exe_path, working_dir, args, status, launch_candidates, manual_install_fields, fingerprint_strong, fingerprint_weak, exe_size, install_size_bytes, size_checked_at, version, last_seen_at, added_at";
const SESSION_COLUMNS: &str = "id, game_id, installation_id, started_at, ended_at, last_heartbeat, duration_sec, exit_code, status, error, tracker_pid, created_at";

const SCHEMA: &str = r#"
CREATE TABLE games (
  id             TEXT PRIMARY KEY,
  title          TEXT NOT NULL,
  sort_title     TEXT NOT NULL,
  description    TEXT NOT NULL DEFAULT '',
  notes          TEXT NOT NULL DEFAULT '',
  cover_path     TEXT,
  backdrop_path  TEXT,
  accent         TEXT,
  developer      TEXT,
  release_year   INTEGER,
  tags           TEXT NOT NULL DEFAULT '[]',
  favorite       INTEGER NOT NULL DEFAULT 0,
  hidden         INTEGER NOT NULL DEFAULT 0,
  manual_fields  TEXT NOT NULL DEFAULT '[]',
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL
);

CREATE TABLE installations (
  id                TEXT PRIMARY KEY,
  game_id           TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
  root_path         TEXT NOT NULL,
  exe_path          TEXT NOT NULL,
  working_dir       TEXT NOT NULL,
  args              TEXT NOT NULL DEFAULT '',
  status            TEXT NOT NULL CHECK (status IN ('installed','missing','needs_choice')),
  launch_candidates TEXT NOT NULL DEFAULT '[]',
  manual_install_fields TEXT NOT NULL DEFAULT '[]',
  fingerprint_strong TEXT NOT NULL,
  fingerprint_weak   TEXT NOT NULL,
  exe_size          INTEGER,
  install_size_bytes INTEGER,
  size_checked_at   TEXT,
  version           TEXT,
  last_seen_at      TEXT,
  added_at          TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_install_game ON installations(game_id);
CREATE INDEX idx_install_status ON installations(status);

CREATE TABLE sessions (
  id              TEXT PRIMARY KEY,
  game_id         TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
  installation_id TEXT REFERENCES installations(id) ON DELETE SET NULL,
  started_at      TEXT NOT NULL,
  ended_at        TEXT,
  last_heartbeat  TEXT NOT NULL,
  duration_sec    INTEGER NOT NULL DEFAULT 0,
  exit_code       INTEGER,
  status          TEXT NOT NULL CHECK (status IN ('starting','running','ended','crashed','interrupted','failed')),
  error           TEXT,
  tracker_pid     INTEGER,
  created_at      TEXT NOT NULL
);

CREATE INDEX idx_sessions_game_started ON sessions(game_id, started_at DESC);
CREATE INDEX idx_sessions_status ON sessions(status);

CREATE TABLE settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE collections (
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE collection_games (
  collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
  game_id       TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
  added_at      TEXT NOT NULL,
  PRIMARY KEY (collection_id, game_id)
);

CREATE INDEX idx_collection_games_game ON collection_games(game_id);

CREATE VIEW game_stats AS
SELECT
  g.id AS game_id,
  COALESCE(SUM(CASE WHEN s.status IN ('ended','crashed','interrupted') THEN s.duration_sec ELSE 0 END), 0) AS total_sec,
  COALESCE(SUM(CASE WHEN s.status IN ('ended','crashed','interrupted') THEN 1 ELSE 0 END), 0) AS session_count,
  MAX(CASE WHEN s.status IN ('ended','crashed','interrupted') THEN s.started_at END) AS last_played
FROM games g
LEFT JOIN sessions s ON s.game_id = g.id
GROUP BY g.id;
"#;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("chrono: {0}")]
    Chrono(#[from] chrono::ParseError),
    #[error("invalid data: {0}")]
    InvalidData(String),
}

pub fn open(path: &Path) -> Result<Connection, DbError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(path)?;
    configure(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection, DbError> {
    let conn = Connection::open_in_memory()?;
    configure(&conn)?;
    Ok(conn)
}

fn configure(conn: &Connection) -> Result<(), DbError> {
    conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;")?;
    let _ = conn.execute_batch("PRAGMA journal_mode=WAL;");
    Ok(())
}

pub fn migrate(conn: &mut Connection) -> Result<(), DbError> {
    let mut version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version > 3 {
        return Err(DbError::InvalidData(format!(
            "database schema version {version} is newer than supported 3"
        )));
    }
    if version == 0 {
        let tx = conn.transaction()?;
        tx.execute_batch(SCHEMA)?;
        tx.pragma_update(None, "user_version", 3)?;
        tx.commit()?;
        return Ok(());
    }
    if version == 1 {
        let tx = conn.transaction()?;
        tx.execute_batch("ALTER TABLE games ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0")?;
        tx.pragma_update(None, "user_version", 2)?;
        tx.commit()?;
        version = 2;
    }
    if version == 2 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE collections (
                id         TEXT PRIMARY KEY,
                name       TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
             );
             CREATE TABLE collection_games (
                collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
                game_id       TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
                added_at      TEXT NOT NULL,
                PRIMARY KEY (collection_id, game_id)
             );
             CREATE INDEX idx_collection_games_game ON collection_games(game_id);",
        )?;
        tx.pragma_update(None, "user_version", 3)?;
        tx.commit()?;
    }
    Ok(())
}

pub fn rewrite_cover_prefix(conn: &Connection, old: &Path, new: &Path) -> Result<u64, DbError> {
    let old_prefix = old.to_string_lossy();
    let new_prefix = new.to_string_lossy();
    let like = format!("{old_prefix}%");
    let changed = conn.execute(
        "UPDATE games
         SET cover_path = replace(cover_path, ?1, ?2),
             backdrop_path = replace(backdrop_path, ?1, ?2)
         WHERE cover_path LIKE ?3 OR backdrop_path LIKE ?3",
        params![old_prefix.as_ref(), new_prefix.as_ref(), like],
    )?;
    Ok(changed as u64)
}

pub fn insert_game(conn: &Connection, game: &Game) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO games (id, title, sort_title, description, notes, cover_path, backdrop_path, accent, developer, release_year, tags, favorite, hidden, manual_fields, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            game.id,
            game.title,
            game.sort_title,
            game.description,
            game.notes,
            game.cover_path,
            game.backdrop_path,
            game.accent,
            game.developer,
            game.release_year,
            serde_json::to_string(&game.tags)?,
            if game.favorite { 1i64 } else { 0i64 },
            if game.hidden { 1i64 } else { 0i64 },
            serde_json::to_string(&game.manual_fields)?,
            to_db(game.created_at),
            to_db(game.updated_at),
        ],
    )?;
    Ok(())
}

pub fn get_game(conn: &Connection, id: &str) -> Result<Option<Game>, DbError> {
    let mut stmt = conn.prepare(&format!("SELECT {GAME_COLUMNS} FROM games WHERE id = ?1"))?;
    let mut rows = stmt.query([id])?;
    match rows.next()? {
        Some(row) => Ok(Some(row_to_game(row)?)),
        None => Ok(None),
    }
}

pub fn insert_installation(conn: &Connection, inst: &Installation) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO installations (id, game_id, root_path, exe_path, working_dir, args, status, launch_candidates, manual_install_fields, fingerprint_strong, fingerprint_weak, exe_size, install_size_bytes, size_checked_at, version, last_seen_at, added_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        params![
            inst.id,
            inst.game_id,
            inst.root_path.to_string_lossy(),
            inst.exe_path.to_string_lossy(),
            inst.working_dir.to_string_lossy(),
            inst.args,
            inst.status.as_str(),
            serde_json::to_string(&inst.launch_candidates)?,
            serde_json::to_string(&inst.manual_install_fields)?,
            inst.fingerprint_strong,
            inst.fingerprint_weak,
            inst.exe_size.map(|v| v as i64),
            inst.install_size_bytes.map(|v| v as i64),
            inst.size_checked_at.map(to_db),
            inst.version,
            inst.last_seen_at.map(to_db),
            to_db(inst.added_at),
        ],
    )?;
    Ok(())
}

pub fn installation_for_game(
    conn: &Connection,
    game_id: &str,
) -> Result<Option<Installation>, DbError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {INSTALL_COLUMNS} FROM installations WHERE game_id = ?1"
    ))?;
    let mut rows = stmt.query([game_id])?;
    match rows.next()? {
        Some(row) => Ok(Some(row_to_installation(row)?)),
        None => Ok(None),
    }
}

pub fn update_game(conn: &Connection, game: &Game) -> Result<(), DbError> {
    conn.execute(
        "UPDATE games SET title = ?2, sort_title = ?3, description = ?4, notes = ?5, cover_path = ?6, backdrop_path = ?7, accent = ?8, developer = ?9, release_year = ?10, tags = ?11, favorite = ?12, hidden = ?13, manual_fields = ?14, updated_at = ?15 WHERE id = ?1",
        params![
            game.id,
            game.title,
            game.sort_title,
            game.description,
            game.notes,
            game.cover_path,
            game.backdrop_path,
            game.accent,
            game.developer,
            game.release_year,
            serde_json::to_string(&game.tags)?,
            if game.favorite { 1i64 } else { 0i64 },
            if game.hidden { 1i64 } else { 0i64 },
            serde_json::to_string(&game.manual_fields)?,
            to_db(game.updated_at),
        ],
    )?;
    Ok(())
}

pub fn update_installation(conn: &Connection, inst: &Installation) -> Result<(), DbError> {
    conn.execute(
        "UPDATE installations SET root_path = ?2, exe_path = ?3, working_dir = ?4, args = ?5, status = ?6, launch_candidates = ?7, manual_install_fields = ?8, fingerprint_strong = ?9, fingerprint_weak = ?10, exe_size = ?11, install_size_bytes = ?12, size_checked_at = ?13, version = ?14, last_seen_at = ?15, added_at = ?16 WHERE id = ?1",
        params![
            inst.id,
            inst.root_path.to_string_lossy(),
            inst.exe_path.to_string_lossy(),
            inst.working_dir.to_string_lossy(),
            inst.args,
            inst.status.as_str(),
            serde_json::to_string(&inst.launch_candidates)?,
            serde_json::to_string(&inst.manual_install_fields)?,
            inst.fingerprint_strong,
            inst.fingerprint_weak,
            inst.exe_size.map(|value| value as i64),
            inst.install_size_bytes.map(|value| value as i64),
            inst.size_checked_at.map(to_db),
            inst.version,
            inst.last_seen_at.map(to_db),
            to_db(inst.added_at),
        ],
    )?;
    Ok(())
}

pub fn insert_session(conn: &Connection, session: &Session) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO sessions (id, game_id, installation_id, started_at, ended_at, last_heartbeat, duration_sec, exit_code, status, error, tracker_pid, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            session.id,
            session.game_id,
            session.installation_id,
            to_db(session.started_at),
            session.ended_at.map(to_db),
            to_db(session.last_heartbeat),
            session.duration_sec,
            session.exit_code,
            session.status.as_str(),
            session.error,
            session.tracker_pid,
            to_db(session.created_at),
        ],
    )?;
    Ok(())
}

pub fn insert_session_if_missing(conn: &Connection, session: &Session) -> Result<(), DbError> {
    conn.execute(
        "INSERT OR IGNORE INTO sessions (id, game_id, installation_id, started_at, ended_at, last_heartbeat, duration_sec, exit_code, status, error, tracker_pid, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            session.id,
            session.game_id,
            session.installation_id,
            to_db(session.started_at),
            session.ended_at.map(to_db),
            to_db(session.last_heartbeat),
            session.duration_sec,
            session.exit_code,
            session.status.as_str(),
            session.error,
            session.tracker_pid,
            to_db(session.created_at),
        ],
    )?;
    Ok(())
}

pub fn get_session(conn: &Connection, id: &str) -> Result<Option<Session>, DbError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {SESSION_COLUMNS} FROM sessions WHERE id = ?1"
    ))?;
    let mut rows = stmt.query([id])?;
    match rows.next()? {
        Some(row) => Ok(Some(row_to_session(row)?)),
        None => Ok(None),
    }
}

pub fn update_session_running(
    conn: &Connection,
    id: &str,
    pid: u32,
    started_at: DateTime<Utc>,
) -> Result<(), DbError> {
    conn.execute(
        "UPDATE sessions SET status = 'running', tracker_pid = ?2, started_at = ?3, last_heartbeat = ?3, duration_sec = 0 WHERE id = ?1",
        params![id, pid, to_db(started_at)],
    )?;
    Ok(())
}

pub fn heartbeat(
    conn: &Connection,
    id: &str,
    now: DateTime<Utc>,
    duration_sec: i64,
) -> Result<(), DbError> {
    conn.execute(
        "UPDATE sessions SET last_heartbeat = ?2, duration_sec = ?3 WHERE id = ?1 AND status = 'running'",
        params![id, to_db(now), duration_sec.max(0)],
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn finish_session(
    conn: &Connection,
    id: &str,
    ended_at: DateTime<Utc>,
    duration_sec: i64,
    exit_code: Option<i32>,
    status: SessionStatus,
    error: Option<&str>,
) -> Result<(), DbError> {
    conn.execute(
        "UPDATE sessions SET ended_at = ?2, duration_sec = ?3, exit_code = ?4, status = ?5, error = ?6 WHERE id = ?1",
        params![
            id,
            to_db(ended_at),
            duration_sec.max(0),
            exit_code,
            status.as_str(),
            error,
        ],
    )?;
    Ok(())
}

pub fn sessions_for_game(
    conn: &Connection,
    game_id: &str,
    limit: usize,
) -> Result<Vec<Session>, DbError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {SESSION_COLUMNS} FROM sessions WHERE game_id = ?1 ORDER BY started_at DESC LIMIT ?2"
    ))?;
    let mut rows = stmt.query(params![game_id, limit as i64])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        out.push(row_to_session(row)?);
    }
    Ok(out)
}

pub fn stats_for_game(conn: &Connection, game_id: &str) -> Result<GameStats, DbError> {
    let mut stmt = conn.prepare(
        "SELECT game_id, total_sec, session_count, last_played FROM game_stats WHERE game_id = ?1",
    )?;
    let mut rows = stmt.query([game_id])?;
    match rows.next()? {
        Some(row) => {
            let last: Option<String> = row.get(3)?;
            Ok(GameStats {
                game_id: row.get(0)?,
                total_sec: row.get(1)?,
                session_count: row.get(2)?,
                last_played: last.as_deref().map(from_db).transpose()?,
            })
        }
        None => Ok(GameStats {
            game_id: game_id.to_string(),
            total_sec: 0,
            session_count: 0,
            last_played: None,
        }),
    }
}

pub fn reconcile_sessions(
    conn: &Connection,
    now: DateTime<Utc>,
) -> Result<ReconcileReport, DbError> {
    let mut report = ReconcileReport::default();

    let mut starting = Vec::new();
    {
        let mut stmt =
            conn.prepare("SELECT id, created_at FROM sessions WHERE status = 'starting'")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let created: String = row.get(1)?;
            starting.push((id, from_db(&created)?));
        }
    }
    for (id, created) in starting {
        if now - created > Duration::minutes(2) {
            finish_session(
                conn,
                &id,
                now,
                0,
                None,
                SessionStatus::Failed,
                Some("tracker did not start"),
            )?;
            report.failed_starting += 1;
        }
    }

    let mut running = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT id, started_at, last_heartbeat FROM sessions WHERE status = 'running'",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let started: String = row.get(1)?;
            let heartbeat: String = row.get(2)?;
            running.push((id, from_db(&started)?, from_db(&heartbeat)?));
        }
    }
    for (id, started, heartbeat) in running {
        if now - heartbeat > Duration::minutes(5) {
            let duration = (heartbeat - started).num_seconds().max(0);
            finish_session(
                conn,
                &id,
                heartbeat,
                duration,
                None,
                SessionStatus::Interrupted,
                Some("tracker heartbeat expired"),
            )?;
            report.interrupted_running += 1;
        } else {
            report.untouched_running += 1;
        }
    }

    Ok(report)
}

pub fn list_collections(conn: &Connection) -> Result<Vec<Collection>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, sort_order, created_at, updated_at
         FROM collections ORDER BY sort_order, name COLLATE NOCASE",
    )?;
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        out.push(row_to_collection(row)?);
    }
    Ok(out)
}

pub fn insert_collection(conn: &Connection, collection: &Collection) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO collections (id, name, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            collection.id,
            collection.name,
            collection.sort_order,
            to_db(collection.created_at),
            to_db(collection.updated_at),
        ],
    )?;
    Ok(())
}

pub fn update_collection(conn: &Connection, collection: &Collection) -> Result<(), DbError> {
    conn.execute(
        "UPDATE collections SET name = ?2, sort_order = ?3, updated_at = ?4 WHERE id = ?1",
        params![
            collection.id,
            collection.name,
            collection.sort_order,
            to_db(collection.updated_at),
        ],
    )?;
    Ok(())
}

pub fn delete_collection(conn: &Connection, id: &str) -> Result<bool, DbError> {
    Ok(conn.execute("DELETE FROM collections WHERE id = ?1", [id])? > 0)
}

pub fn collection_ids_for_game(conn: &Connection, game_id: &str) -> Result<Vec<String>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT collection_id FROM collection_games WHERE game_id = ?1
         ORDER BY added_at",
    )?;
    let rows = stmt.query_map([game_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn collections_for_game(conn: &Connection, game_id: &str) -> Result<Vec<Collection>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.sort_order, c.created_at, c.updated_at
         FROM collections c
         JOIN collection_games cg ON cg.collection_id = c.id
         WHERE cg.game_id = ?1
         ORDER BY c.sort_order, c.name COLLATE NOCASE",
    )?;
    let mut rows = stmt.query([game_id])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        out.push(row_to_collection(row)?);
    }
    Ok(out)
}

pub fn collection_counts(conn: &Connection) -> Result<Vec<(String, i64)>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT c.id, COUNT(cg.game_id)
         FROM collections c
         LEFT JOIN collection_games cg ON cg.collection_id = c.id
         GROUP BY c.id",
    )?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn set_game_collections(
    conn: &mut Connection,
    game_id: &str,
    collection_ids: &[String],
    now: DateTime<Utc>,
) -> Result<(), DbError> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM collection_games WHERE game_id = ?1", [game_id])?;
    let added_at = to_db(now);
    for collection_id in collection_ids {
        tx.execute(
            "INSERT OR IGNORE INTO collection_games (collection_id, game_id, added_at)
             VALUES (?1, ?2, ?3)",
            params![collection_id, game_id, added_at],
        )?;
    }
    tx.commit()?;
    Ok(())
}

fn row_to_collection(row: &Row<'_>) -> Result<Collection, DbError> {
    Ok(Collection {
        id: row.get(0)?,
        name: row.get(1)?,
        sort_order: row.get(2)?,
        created_at: from_db(&row.get::<_, String>(3)?)?,
        updated_at: from_db(&row.get::<_, String>(4)?)?,
    })
}

fn row_to_game(row: &Row<'_>) -> Result<Game, DbError> {
    let tags: String = row.get(10)?;
    let manual: String = row.get(13)?;
    Ok(Game {
        id: row.get(0)?,
        title: row.get(1)?,
        sort_title: row.get(2)?,
        description: row.get(3)?,
        notes: row.get(4)?,
        cover_path: row.get(5)?,
        backdrop_path: row.get(6)?,
        accent: row.get(7)?,
        developer: row.get(8)?,
        release_year: row.get(9)?,
        tags: serde_json::from_str(&tags)?,
        favorite: row.get::<_, i64>(11)? != 0,
        hidden: row.get::<_, i64>(12)? != 0,
        manual_fields: serde_json::from_str(&manual)?,
        created_at: from_db(&row.get::<_, String>(14)?)?,
        updated_at: from_db(&row.get::<_, String>(15)?)?,
    })
}

fn row_to_installation(row: &Row<'_>) -> Result<Installation, DbError> {
    let status: String = row.get(6)?;
    let candidates: String = row.get(7)?;
    let manual: String = row.get(8)?;
    let size_checked: Option<String> = row.get(13)?;
    let last_seen: Option<String> = row.get(15)?;
    Ok(Installation {
        id: row.get(0)?,
        game_id: row.get(1)?,
        root_path: PathBuf::from(row.get::<_, String>(2)?),
        exe_path: PathBuf::from(row.get::<_, String>(3)?),
        working_dir: PathBuf::from(row.get::<_, String>(4)?),
        args: row.get(5)?,
        status: InstallationStatus::from_db(&status)
            .ok_or_else(|| DbError::InvalidData(format!("unknown installation status {status}")))?,
        launch_candidates: serde_json::from_str(&candidates)?,
        manual_install_fields: serde_json::from_str(&manual)?,
        fingerprint_strong: row.get(9)?,
        fingerprint_weak: row.get(10)?,
        exe_size: row.get::<_, Option<i64>>(11)?.map(|v| v as u64),
        install_size_bytes: row.get::<_, Option<i64>>(12)?.map(|v| v as u64),
        size_checked_at: size_checked.as_deref().map(from_db).transpose()?,
        version: row.get(14)?,
        last_seen_at: last_seen.as_deref().map(from_db).transpose()?,
        added_at: from_db(&row.get::<_, String>(16)?)?,
    })
}

fn row_to_session(row: &Row<'_>) -> Result<Session, DbError> {
    let status: String = row.get(8)?;
    let ended: Option<String> = row.get(4)?;
    Ok(Session {
        id: row.get(0)?,
        game_id: row.get(1)?,
        installation_id: row.get(2)?,
        started_at: from_db(&row.get::<_, String>(3)?)?,
        ended_at: ended.as_deref().map(from_db).transpose()?,
        last_heartbeat: from_db(&row.get::<_, String>(5)?)?,
        duration_sec: row.get(6)?,
        exit_code: row.get(7)?,
        status: SessionStatus::from_db(&status)
            .ok_or_else(|| DbError::InvalidData(format!("unknown session status {status}")))?,
        error: row.get(9)?,
        tracker_pid: row.get(10)?,
        created_at: from_db(&row.get::<_, String>(11)?)?,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionJournal {
    pub session_id: String,
    pub game_id: String,
    pub ended_at: DateTime<Utc>,
    pub duration_sec: i64,
    pub exit_code: Option<i32>,
    pub status: SessionStatus,
    pub error: Option<String>,
    pub tracker_pid: Option<u32>,
}

pub fn import_pending(conn: &Connection, dir: &Path) -> Result<u32, DbError> {
    if !dir.exists() {
        return Ok(0);
    }
    let mut imported = 0;
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let bytes = fs::read(&path)?;
        let journal: SessionJournal = serde_json::from_slice(&bytes)?;
        finish_session(
            conn,
            &journal.session_id,
            journal.ended_at,
            journal.duration_sec,
            journal.exit_code,
            journal.status,
            journal.error.as_deref(),
        )?;
        fs::remove_file(&path)?;
        imported += 1;
    }
    Ok(imported)
}
