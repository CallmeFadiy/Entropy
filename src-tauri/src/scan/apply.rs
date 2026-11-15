use antropic_core::db;
use antropic_core::fingerprint::{strong, weak};
use antropic_core::models::{Game, Installation, InstallationStatus, LaunchCandidate};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::images::CoverFiles;
use crate::scan::metadata::{clean_title, default_working_dir, read_pe, PeInfo};
use crate::scan::{DiscoveredExe, ScanError};

#[derive(Debug, Clone)]
pub struct ScannedGame {
    pub folder_name: String,
    pub game_dir: PathBuf,
    pub chosen: Option<DiscoveredExe>,
    pub candidates: Vec<LaunchCandidate>,
    pub pe: Option<PeInfo>,
    pub cover: Option<CoverFiles>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub added: u32,
    pub updated: u32,
    pub missing: u32,
    pub needs_choice: u32,
    pub errors: Vec<String>,
}

struct Existing {
    game: Game,
    installation: Installation,
}

pub fn path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_lowercase()
}

pub fn apply_scan(
    conn: &mut Connection,
    root: &Path,
    scanned: &[ScannedGame],
    complete: bool,
    blocked: &[PathBuf],
    now: DateTime<Utc>,
) -> Result<ScanSummary, ScanError> {
    let metadata = std::fs::metadata(root)
        .map_err(|err| ScanError::RootUnavailable(format!("{}: {err}", root.display())))?;
    if !metadata.is_dir() {
        return Err(ScanError::RootUnavailable(format!(
            "{} is not a directory",
            root.display()
        )));
    }

    let tx = conn.transaction()?;
    let mut summary = ScanSummary::default();
    let root_key = path_key(root);
    let mut existing = load_existing(&tx)?;
    let mut used: HashSet<String> = HashSet::new();
    let mut seen_dirs: HashSet<String> = HashSet::new();
    let mut seen_paths: HashSet<String> = HashSet::new();

    for item in scanned {
        seen_dirs.insert(path_key(&item.game_dir));
        if let Some(chosen) = &item.chosen {
            seen_paths.insert(path_key(&chosen.exe_path));
        }
        for candidate in &item.candidates {
            seen_paths.insert(path_key(&candidate.path));
        }
    }

    for item in scanned {
        let dir_key = path_key(&item.game_dir);
        let mut index = existing.iter().position(|entry| {
            !used.contains(&entry.installation.id)
                && path_key(&entry.installation.root_path) == dir_key
        });

        if index.is_none() {
            if let Some(chosen) = &item.chosen {
                let exe_key = path_key(&chosen.exe_path);
                index = existing.iter().position(|entry| {
                    !used.contains(&entry.installation.id)
                        && path_key(&entry.installation.exe_path) == exe_key
                });
            }
        }

        if index.is_none() {
            if let Some(chosen) = &item.chosen {
                let product = item
                    .pe
                    .as_ref()
                    .and_then(|pe| pe.product_name.as_deref())
                    .unwrap_or_default();
                let exe_name = chosen
                    .exe_path
                    .file_name()
                    .map(|name| name.to_string_lossy())
                    .unwrap_or_default();
                let strong_key = strong(&exe_name, chosen.size, product);
                let weak_key = weak(&exe_name, product, &item.folder_name);
                let matches: Vec<usize> = existing
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| {
                        !used.contains(&entry.installation.id)
                            && !path_is_seen(&entry.installation, &seen_dirs, &seen_paths)
                            && (entry.installation.fingerprint_strong == strong_key
                                || entry.installation.fingerprint_weak == weak_key)
                            && (path_is_under(&entry.installation.root_path, &root_key)
                                || !entry.installation.root_path.exists())
                    })
                    .map(|(index, _)| index)
                    .collect();
                if matches.len() == 1 {
                    index = Some(matches[0]);
                }
            }
        }

        if let Some(index) = index {
            used.insert(existing[index].installation.id.clone());
            update_existing(&tx, &mut existing[index], item, now, &mut summary)?;
        } else {
            insert_new(&tx, item, now, &mut summary)?;
        }
    }

    if complete {
        let blocked_keys: Vec<String> = blocked.iter().map(|path| path_key(path)).collect();
        for entry in &existing {
            if used.contains(&entry.installation.id) {
                continue;
            }
            if !path_is_under(&entry.installation.root_path, &root_key) {
                continue;
            }
            if blocked_keys
                .iter()
                .any(|key| path_is_under(&entry.installation.root_path, key))
            {
                continue;
            }
            if entry.installation.status != InstallationStatus::Missing {
                tx.execute(
                    "UPDATE installations SET status = 'missing' WHERE id = ?1",
                    [&entry.installation.id],
                )?;
                summary.missing += 1;
            }
        }
    }

    tx.commit()?;
    Ok(summary)
}

