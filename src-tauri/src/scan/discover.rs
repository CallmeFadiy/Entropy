use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

use super::classify::FolderSignals;
use super::metadata::is_pe_file;
use super::ScanError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredExe {
    pub game_dir: PathBuf,
    pub exe_path: PathBuf,
    pub depth: u32,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderCandidate {
    pub game_dir: PathBuf,
    pub exes: Vec<DiscoveredExe>,
    pub signals: FolderSignals,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Discovery {
    pub folders: Vec<FolderCandidate>,
    pub errors: Vec<String>,
    /// Paths whose contents could not be fully read. Installations under these
    /// paths must not be marked `missing` by this scan.
    pub blocked: Vec<PathBuf>,
}

pub fn discover(root: &Path) -> Result<Vec<FolderCandidate>, ScanError> {
    Ok(discover_collect(root)?.folders)
}

pub fn discover_collect(root: &Path) -> Result<Discovery, ScanError> {
    let metadata = std::fs::metadata(root)
        .map_err(|err| ScanError::RootUnavailable(format!("{}: {err}", root.display())))?;
    if !metadata.is_dir() {
        return Err(ScanError::RootUnavailable(format!(
            "{} is not a directory",
            root.display()
        )));
    }

    let mut discovery = Discovery::default();
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(err) => {
            return Err(ScanError::RootUnavailable(format!(
                "{}: {err}",
                root.display()
            )))
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                discovery.errors.push(format!("{}: {err}", root.display()));
                discovery.blocked.push(root.to_path_buf());
                continue;
            }
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(err) => {
                discovery
                    .errors
                    .push(format!("{}: {err}", entry.path().display()));
                discovery.blocked.push(entry.path());
                continue;
            }
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let game_dir = entry.path();
        let mut exes = Vec::new();
        let mut signals = FolderSignals::default();

        for walk in WalkDir::new(&game_dir)
            .max_depth(3)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| !skip_directory(entry))
        {
            let entry = match walk {
                Ok(entry) => entry,
                Err(err) => {
                    discovery.errors.push(format!(
                        "{}: {err}",
                        err.path()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| game_dir.display().to_string())
                    ));
                    discovery.blocked.push(game_dir.clone());
                    continue;
                }
            };
            let file_name = entry.file_name().to_string_lossy().to_lowercase();
            if entry.file_type().is_dir() {
                if entry.depth() == 1
                    && matches!(
                        file_name.as_str(),
                        "data" | "content" | "assets" | "binaries"
                    )
                {
                    signals.data_marker = true;
                }
                continue;
            }
            if matches!(
                file_name.as_str(),
                "unityplayer.dll" | "ue4game.exe" | "ue5game.exe"
            ) {
                signals.engine_marker = true;
            }
            if matches!(
                file_name.as_str(),
                "steam_api.dll"
                    | "steam_api64.dll"
                    | "steam_appid.txt"
                    | "galaxy.dll"
                    | "galaxy64.dll"
                    | "goggame.dll"
            ) {
                signals.steam_marker = true;
            }
            if file_name == "steam_appid.txt" && signals.steam_appid.is_none() {
                signals.steam_appid = std::fs::read_to_string(entry.path())
                    .ok()
                    .and_then(|text| crate::covers::steam::parse_appid_txt(&text));
            }
            let extension = entry
                .path()
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_lowercase();
            if matches!(
                extension.as_str(),
                "pak" | "assets" | "uasset" | "umap" | "bank" | "bundle" | "ress"
            ) {
                signals.data_marker = true;
            }
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if !path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
            {
                continue;
            }
            if !is_pe_file(path) {
                continue;
            }
            let size = match entry.metadata() {
                Ok(metadata) => metadata.len(),
                Err(err) => {
                    discovery.errors.push(format!("{}: {err}", path.display()));
                    discovery.blocked.push(game_dir.clone());
                    0
                }
            };
            let depth = entry.depth().saturating_sub(1) as u32;
            exes.push(DiscoveredExe {
                game_dir: game_dir.clone(),
                exe_path: path.to_path_buf(),
                depth,
                size,
            });
        }

        if !exes.is_empty() {
            exes.sort_by(|left, right| left.exe_path.cmp(&right.exe_path));
            discovery.folders.push(FolderCandidate {
                game_dir,
                exes,
                signals,
            });
        }
    }

    discovery.folders.sort_by(|left, right| {
        left.game_dir
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .cmp(
                &right
                    .game_dir
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            )
    });
    Ok(discovery)
}

fn skip_directory(entry: &DirEntry) -> bool {
    if !entry.file_type().is_dir() {
        return false;
    }
    let name = entry.file_name().to_string_lossy().to_lowercase();
    name.starts_with('.')
        || matches!(
            name.as_str(),
            "redist"
                | "_commonredist"
                | "directx"
                | "dotnet"
                | "vcredist"
                | "easyanticheat"
                | "battleye"
                | "node_modules"
        )
}
