use antropic_core::db;
use antropic_core::models::{Game, GameStats, Installation, InstallationStatus, Session};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameCardDto {
    pub id: String,
    pub title: String,
    pub cover_file: Option<String>,
    pub backdrop_file: Option<String>,
    pub hero_file: Option<String>,
    pub logo_file: Option<String>,
    pub accent: Option<String>,
    pub total_sec: i64,
    pub session_count: i64,
    pub last_played: Option<String>,
    pub added_at: String,
    pub status: String,
    pub hidden: bool,
    pub tags: Vec<String>,
    pub collection_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CollectionDto {
    pub id: String,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameDto {
    pub id: String,
    pub title: String,
    pub description: String,
    pub notes: String,
    pub developer: Option<String>,
    pub release_year: Option<i32>,
    pub tags: Vec<String>,
    pub cover_file: Option<String>,
    pub backdrop_file: Option<String>,
    pub hero_file: Option<String>,
    pub logo_file: Option<String>,
    pub accent: Option<String>,
    pub cover_source: Option<String>,
    pub manual_fields: Vec<String>,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CandidateDto {
    pub path: String,
    pub score: i32,
    pub product_name: Option<String>,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InstallationDto {
    pub id: String,
    pub root_path: String,
    pub exe_path: String,
    pub working_dir: String,
    pub args: String,
    pub status: String,
    pub candidates: Vec<CandidateDto>,
    pub manual_fields: Vec<String>,
    pub exe_size: Option<u64>,
    pub install_size_bytes: Option<u64>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StatsDto {
    pub total_sec: i64,
    pub session_count: i64,
    pub last_played: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionDto {
    pub id: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_sec: i64,
    pub exit_code: Option<i32>,
    pub status: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GamePageDto {
    pub game: GameDto,
    pub installation: Option<InstallationDto>,
    pub stats: StatsDto,
    pub sessions: Vec<SessionDto>,
    pub needs_choice: bool,
    pub collections: Vec<CollectionDto>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGameDto {
    pub title: Option<String>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub tags: Option<Vec<String>>,
    pub args: Option<String>,
    pub working_dir: Option<String>,
    pub hidden: Option<bool>,
}

pub fn list_games(
    conn: &rusqlite::Connection,
    data_dir: &Path,
) -> Result<Vec<GameCardDto>, AppError> {
    let mut stmt = conn.prepare("SELECT id FROM games ORDER BY sort_title")?;
    let ids: Vec<String> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    drop(stmt);

    let mut cards = Vec::with_capacity(ids.len());
    for id in ids {
        let Some(game) = db::get_game(conn, &id)? else {
            continue;
        };
        let installation = db::installation_for_game(conn, &id)?;
        let stats = db::stats_for_game(conn, &id)?;
        cards.push(GameCardDto {
            id: game.id.clone(),
            title: game.title.clone(),
            cover_file: absolute(game.cover_path.as_deref(), data_dir),
            backdrop_file: absolute(game.backdrop_path.as_deref(), data_dir),
            hero_file: sibling_art(game.cover_path.as_deref(), "hero.webp", data_dir),
            logo_file: sibling_art(game.cover_path.as_deref(), "logo.png", data_dir),
            accent: game.accent.clone(),
            total_sec: stats.total_sec,
            session_count: stats.session_count,
            last_played: stats.last_played.map(antropic_core::time::to_db),
            added_at: antropic_core::time::to_db(game.created_at),
            status: installation
                .as_ref()
                .map(|installation| status_string(installation.status))
                .unwrap_or_else(|| "missing".into()),
            hidden: game.hidden,
            tags: game.tags.clone(),
            collection_ids: db::collection_ids_for_game(conn, &id)?,
        });
    }
    Ok(cards)
}

pub fn list_collections(conn: &rusqlite::Connection) -> Result<Vec<CollectionDto>, AppError> {
    let counts: std::collections::HashMap<_, _> =
        db::collection_counts(conn)?.into_iter().collect();
    Ok(db::list_collections(conn)?
        .into_iter()
        .map(|collection| CollectionDto {
            count: counts.get(&collection.id).copied().unwrap_or(0),
            id: collection.id,
            name: collection.name,
        })
        .collect())
}

pub fn create_collection(
    conn: &rusqlite::Connection,
    name: &str,
    now: DateTime<Utc>,
) -> Result<CollectionDto, AppError> {
    let name = validate_collection_name(name)?;
    let sort_order = db::list_collections(conn)?
        .iter()
        .map(|collection| collection.sort_order)
        .max()
        .unwrap_or(0)
        + 1;
    let collection = antropic_core::models::Collection {
        id: Uuid::new_v4().to_string(),
        name,
        sort_order,
        created_at: now,
        updated_at: now,
    };
    db::insert_collection(conn, &collection)?;
    Ok(CollectionDto {
        id: collection.id,
        name: collection.name,
        count: 0,
    })
}

pub fn rename_collection(
    conn: &rusqlite::Connection,
    id: &str,
    name: &str,
    now: DateTime<Utc>,
) -> Result<CollectionDto, AppError> {
    let name = validate_collection_name(name)?;
    let mut collection = db::list_collections(conn)?
        .into_iter()
        .find(|collection| collection.id == id)
        .ok_or_else(|| AppError::new("not_found", "collection does not exist"))?;
    collection.name = name;
    collection.updated_at = now;
    db::update_collection(conn, &collection)?;
    let count = db::collection_counts(conn)?
        .into_iter()
        .find(|(collection_id, _)| collection_id == id)
        .map(|(_, count)| count)
        .unwrap_or(0);
    Ok(CollectionDto {
        id: collection.id,
        name: collection.name,
        count,
    })
}

pub fn delete_collection(conn: &rusqlite::Connection, id: &str) -> Result<(), AppError> {
    if !db::delete_collection(conn, id)? {
        return Err(AppError::new("not_found", "collection does not exist"));
    }
    Ok(())
}

pub fn set_game_collections(
    conn: &mut rusqlite::Connection,
    game_id: &str,
    collection_ids: &[String],
    now: DateTime<Utc>,
    data_dir: &Path,
) -> Result<GamePageDto, AppError> {
    db::get_game(conn, game_id)?
        .ok_or_else(|| AppError::new("not_found", "game does not exist"))?;
    db::set_game_collections(conn, game_id, collection_ids, now)?;
    get_game_page(conn, game_id, data_dir)
}

fn validate_collection_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::new(
            "invalid_name",
            "collection name cannot be empty",
        ));
    }
    if name.chars().count() > 60 {
        return Err(AppError::new(
            "invalid_name",
            "collection name is longer than 60 characters",
        ));
    }
    Ok(name.to_string())
}

pub fn get_game_page(
    conn: &rusqlite::Connection,
    id: &str,
    data_dir: &Path,
) -> Result<GamePageDto, AppError> {
    let game =
        db::get_game(conn, id)?.ok_or_else(|| AppError::new("not_found", "game does not exist"))?;
    let installation = db::installation_for_game(conn, id)?;
    let stats = db::stats_for_game(conn, id)?;
    let sessions = db::sessions_for_game(conn, id, 10)?;
    let collections = db::collections_for_game(conn, id)?
        .into_iter()
        .map(|collection| CollectionDto {
            id: collection.id,
            name: collection.name,
            count: 0,
        })
        .collect();
    Ok(GamePageDto {
        game: to_game_dto(&game, data_dir),
        needs_choice: installation
            .as_ref()
            .is_some_and(|installation| installation.status == InstallationStatus::NeedsChoice),
        installation: installation.as_ref().map(to_installation_dto),
        stats: to_stats_dto(&stats),
        sessions: sessions.iter().map(to_session_dto).collect(),
        collections,
    })
}

pub fn update_game(
    conn: &rusqlite::Connection,
    id: &str,
    patch: &UpdateGameDto,
    now: DateTime<Utc>,
    data_dir: &Path,
) -> Result<GamePageDto, AppError> {
    let mut game =
        db::get_game(conn, id)?.ok_or_else(|| AppError::new("not_found", "game does not exist"))?;

    let mut installation = if patch.args.is_some() || patch.working_dir.is_some() {
        Some(
            db::installation_for_game(conn, id)?
                .ok_or_else(|| AppError::new("not_found", "installation does not exist"))?,
        )
    } else {
        None
    };
    let working_dir = match &patch.working_dir {
        Some(value) => {
            let path = Path::new(value);
            if !path.is_dir() {
                return Err(AppError::new(
                    "invalid_working_dir",
                    "working directory does not exist",
                ));
            }
            Some(path.to_path_buf())
        }
        None => None,
    };

    if let Some(title) = &patch.title {
        let title = title.trim();
        if title.is_empty() {
            return Err(AppError::new("invalid_title", "title cannot be empty"));
        }
        game.title = title.to_string();
        game.sort_title = title.to_lowercase();
        push_manual(&mut game.manual_fields, "title");
    }
    if let Some(description) = &patch.description {
        game.description = description.clone();
        push_manual(&mut game.manual_fields, "description");
    }
    if let Some(notes) = &patch.notes {
        game.notes = notes.clone();
        push_manual(&mut game.manual_fields, "notes");
    }
    if let Some(tags) = &patch.tags {
        game.tags = tags.clone();
        push_manual(&mut game.manual_fields, "tags");
    }
    if let Some(hidden) = patch.hidden {
        game.hidden = hidden;
    }
    game.updated_at = now;
    db::update_game(conn, &game)?;

    if let Some(installation) = installation.as_mut() {
        if let Some(args) = &patch.args {
            installation.args = args.clone();
            push_manual(&mut installation.manual_install_fields, "args");
        }
        if let Some(path) = working_dir {
            installation.working_dir = path;
            push_manual(&mut installation.manual_install_fields, "working_dir");
        }
        installation.last_seen_at = Some(now);
        db::update_installation(conn, installation)?;
    }

    get_game_page(conn, id, data_dir)
}

pub fn set_game_cover(
    conn: &rusqlite::Connection,
    id: &str,
    source: &Path,
    data_dir: &Path,
    now: DateTime<Utc>,
) -> Result<GamePageDto, AppError> {
    let mut game =
        db::get_game(conn, id)?.ok_or_else(|| AppError::new("not_found", "game does not exist"))?;
    let out_dir = data_dir.join("covers").join(id);
    let files = crate::images::import_cover(source, &out_dir)
        .map_err(|err| AppError::new("cover", err.to_string()))?;
    crate::images::remove_sgdb_art(&out_dir);

    game.cover_path = Some(files.cover.to_string_lossy().to_string());
    game.backdrop_path = Some(files.backdrop.to_string_lossy().to_string());
    game.accent = Some(files.accent);
    push_manual(&mut game.manual_fields, "cover");
    game.updated_at = now;
    db::update_game(conn, &game)?;
    let _ = crate::covers::meta::write(
        &out_dir,
        &crate::covers::CoverMeta {
            schema: 1,
            source: crate::covers::CoverSource::Manual,
            checked_at: now,
            steam_app_id: None,
            source_path: None,
        },
    );
    get_game_page(conn, id, data_dir)
}

pub fn choose_exe(
    conn: &mut rusqlite::Connection,
    id: &str,
    path: &Path,
    now: DateTime<Utc>,
    data_dir: &Path,
) -> Result<GamePageDto, AppError> {
    let installation = db::installation_for_game(conn, id)?
        .ok_or_else(|| AppError::new("not_found", "installation does not exist"))?;
    let allowed = installation
        .launch_candidates
        .iter()
        .any(|candidate| crate::scan::path_key(&candidate.path) == crate::scan::path_key(path));
    if !allowed {
        return Err(AppError::new(
            "invalid_candidate",
            "chosen exe is not one of the launch candidates",
        ));
    }
    crate::scan::apply_exe_choice(conn, id, path, now)
        .map_err(|err| AppError::new("choose_exe", err.to_string()))?;
    get_game_page(conn, id, data_dir)
}

pub fn relink_game(
    conn: &mut rusqlite::Connection,
    id: &str,
    exe: &Path,
    now: DateTime<Utc>,
    data_dir: &Path,
) -> Result<GamePageDto, AppError> {
    let metadata = std::fs::metadata(exe)
        .map_err(|_| AppError::new("invalid_exe", "chosen exe does not exist"))?;
    if !metadata.is_file() {
        return Err(AppError::new("invalid_exe", "chosen exe is not a file"));
    }

    let mut game =
        db::get_game(conn, id)?.ok_or_else(|| AppError::new("not_found", "game does not exist"))?;
    let mut installation = db::installation_for_game(conn, id)?
        .ok_or_else(|| AppError::new("not_found", "installation does not exist"))?;

    let pe = crate::scan::read_pe(exe);
    let product = pe
        .as_ref()
        .and_then(|info| info.product_name.as_deref())
        .unwrap_or_default();
    let exe_name = exe
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    installation.root_path = infer_game_root(exe);
    installation.exe_path = exe.to_path_buf();
    installation.working_dir = crate::scan::default_working_dir(exe);
    installation.status = InstallationStatus::Installed;
    installation.exe_size = Some(metadata.len());
    installation.install_size_bytes = None;
    installation.size_checked_at = None;
    installation.version = pe.as_ref().and_then(|info| info.version.clone());
    installation.fingerprint_strong =
        antropic_core::fingerprint::strong(&exe_name, metadata.len(), product);
    let folder_name = installation
        .root_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    installation.fingerprint_weak =
        antropic_core::fingerprint::weak(&exe_name, product, &folder_name);
    installation.launch_candidates.clear();
    installation.last_seen_at = Some(now);
    push_manual(&mut installation.manual_install_fields, "exe_path");
    push_manual(&mut installation.manual_install_fields, "working_dir");
    db::update_installation(conn, &installation)?;

    game.updated_at = now;
    db::update_game(conn, &game)?;
    get_game_page(conn, id, data_dir)
}

pub fn delete_game(conn: &rusqlite::Connection, id: &str) -> Result<(), AppError> {
    let changed = conn.execute("DELETE FROM games WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::new("not_found", "game does not exist"));
    }
    Ok(())
}

fn push_manual(fields: &mut Vec<String>, name: &str) {
    if !fields.iter().any(|field| field == name) {
        fields.push(name.to_string());
    }
}

fn infer_game_root(exe: &Path) -> PathBuf {
    let mut directory = exe
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    for _ in 0..3 {
        let name = directory
            .file_name()
            .map(|value| value.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !matches!(
            name.as_str(),
            "win64" | "win32" | "binaries" | "x64" | "x86"
        ) {
            break;
        }
        let Some(parent) = directory.parent() else {
            break;
        };
        directory = parent.to_path_buf();
    }
    directory
}

#[allow(dead_code)]
fn to_game_dto(game: &Game, data_dir: &Path) -> GameDto {
    GameDto {
        id: game.id.clone(),
        title: game.title.clone(),
        description: game.description.clone(),
        notes: game.notes.clone(),
        developer: game.developer.clone(),
        release_year: game.release_year,
        tags: game.tags.clone(),
        cover_file: absolute(game.cover_path.as_deref(), data_dir),
        backdrop_file: absolute(game.backdrop_path.as_deref(), data_dir),
        hero_file: sibling_art(game.cover_path.as_deref(), "hero.webp", data_dir),
        logo_file: sibling_art(game.cover_path.as_deref(), "logo.png", data_dir),
        accent: game.accent.clone(),
        cover_source: cover_source(game),
        manual_fields: game.manual_fields.clone(),
        hidden: game.hidden,
    }
}

fn cover_source(game: &Game) -> Option<String> {
    let cover = game.cover_path.as_deref()?;
    let dir = Path::new(cover).parent()?;
    if let Some(meta) = crate::covers::meta::read(dir) {
        return Some(meta.source.as_str().to_string());
    }
    Some("local".into())
}

#[allow(dead_code)]
fn to_installation_dto(installation: &Installation) -> InstallationDto {
    InstallationDto {
        id: installation.id.clone(),
        root_path: installation.root_path.to_string_lossy().to_string(),
        exe_path: installation.exe_path.to_string_lossy().to_string(),
        working_dir: installation.working_dir.to_string_lossy().to_string(),
        args: installation.args.clone(),
        status: installation.status.as_str().to_string(),
        candidates: installation
            .launch_candidates
            .iter()
            .map(|candidate| CandidateDto {
                path: candidate.path.to_string_lossy().to_string(),
                score: candidate.score,
                product_name: candidate.product_name.clone(),
                size: candidate.size,
            })
            .collect(),
        manual_fields: installation.manual_install_fields.clone(),
        exe_size: installation.exe_size,
        install_size_bytes: installation.install_size_bytes,
        version: installation.version.clone(),
    }
}

#[allow(dead_code)]
fn to_stats_dto(stats: &GameStats) -> StatsDto {
    StatsDto {
        total_sec: stats.total_sec,
        session_count: stats.session_count,
        last_played: stats.last_played.map(antropic_core::time::to_db),
    }
}

#[allow(dead_code)]
fn to_session_dto(session: &Session) -> SessionDto {
    SessionDto {
        id: session.id.clone(),
        started_at: antropic_core::time::to_db(session.started_at),
        ended_at: session.ended_at.map(antropic_core::time::to_db),
        duration_sec: session.duration_sec,
        exit_code: session.exit_code,
        status: session.status.as_str().to_string(),
        error: session.error.clone(),
    }
}

#[allow(dead_code)]
fn status_string(status: InstallationStatus) -> String {
    match status {
        InstallationStatus::Installed => "installed",
        InstallationStatus::Missing => "missing",
        InstallationStatus::NeedsChoice => "needsChoice",
    }
    .to_string()
}

#[allow(dead_code)]
fn sibling_art(cover: Option<&str>, name: &str, data_dir: &Path) -> Option<String> {
    let cover = cover?;
    let path = Path::new(cover).parent()?.join(name);
    if path.is_file() {
        let text = path.to_string_lossy();
        absolute(Some(text.as_ref()), data_dir)
    } else {
        None
    }
}

fn absolute(value: Option<&str>, data_dir: &Path) -> Option<String> {
    value.map(|value| {
        let path = Path::new(value);
        if path.is_absolute() {
            value.to_string()
        } else {
            data_dir.join(path).to_string_lossy().to_string()
        }
    })
}
