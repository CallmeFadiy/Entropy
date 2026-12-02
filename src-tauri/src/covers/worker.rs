use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use antropic_core::db::{self, DbError};
use chrono::{DateTime, Utc};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::settings;

use super::{
    meta, resolve, steam, CoverMeta, CoverSource, HttpClient, ResolveContext, ResolveInput,
    SteamGridDb, UreqClient,
};

#[derive(Debug, Clone)]
pub struct CoverTarget {
    pub game_id: String,
    pub title: String,
    pub folder_name: String,
    pub game_dir: PathBuf,
    pub exe_path: Option<PathBuf>,
    pub cover_path: Option<PathBuf>,
    pub manual: bool,
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverUpdated {
    pub game_id: String,
    pub cover_file: Option<String>,
    pub backdrop_file: Option<String>,
    pub hero_file: Option<String>,
    pub logo_file: Option<String>,
    pub accent: Option<String>,
    pub source: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoversSummary {
    pub updated: u32,
    pub skipped: u32,
    pub failed: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoversProgress {
    pub done: u32,
    pub total: u32,
}

pub fn load_targets(
    conn: &rusqlite::Connection,
    game_id: Option<&str>,
) -> Result<Vec<CoverTarget>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT g.id, g.title, g.cover_path, g.manual_fields, i.root_path, i.exe_path, i.status
         FROM games g
         JOIN installations i ON i.game_id = g.id
         WHERE (?1 IS NULL OR g.id = ?1)
         ORDER BY g.sort_title",
    )?;
    let rows = stmt.query_map(params![game_id], |row| {
        let id: String = row.get(0)?;
        let title: String = row.get(1)?;
        let cover_path: Option<String> = row.get(2)?;
        let manual_fields: String = row.get(3)?;
        let root_path: String = row.get(4)?;
        let exe_path: String = row.get(5)?;
        let status: String = row.get(6)?;
        Ok((
            id,
            title,
            cover_path,
            manual_fields,
            root_path,
            exe_path,
            status,
        ))
    })?;

    let mut targets = Vec::new();
    for row in rows {
        let (game_id, title, cover_path, manual_fields, root_path, exe_path, status) = row?;
        let manual_fields: Vec<String> = serde_json::from_str(&manual_fields).unwrap_or_default();
        let game_dir = PathBuf::from(root_path);
        let folder_name = game_dir
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| title.clone());
        targets.push(CoverTarget {
            game_id,
            title,
            folder_name,
            game_dir,
            exe_path: (!exe_path.is_empty()).then(|| PathBuf::from(exe_path)),
            cover_path: cover_path.map(PathBuf::from),
            manual: manual_fields.iter().any(|field| field == "cover"),
            installed: matches!(status.as_str(), "installed" | "needs_choice"),
        });
    }
    Ok(targets)
}

#[allow(clippy::too_many_arguments)]
pub fn process_targets(
    conn: &mut rusqlite::Connection,
    targets: &[CoverTarget],
    data_dir: &Path,
    ctx: &ResolveContext,
    force: bool,
    cancel: &AtomicBool,
    mut on_update: impl FnMut(&CoverUpdated),
    mut on_progress: impl FnMut(u32),
) -> CoversSummary {
    let mut summary = CoversSummary::default();

    for (index, target) in targets.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        on_progress(index as u32 + 1);

        if target.manual || !target.installed {
            summary.skipped += 1;
            continue;
        }

        let cover_dir = target
            .cover_path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_else(|| data_dir.join("covers").join(&target.game_id));
        let existing_cover = target.cover_path.as_deref().filter(|path| path.is_file());
        let existing_meta = meta::read(&cover_dir);

        if !force {
            if let Some(existing_cover) = existing_cover {
                if let Some(existing_meta) = &existing_meta {
                    if meta::is_fresh(existing_meta, ctx.now, ctx.allow_network)
                        && !meta::source_is_newer(existing_meta, existing_cover)
                    {
                        summary.skipped += 1;
                        continue;
                    }
                } else if meta::legacy_is_fresh(existing_cover, ctx.now) {
                    summary.skipped += 1;
                    continue;
                }
            }
        }

        let input = ResolveInput {
            title: &target.title,
            folder_name: &target.folder_name,
            game_dir: &target.game_dir,
            exe_path: target.exe_path.as_deref(),
            cover_dir: &cover_dir,
            steam_app_id: None,
            manual: target.manual,
        };

        let resolved = catch_unwind(AssertUnwindSafe(|| resolve(&input, ctx)));
        match resolved {
            Err(_) => {
                summary.failed += 1;
                tracing::warn!(game_id = %target.game_id, "cover resolution panicked");
            }
            Ok(None) => {
                let _ = meta::write(
                    &cover_dir,
                    &CoverMeta {
                        schema: 1,
                        source: CoverSource::Generated,
                        checked_at: ctx.now,
                        steam_app_id: None,
                        source_path: None,
                    },
                );
                let _ = clear_missing_cover(conn, target, ctx.now);
                summary.skipped += 1;
                let visible_cover = target
                    .cover_path
                    .as_deref()
                    .filter(|path| path.is_file())
                    .map(|path| path.to_string_lossy().to_string());
                on_update(&CoverUpdated {
                    game_id: target.game_id.clone(),
                    cover_file: visible_cover,
                    backdrop_file: None,
                    hero_file: None,
                    logo_file: None,
                    accent: None,
                    source: CoverSource::Generated.as_str().into(),
                });
            }
            Ok(Some(resolved)) => {
                let saved = save_cover(conn, target, &resolved, ctx.now);
                match saved {
                    Ok(true) => {
                        summary.updated += 1;
                        on_update(&CoverUpdated {
                            game_id: target.game_id.clone(),
                            cover_file: Some(resolved.files.cover.to_string_lossy().to_string()),
                            backdrop_file: Some(
                                resolved.files.backdrop.to_string_lossy().to_string(),
                            ),
                            hero_file: resolved
                                .hero
                                .as_ref()
                                .map(|path| path.to_string_lossy().to_string()),
                            logo_file: resolved
                                .logo
                                .as_ref()
                                .map(|path| path.to_string_lossy().to_string()),
                            accent: Some(resolved.files.accent.clone()),
                            source: resolved.source.as_str().into(),
                        });
                    }
                    Ok(false) => summary.skipped += 1,
                    Err(err) => {
                        summary.failed += 1;
                        tracing::warn!(game_id = %target.game_id, error = %err, "cover save failed");
                    }
                }
            }
        }
    }

    summary
}

