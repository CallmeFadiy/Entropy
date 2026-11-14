use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};

use crate::error::AppError;

pub fn ensure_daily_backup(
    conn: &rusqlite::Connection,
    data_dir: &Path,
    now: DateTime<Utc>,
    force: bool,
) -> Result<Option<PathBuf>, AppError> {
    let dir = data_dir.join("backups");
    std::fs::create_dir_all(&dir)?;

    if !force {
        let prefix = format!("library-{}", now.format("%Y%m%d"));
        let has_today = std::fs::read_dir(&dir)?
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().starts_with(&prefix));
        if has_today {
            return Ok(None);
        }
    }

    let path = dir.join(format!("library-{}.db", now.format("%Y%m%d-%H%M%S")));
    conn.execute("VACUUM INTO ?1", [path.to_string_lossy().as_ref()])?;
    prune_backups(&dir, 5)?;
    Ok(Some(path))
}

pub fn prune_backups(dir: &Path, keep: usize) -> Result<Vec<PathBuf>, AppError> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("db"))
        })
        .collect();
    files.sort();

    let remove_count = files.len().saturating_sub(keep);
    let mut removed = Vec::with_capacity(remove_count);
    for path in files.into_iter().take(remove_count) {
        std::fs::remove_file(&path)?;
        removed.push(path);
    }
    Ok(removed)
}
