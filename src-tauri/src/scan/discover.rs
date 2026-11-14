use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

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
}

pub fn discover(root: &Path) -> Result<Vec<FolderCandidate>, ScanError> {
    let metadata = std::fs::metadata(root)
        .map_err(|err| ScanError::RootUnavailable(format!("{}: {err}", root.display())))?;
    if !metadata.is_dir() {
        return Err(ScanError::RootUnavailable(format!(
            "{} is not a directory",
            root.display()
        )));
    }

    let mut folders = Vec::new();
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let game_dir = entry.path();
        let mut exes = Vec::new();

        for walk in WalkDir::new(&game_dir)
            .max_depth(3)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| !skip_directory(entry))
        {
            let Ok(entry) = walk else {
                continue;
            };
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
            let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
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
            folders.push(FolderCandidate { game_dir, exes });
        }
    }

    folders.sort_by(|left, right| {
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
    Ok(folders)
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
