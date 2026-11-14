use antropic_core::db;
use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::images::folder_size;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TopGameDto {
    pub id: String,
    pub title: String,
    pub total_sec: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentSessionDto {
    pub game_id: String,
    pub game_title: String,
    pub started_at: String,
    pub duration_sec: i64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StatsPageDto {
    pub total_sec: i64,
    pub games_played: i64,
    pub session_count: i64,
    pub average_sec: i64,
    pub top: Vec<TopGameDto>,
    pub recent: Vec<RecentSessionDto>,
}

pub fn get_stats(
    conn: &Connection,
    period_days: Option<i64>,
    now: DateTime<Utc>,
) -> Result<StatsPageDto, AppError> {
    let since = period_days.map(|days| antropic_core::time::to_db(now - Duration::days(days)));

    let (total_sec, session_count, games_played): (i64, i64, i64) = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN status IN ('ended','crashed','interrupted') THEN duration_sec ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status IN ('ended','crashed','interrupted') THEN 1 ELSE 0 END), 0),
            COUNT(DISTINCT CASE WHEN status IN ('ended','crashed','interrupted') THEN game_id END)
         FROM sessions
         WHERE (?1 IS NULL OR started_at >= ?1)",
        params![since],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;

    let mut top_stmt = conn.prepare(
        "SELECT g.id, g.title, COALESCE(SUM(s.duration_sec), 0) AS total
         FROM games g
         JOIN sessions s ON s.game_id = g.id
         WHERE s.status IN ('ended','crashed','interrupted')
           AND (?1 IS NULL OR s.started_at >= ?1)
         GROUP BY g.id
         ORDER BY total DESC
         LIMIT 5",
    )?;
    let top = top_stmt
        .query_map(params![since], |row| {
            Ok(TopGameDto {
                id: row.get(0)?,
                title: row.get(1)?,
                total_sec: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(top_stmt);

    let mut recent_stmt = conn.prepare(
        "SELECT s.game_id, g.title, s.started_at, s.duration_sec, s.status
         FROM sessions s
         JOIN games g ON g.id = s.game_id
         WHERE s.status IN ('ended','crashed','interrupted')
           AND (?1 IS NULL OR s.started_at >= ?1)
         ORDER BY s.started_at DESC
         LIMIT 10",
    )?;
    let recent = recent_stmt
        .query_map(params![since], |row| {
            let status: String = row.get(4)?;
            Ok(RecentSessionDto {
                game_id: row.get(0)?,
                game_title: row.get(1)?,
                started_at: row.get(2)?,
                duration_sec: row.get(3)?,
                status: status.to_string(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(StatsPageDto {
        total_sec,
        games_played,
        session_count,
        average_sec: if session_count > 0 {
            total_sec / session_count
        } else {
            0
        },
        top,
        recent,
    })
}

pub fn refresh_install_size(
    conn: &Connection,
    game_id: &str,
    now: DateTime<Utc>,
) -> Result<Option<u64>, AppError> {
    let mut installation = db::installation_for_game(conn, game_id)?
        .ok_or_else(|| AppError::new("not_found", "installation does not exist"))?;

    if let Some(cached) = installation.install_size_bytes {
        if !should_refresh(installation.size_checked_at, now) {
            return Ok(Some(cached));
        }
    }

    let size = folder_size(&installation.root_path);
    installation.install_size_bytes = Some(size);
    installation.size_checked_at = Some(now);
    db::update_installation(conn, &installation)?;
    Ok(Some(size))
}

fn should_refresh(size_checked_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    match size_checked_at {
        None => true,
        Some(checked) => now - checked > Duration::hours(24),
    }
}