fn path_is_seen(
    installation: &Installation,
    seen_dirs: &HashSet<String>,
    seen_paths: &HashSet<String>,
) -> bool {
    seen_dirs.contains(&path_key(&installation.root_path))
        || seen_paths.contains(&path_key(&installation.exe_path))
}

fn path_is_under(path: &Path, root_key: &str) -> bool {
    let key = path_key(path);
    key == root_key || key.starts_with(&format!("{root_key}/"))
}

fn load_existing(tx: &Transaction<'_>) -> Result<Vec<Existing>, ScanError> {
    let mut stmt = tx.prepare("SELECT id FROM games")?;
    let ids: Vec<String> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    drop(stmt);

    let mut out = Vec::new();
    for id in ids {
        let Some(game) = db::get_game(tx, &id)? else {
            continue;
        };
        let Some(installation) = db::installation_for_game(tx, &id)? else {
            continue;
        };
        out.push(Existing { game, installation });
    }
    Ok(out)
}

fn update_existing(
    tx: &Transaction<'_>,
    entry: &mut Existing,
    item: &ScannedGame,
    now: DateTime<Utc>,
    summary: &mut ScanSummary,
) -> Result<(), ScanError> {
    let manual_game = manual_fields(&entry.game.manual_fields);
    let manual_install = manual_fields(&entry.installation.manual_install_fields);
    let title = title_for(item);

    if !manual_game.contains("title") && !title.is_empty() {
        entry.game.title = title;
        entry.game.sort_title = entry.game.title.to_lowercase();
    }
    if !manual_game.contains("developer") {
        if let Some(developer) = item
            .pe
            .as_ref()
            .and_then(|pe| pe.company_name.clone())
            .filter(|name| !is_generic_company(name))
        {
            entry.game.developer = Some(developer);
        }
    }
    if !manual_game.contains("cover") {
        if let Some(cover) = &item.cover {
            entry.game.cover_path = Some(cover.cover.to_string_lossy().to_string());
            entry.game.backdrop_path = Some(cover.backdrop.to_string_lossy().to_string());
            entry.game.accent = Some(cover.accent.clone());
        }
    }
    entry.game.updated_at = now;
    update_game_row(tx, &entry.game)?;

    entry.installation.root_path = item.game_dir.clone();
    if let Some(chosen) = &item.chosen {
        if !manual_install.contains("exe_path") {
            entry.installation.exe_path = chosen.exe_path.clone();
            if !manual_install.contains("working_dir") {
                entry.installation.working_dir = default_working_dir(&entry.installation.exe_path);
            }
        }
    }

    let exe_path = entry.installation.exe_path.clone();
    let exe_exists = !exe_path.as_os_str().is_empty() && exe_path.is_file();
    if exe_exists {
        let size = std::fs::metadata(&exe_path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        // A manually pinned exe can differ from the scanner's choice, so its
        // fingerprint and version must come from the file that will actually
        // be launched.
        let actual_pe = if item
            .chosen
            .as_ref()
            .is_some_and(|chosen| path_key(&chosen.exe_path) == path_key(&exe_path))
        {
            item.pe.clone()
        } else {
            read_pe(&exe_path)
        };
        let actual_product = actual_pe
            .as_ref()
            .and_then(|pe| pe.product_name.as_deref())
            .unwrap_or_default();
        entry.installation.exe_size = Some(size);
        entry.installation.version = actual_pe.as_ref().and_then(|pe| pe.version.clone());
        entry.installation.fingerprint_strong = strong(&file_name(&exe_path), size, actual_product);
        entry.installation.fingerprint_weak =
            weak(&file_name(&exe_path), actual_product, &item.folder_name);
        entry.installation.status = InstallationStatus::Installed;
        entry.installation.launch_candidates.clear();
    } else {
        entry.installation.status = InstallationStatus::NeedsChoice;
        entry.installation.launch_candidates = item.candidates.clone();
        summary.needs_choice += 1;
    }
    entry.installation.last_seen_at = Some(now);
    update_installation_row(tx, &entry.installation)?;
    summary.updated += 1;
    Ok(())
}

fn insert_new(
    tx: &Transaction<'_>,
    item: &ScannedGame,
    now: DateTime<Utc>,
    summary: &mut ScanSummary,
) -> Result<(), ScanError> {
    let game_id = Uuid::new_v4().to_string();
    let title = title_for(item);
    let product = item
        .pe
        .as_ref()
        .and_then(|pe| pe.product_name.as_deref())
        .unwrap_or_default();
    let cover = item.cover.as_ref();
    let game = Game {
        id: game_id.clone(),
        title: title.clone(),
        sort_title: title.to_lowercase(),
        description: String::new(),
        notes: String::new(),
        cover_path: cover.map(|files| files.cover.to_string_lossy().to_string()),
        backdrop_path: cover.map(|files| files.backdrop.to_string_lossy().to_string()),
        accent: cover.map(|files| files.accent.clone()),
        developer: item
            .pe
            .as_ref()
            .and_then(|pe| pe.company_name.clone())
            .filter(|name| !is_generic_company(name)),
        release_year: None,
        tags: Vec::new(),
        favorite: false,
        hidden: false,
        manual_fields: Vec::new(),
        created_at: now,
        updated_at: now,
    };
    db::insert_game(tx, &game)?;

    let chosen = &item.chosen;
    let installation = Installation {
        id: Uuid::new_v4().to_string(),
        game_id,
        root_path: item.game_dir.clone(),
        exe_path: chosen
            .as_ref()
            .map(|chosen| chosen.exe_path.clone())
            .unwrap_or_default(),
        working_dir: chosen
            .as_ref()
            .map(|chosen| default_working_dir(&chosen.exe_path))
            .unwrap_or_else(|| item.game_dir.clone()),
        args: String::new(),
        status: if chosen.is_some() {
            InstallationStatus::Installed
        } else {
            InstallationStatus::NeedsChoice
        },
        launch_candidates: item.candidates.clone(),
        manual_install_fields: Vec::new(),
        fingerprint_strong: chosen
            .as_ref()
            .map(|chosen| strong(&file_name(&chosen.exe_path), chosen.size, product))
            .unwrap_or_default(),
        fingerprint_weak: chosen
            .as_ref()
            .map(|chosen| weak(&file_name(&chosen.exe_path), product, &item.folder_name))
            .unwrap_or_default(),
        exe_size: chosen.as_ref().map(|chosen| chosen.size),
        install_size_bytes: None,
        size_checked_at: None,
        version: item.pe.as_ref().and_then(|pe| pe.version.clone()),
        last_seen_at: Some(now),
        added_at: now,
    };
    db::insert_installation(tx, &installation)?;
    summary.added += 1;
    if chosen.is_none() {
        summary.needs_choice += 1;
    }
    Ok(())
}

fn update_game_row(tx: &Transaction<'_>, game: &Game) -> Result<(), ScanError> {
    tx.execute(
        "UPDATE games SET title = ?2, sort_title = ?3, description = ?4, notes = ?5, cover_path = ?6, backdrop_path = ?7, accent = ?8, developer = ?9, release_year = ?10, tags = ?11, favorite = ?12, manual_fields = ?13, updated_at = ?14 WHERE id = ?1",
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
            serde_json::to_string(&game.manual_fields)?,
            to_db(game.updated_at),
        ],
    )?;
    Ok(())
}

