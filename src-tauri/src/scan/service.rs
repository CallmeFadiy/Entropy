use antropic_core::models::LaunchCandidate;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::images::{accent_from_image, find_local_cover, import_cover, CoverFiles};
use crate::scan::apply::{apply_scan, ScannedGame};
use crate::scan::classify::classify;
use crate::scan::metadata::{clean_title, read_pe};
use crate::scan::{discover_collect, rank, ScanError, ScanSummary};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub phase: String,
    pub checked: u32,
    pub found: u32,
    pub total: Option<u32>,
}

pub fn run_scan(
    conn: &mut rusqlite::Connection,
    root: &Path,
    data_dir: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(ScanProgress),
    now: DateTime<Utc>,
) -> Result<ScanSummary, ScanError> {
    let discovery = discover_collect(root)?;
    let folders = &discovery.folders;
    let total = folders.len() as u32;
    progress(ScanProgress {
        phase: "discover".into(),
        checked: 0,
        found: total,
        total: Some(total),
    });

    let mut scanned = Vec::new();
    for (index, folder) in folders.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            break;
        }

        let folder_name = folder
            .game_dir
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| clean_title(""));
        let ranked = rank(&folder_name, &folder.exes);
        if ranked.candidates.is_empty() {
            continue;
        }

        let chosen = ranked.chosen.clone();
        let pe = chosen
            .as_ref()
            .and_then(|exe| read_pe(&exe.exe_path))
            .or_else(|| {
                ranked
                    .candidates
                    .first()
                    .and_then(|candidate| read_pe(&candidate.path))
            });
        if !classify(&folder_name, &folder.exes, &folder.signals, pe.as_ref()).is_game {
            continue;
        }

        let cover = cover_for(
            &folder.game_dir,
            &data_dir.join("covers").join(&folder_name),
            now,
        );

        scanned.push(ScannedGame {
            folder_name,
            game_dir: folder.game_dir.clone(),
            chosen,
            candidates: ranked.candidates,
            pe,
            cover,
        });

        progress(ScanProgress {
            phase: "rank".into(),
            checked: index as u32 + 1,
            found: scanned.len() as u32,
            total: Some(total),
        });
    }

    let complete = !cancel.load(Ordering::SeqCst);
    let mut summary = apply_scan(conn, root, &scanned, complete, &discovery.blocked, now)?;
    summary.errors = discovery.errors;
    progress(ScanProgress {
        phase: "done".into(),
        checked: total,
        found: summary.added + summary.updated,
        total: Some(total),
    });
    Ok(summary)
}

#[allow(dead_code)]
fn make_scanned(
    folder_name: &str,
    game_dir: &Path,
    chosen: Option<crate::scan::DiscoveredExe>,
    candidates: Vec<LaunchCandidate>,
) -> ScannedGame {
    let pe = chosen.as_ref().and_then(|exe| read_pe(&exe.exe_path));
    ScannedGame {
        folder_name: folder_name.to_string(),
        game_dir: game_dir.to_path_buf(),
        chosen,
        candidates,
        pe,
        cover: None,
    }
}

fn cover_for(game_dir: &Path, out_dir: &Path, now: DateTime<Utc>) -> Option<CoverFiles> {
    let source = find_local_cover(game_dir)?;
    let cover = out_dir.join("cover.webp");
    let backdrop = out_dir.join("backdrop.webp");
    let accent_file = out_dir.join("accent.txt");
    let meta = crate::covers::CoverMeta {
        schema: 1,
        source: crate::covers::CoverSource::Local,
        checked_at: now,
        steam_app_id: None,
        source_path: Some(source.clone()),
    };

    let source_time = std::fs::metadata(&source)
        .and_then(|metadata| metadata.modified())
        .ok();
    let cover_time = std::fs::metadata(&cover)
        .and_then(|metadata| metadata.modified())
        .ok();

    if cover.exists()
        && backdrop.exists()
        && source_time
            .zip(cover_time)
            .map(|(source, cover)| source <= cover)
            .unwrap_or(false)
    {
        let accent = std::fs::read_to_string(&accent_file)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .or_else(|| {
                image::open(&backdrop)
                    .ok()
                    .map(|image| accent_from_image(&image))
            })
            .unwrap_or_else(|| "#d9a441".into());
        let _ = crate::covers::meta::write(out_dir, &meta);
        return Some(CoverFiles {
            cover,
            backdrop,
            accent,
        });
    }

    match import_cover(&source, out_dir) {
        Ok(files) => {
            let _ = std::fs::write(&accent_file, &files.accent);
            let _ = crate::covers::meta::write(out_dir, &meta);
            Some(files)
        }
        Err(err) => {
            tracing::warn!(error = %err, "could not import local cover");
            None
        }
    }
}