fn clear_missing_cover(
    conn: &rusqlite::Connection,
    target: &CoverTarget,
    now: DateTime<Utc>,
) -> Result<bool, DbError> {
    let Some(mut game) = db::get_game(conn, &target.game_id)? else {
        return Ok(false);
    };
    if game.manual_fields.iter().any(|field| field == "cover") {
        return Ok(false);
    }
    let missing = game
        .cover_path
        .as_deref()
        .is_some_and(|path| !Path::new(path).is_file());
    if !missing {
        return Ok(false);
    }
    game.cover_path = None;
    game.backdrop_path = None;
    game.accent = None;
    if let Some(dir) = target.cover_path.as_deref().and_then(Path::parent) {
        let _ = std::fs::remove_file(dir.join("hero.webp"));
        let _ = std::fs::remove_file(dir.join("logo.png"));
    }
    game.updated_at = now;
    db::update_game(conn, &game)?;
    Ok(true)
}

fn save_cover(
    conn: &rusqlite::Connection,
    target: &CoverTarget,
    resolved: &super::ResolvedCover,
    now: DateTime<Utc>,
) -> Result<bool, DbError> {
    let Some(mut game) = db::get_game(conn, &target.game_id)? else {
        return Ok(false);
    };
    if game.manual_fields.iter().any(|field| field == "cover") {
        return Ok(false);
    }

    game.cover_path = Some(resolved.files.cover.to_string_lossy().to_string());
    game.backdrop_path = Some(resolved.files.backdrop.to_string_lossy().to_string());
    game.accent = Some(resolved.files.accent.clone());
    game.updated_at = now;
    db::update_game(conn, &game)?;

    let meta = CoverMeta {
        schema: 1,
        source: resolved.source,
        checked_at: now,
        steam_app_id: resolved.steam_app_id,
        source_path: resolved.source_path.clone(),
    };
    if let Some(dir) = resolved.files.cover.parent() {
        if let Err(err) = meta::write(dir, &meta) {
            tracing::warn!(game_id = %target.game_id, error = %err, "cover metadata write failed");
        }
        if resolved.hero.is_none() {
            let _ = std::fs::remove_file(dir.join("hero.webp"));
        }
        if resolved.logo.is_none() {
            let _ = std::fs::remove_file(dir.join("logo.png"));
        }
    }
    Ok(true)
}

pub fn run_worker(
    app: &AppHandle,
    db_path: &Path,
    data_dir: &Path,
    game_id: Option<String>,
    force: bool,
    cancel: &AtomicBool,
) -> Result<CoversSummary, crate::error::AppError> {
    let mut conn = db::open(db_path)?;
    let allow_network = settings::cover_downloads_enabled(&conn)?;
    let sgdb = if settings::steamgriddb_enabled(&conn)? {
        settings::steamgriddb_key(&conn)?.map(SteamGridDb::new)
    } else {
        None
    };
    let steam = steam::discover();
    let http = if allow_network || sgdb.is_some() {
        Some(UreqClient::new())
    } else {
        None
    };
    let ctx = ResolveContext {
        http: http.as_ref().map(|client| client as &dyn HttpClient),
        steam: steam.as_ref(),
        sgdb: sgdb.as_ref(),
        allow_network,
        now: Utc::now(),
    };
    let targets = load_targets(&conn, game_id.as_deref())?;
    let total = targets.len() as u32;

    let summary = process_targets(
        &mut conn,
        &targets,
        data_dir,
        &ctx,
        force,
        cancel,
        |updated| {
            let _ = app.emit("cover:updated", updated);
        },
        |done| {
            let _ = app.emit("covers:progress", CoversProgress { done, total });
        },
    );
    let _ = app.emit("covers:done", summary.clone());
    Ok(summary)
}

pub fn start_cover_worker(
    app: AppHandle,
    db_path: PathBuf,
    data_dir: PathBuf,
    running: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    game_id: Option<String>,
    force: bool,
) -> bool {
    if running.swap(true, Ordering::SeqCst) {
        return false;
    }
    cancel.store(false, Ordering::SeqCst);
    let guard = RunningGuard(running);
    std::thread::spawn(move || {
        let _guard = guard;
        let result = catch_unwind(AssertUnwindSafe(|| {
            run_worker(&app, &db_path, &data_dir, game_id, force, &cancel)
        }));
        match result {
            Ok(Ok(_)) => {}
            Ok(Err(err)) => {
                tracing::warn!(error = %err, "cover worker failed");
                let _ = app.emit("covers:error", err.to_string());
            }
            Err(_) => {
                tracing::error!("cover worker panicked");
                let _ = app.emit("covers:error", "cover worker panicked");
            }
        }
    });
    true
}

struct RunningGuard(Arc<AtomicBool>);

impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
