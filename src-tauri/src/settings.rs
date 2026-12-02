use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub root_path: Option<String>,
    pub after_launch: String,
    pub return_after_game: bool,
    pub download_covers: Option<bool>,
    pub show_hidden: bool,
    pub steamgriddb_enabled: bool,
    pub steamgriddb_api_key: Option<String>,
    pub data_dir: String,
    pub db_path: String,
    pub app_version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatchDto {
    pub root_path: Option<String>,
    pub after_launch: Option<String>,
    pub return_after_game: Option<bool>,
    pub download_covers: Option<bool>,
    pub show_hidden: Option<bool>,
    pub steamgriddb_enabled: Option<bool>,
    pub steamgriddb_api_key: Option<String>,
}

pub fn get_settings(
    conn: &rusqlite::Connection,
    data_dir: &Path,
    app_version: &str,
) -> Result<SettingsDto, AppError> {
    Ok(SettingsDto {
        root_path: get_setting(conn, "root_path")?.filter(|value| !value.is_empty()),
        after_launch: get_setting(conn, "after_launch")?.unwrap_or_else(|| "close".into()),
        return_after_game: get_setting(conn, "return_after_game")?
            .map(|value| value != "0")
            .unwrap_or(true),
        download_covers: get_setting(conn, "download_covers")?.map(|value| value != "0"),
        show_hidden: get_setting(conn, "show_hidden")?
            .map(|value| value != "0")
            .unwrap_or(false),
        steamgriddb_enabled: get_setting(conn, "steamgriddb_enabled")?
            .map(|value| value != "0")
            .unwrap_or(false),
        steamgriddb_api_key: get_setting(conn, "steamgriddb_api_key")?
            .filter(|value| !value.trim().is_empty()),
        data_dir: data_dir.to_string_lossy().to_string(),
        db_path: data_dir.join("library.db").to_string_lossy().to_string(),
        app_version: app_version.to_string(),
    })
}

pub fn set_settings(
    conn: &rusqlite::Connection,
    patch: &SettingsPatchDto,
    data_dir: &Path,
    app_version: &str,
) -> Result<SettingsDto, AppError> {
    if let Some(root) = &patch.root_path {
        let root = validate_root(Path::new(root))?;
        put_setting(conn, "root_path", &root.to_string_lossy())?;
    }
    if let Some(mode) = &patch.after_launch {
        if mode != "close" && mode != "keep" {
            return Err(AppError::new(
                "invalid_setting",
                "after_launch must be 'close' or 'keep'",
            ));
        }
        put_setting(conn, "after_launch", mode)?;
    }
    if let Some(return_after_game) = patch.return_after_game {
        put_setting(
            conn,
            "return_after_game",
            if return_after_game { "1" } else { "0" },
        )?;
    }
    if let Some(download_covers) = patch.download_covers {
        put_setting(
            conn,
            "download_covers",
            if download_covers { "1" } else { "0" },
        )?;
    }
    if let Some(show_hidden) = patch.show_hidden {
        put_setting(conn, "show_hidden", if show_hidden { "1" } else { "0" })?;
    }
    if let Some(enabled) = patch.steamgriddb_enabled {
        put_setting(conn, "steamgriddb_enabled", if enabled { "1" } else { "0" })?;
    }
    if let Some(key) = &patch.steamgriddb_api_key {
        put_setting(conn, "steamgriddb_api_key", key.trim())?;
    }
    get_settings(conn, data_dir, app_version)
}

pub fn cover_downloads_enabled(conn: &rusqlite::Connection) -> Result<bool, AppError> {
    Ok(get_setting(conn, "download_covers")?
        .map(|value| value != "0")
        .unwrap_or(false))
}

pub fn steamgriddb_enabled(conn: &rusqlite::Connection) -> Result<bool, AppError> {
    Ok(get_setting(conn, "steamgriddb_enabled")?
        .map(|value| value != "0")
        .unwrap_or(false))
}

pub fn steamgriddb_key(conn: &rusqlite::Connection) -> Result<Option<String>, AppError> {
    Ok(get_setting(conn, "steamgriddb_api_key")?.filter(|value| !value.trim().is_empty()))
}

pub fn validate_root(path: &Path) -> Result<PathBuf, AppError> {
    let canonical = strip_verbatim(
        std::fs::canonicalize(path)
            .map_err(|err| AppError::new("invalid_root", format!("{}: {err}", path.display())))?,
    );
    if !canonical.is_dir() {
        return Err(AppError::new("invalid_root", "path is not a directory"));
    }
    if canonical.parent().is_none() {
        return Err(AppError::new("invalid_root", "drive root is not allowed"));
    }
    let lower = canonical.to_string_lossy().to_lowercase();
    let forbidden = [
        "c:\\windows",
        "c:\\program files",
        "c:\\program files (x86)",
        "c:\\programdata",
    ];
    if forbidden.iter().any(|prefix| lower == *prefix) {
        return Err(AppError::new(
            "invalid_root",
            "system directories are not allowed",
        ));
    }
    Ok(canonical)
}

fn strip_verbatim(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        if let Some(unc) = rest.strip_prefix("UNC\\") {
            PathBuf::from(format!(r"\\{unc}"))
        } else {
            PathBuf::from(rest)
        }
    } else {
        path
    }
}

fn get_setting(conn: &rusqlite::Connection, key: &str) -> Result<Option<String>, AppError> {
    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
    let mut rows = stmt.query([key])?;
    match rows.next()? {
        Some(row) => Ok(Some(row.get(0)?)),
        None => Ok(None),
    }
}

fn put_setting(conn: &rusqlite::Connection, key: &str, value: &str) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [key, value],
    )?;
    Ok(())
}

#[allow(dead_code)]
pub fn to_db(value: DateTime<Utc>) -> String {
    antropic_core::time::to_db(value)
}