fn update_installation_row(
    tx: &Transaction<'_>,
    installation: &Installation,
) -> Result<(), ScanError> {
    tx.execute(
        "UPDATE installations SET root_path = ?2, exe_path = ?3, working_dir = ?4, args = ?5, status = ?6, launch_candidates = ?7, manual_install_fields = ?8, fingerprint_strong = ?9, fingerprint_weak = ?10, exe_size = ?11, install_size_bytes = ?12, size_checked_at = ?13, version = ?14, last_seen_at = ?15, added_at = ?16 WHERE id = ?1",
        params![
            installation.id,
            installation.root_path.to_string_lossy(),
            installation.exe_path.to_string_lossy(),
            installation.working_dir.to_string_lossy(),
            installation.args,
            installation.status.as_str(),
            serde_json::to_string(&installation.launch_candidates)?,
            serde_json::to_string(&installation.manual_install_fields)?,
            installation.fingerprint_strong,
            installation.fingerprint_weak,
            installation.exe_size.map(|value| value as i64),
            installation.install_size_bytes.map(|value| value as i64),
            installation.size_checked_at.map(to_db),
            installation.version,
            installation.last_seen_at.map(to_db),
            to_db(installation.added_at),
        ],
    )?;
    Ok(())
}

fn to_db(value: DateTime<Utc>) -> String {
    antropic_core::time::to_db(value)
}

fn manual_fields(values: &[String]) -> HashSet<String> {
    values.iter().cloned().collect()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn title_for(item: &ScannedGame) -> String {
    let product = item
        .pe
        .as_ref()
        .and_then(|pe| pe.product_name.as_deref())
        .unwrap_or_default();
    if !product.is_empty() && !is_generic_product(product) {
        product.to_string()
    } else {
        clean_title(&item.folder_name)
    }
}

fn is_generic_product(value: &str) -> bool {
    matches!(
        value.to_lowercase().as_str(),
        "unity player" | "unreal engine" | "application" | "game" | "launcher"
    )
}

fn is_generic_company(value: &str) -> bool {
    matches!(
        value.to_lowercase().as_str(),
        "unity" | "epic games" | "microsoft" | "valve"
    )
}

pub fn apply_exe_choice(
    conn: &mut Connection,
    game_id: &str,
    exe_path: &Path,
    now: DateTime<Utc>,
) -> Result<(), ScanError> {
    let tx = conn.transaction()?;
    let mut game = db::get_game(&tx, game_id)?
        .ok_or_else(|| ScanError::Parse(format!("game {game_id} does not exist")))?;
    let mut installation = db::installation_for_game(&tx, game_id)?
        .ok_or_else(|| ScanError::Parse(format!("installation for {game_id} does not exist")))?;

    let exe_key = path_key(exe_path);
    let allowed = installation
        .launch_candidates
        .iter()
        .any(|candidate| path_key(&candidate.path) == exe_key);
    if !allowed {
        return Err(ScanError::Parse(
            "chosen exe is not one of the launch candidates".into(),
        ));
    }
    let metadata = std::fs::metadata(exe_path)?;
    if !metadata.is_file() {
        return Err(ScanError::Parse("chosen exe does not exist".into()));
    }

    let pe = read_pe(exe_path);
    let product = pe
        .as_ref()
        .and_then(|info| info.product_name.as_deref())
        .unwrap_or_default();
    installation.exe_path = exe_path.to_path_buf();
    installation.working_dir = default_working_dir(exe_path);
    installation.status = InstallationStatus::Installed;
    installation.exe_size = Some(metadata.len());
    installation.version = pe.as_ref().and_then(|info| info.version.clone());
    installation.fingerprint_strong = strong(&file_name(exe_path), metadata.len(), product);
    let folder_name = installation
        .root_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    installation.fingerprint_weak = weak(&file_name(exe_path), product, &folder_name);
    installation.launch_candidates.clear();
    installation.manual_install_fields.push("exe_path".into());
    installation
        .manual_install_fields
        .push("working_dir".into());
    installation.manual_install_fields.sort();
    installation.manual_install_fields.dedup();
    installation.last_seen_at = Some(now);
    update_installation_row(&tx, &installation)?;

    game.updated_at = now;
    update_game_row(&tx, &game)?;
    tx.commit()?;
    Ok(())
}
