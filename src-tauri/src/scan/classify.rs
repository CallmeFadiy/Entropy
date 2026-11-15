use std::path::Path;

use super::metadata::PeInfo;
use super::DiscoveredExe;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FolderSignals {
    pub engine_marker: bool,
    pub steam_marker: bool,
    pub data_marker: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    pub is_game: bool,
    pub score: i32,
}

const DENY_FOLDERS: &[&str] = &[
    "commonredist",
    "directx",
    "dotnet",
    "vcredist",
    "support",
    "manual",
    "docs",
    "documentation",
    "soundtrack",
    "ost",
    "mods",
    "saves",
    "savegames",
    "config",
    "tools",
    "utilities",
    "utils",
    "editor",
    "sdk",
    "server",
    "dedicatedserver",
    "backup",
    "cache",
    "logs",
    "screenshots",
    "wallpapers",
    "bonus",
    "crack",
    "update",
    "patches",
    "redist",
    "installers",
];

const DENY_EXE: &[&str] = &[
    "setup", "install", "unins", "redist", "dxsetup", "dotnet", "crash", "updater", "helper",
];

const DENY_PE: &[&str] = &[
    "installer",
    "setup",
    "uninstall",
    "redistributable",
    "driver",
    "runtime",
    "sdk",
    "benchmark",
    "dedicated server",
    "editor",
];

pub fn classify(
    folder_name: &str,
    exes: &[DiscoveredExe],
    signals: &FolderSignals,
    pe: Option<&PeInfo>,
) -> Verdict {
    let folder = normalize(folder_name);
    if folder.is_empty() || DENY_FOLDERS.iter().any(|name| folder == *name) {
        return Verdict {
            is_game: false,
            score: 0,
        };
    }

    let usable: Vec<&DiscoveredExe> = exes
        .iter()
        .filter(|exe| !exe_is_denied(&exe.exe_path))
        .collect();
    if usable.is_empty() {
        return Verdict {
            is_game: false,
            score: 0,
        };
    }

    if let Some(pe) = pe {
        if pe_text_is_denied(pe) {
            return Verdict {
                is_game: false,
                score: 0,
            };
        }
    }

    let mut score = 0;
    if signals.engine_marker || signals.steam_marker {
        score += 4;
    }
    if signals.data_marker {
        score += 2;
    }

    if let Some(pe) = pe {
        if let Some(product) = pe.product_name.as_deref().filter(|v| !is_generic(v)) {
            if !product.trim().is_empty() {
                score += 2;
            }
        }
        if pe
            .company_name
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty() && !is_generic(value))
        {
            score += 1;
        }
        if pe
            .file_description
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty() && !is_generic(value))
        {
            score += 1;
        }
    }

    let max_size = usable.iter().map(|exe| exe.size).max().unwrap_or(0);
    if max_size >= 5 * 1024 * 1024 {
        score += 3;
    } else if max_size >= 1024 * 1024 {
        score += 1;
    }

    if usable.iter().any(|exe| {
        exe.exe_path
            .file_stem()
            .map(|stem| name_matches(&folder, &normalize(&stem.to_string_lossy())))
            .unwrap_or(false)
    }) {
        score += 1;
    }

    Verdict {
        is_game: score >= 4,
        score,
    }
}

fn exe_is_denied(path: &Path) -> bool {
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_lowercase();
    DENY_EXE.iter().any(|pattern| stem.contains(pattern))
}

fn pe_text_is_denied(pe: &PeInfo) -> bool {
    [pe.product_name.as_deref(), pe.file_description.as_deref()]
        .into_iter()
        .flatten()
        .any(|value| {
            let lower = value.to_lowercase();
            DENY_PE.iter().any(|pattern| lower.contains(pattern))
        })
}

fn is_generic(value: &str) -> bool {
    matches!(
        value.trim().to_lowercase().as_str(),
        "game"
            | "application"
            | "launcher"
            | "unity player"
            | "unreal engine"
            | "program"
            | "app"
            | "tool"
    )
}

fn name_matches(folder: &str, stem: &str) -> bool {
    if folder == stem {
        return true;
    }
    let shorter = folder.len().min(stem.len());
    shorter >= 4 && (folder.contains(stem) || stem.contains(folder))
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn exe(name: &str, size: u64) -> DiscoveredExe {
        DiscoveredExe {
            game_dir: PathBuf::from("game"),
            exe_path: PathBuf::from(name),
            depth: 0,
            size,
        }
    }

    fn verdict(folder: &str, exes: &[DiscoveredExe], signals: FolderSignals) -> Verdict {
        classify(folder, exes, &signals, None)
    }

    #[test]
    fn rejects_setup_only_folder() {
        let result = verdict(
            "Setup",
            &[exe("setup.exe", 2_000_000)],
            FolderSignals::default(),
        );
        assert!(!result.is_game);
    }

    #[test]
    fn rejects_redist_folder() {
        let result = verdict(
            "_CommonRedist",
            &[exe("dxsetup.exe", 800_000)],
            FolderSignals::default(),
        );
        assert!(!result.is_game);
    }

    #[test]
    fn accepts_unity_game() {
        let result = verdict(
            "Ashen Vale",
            &[exe("AshenVale.exe", 800_000)],
            FolderSignals {
                engine_marker: true,
                ..Default::default()
            },
        );
        assert!(result.is_game, "score {}", result.score);
    }

    #[test]
    fn accepts_large_game_exe() {
        let pe = PeInfo {
            product_name: Some("Ashen Vale".into()),
            company_name: Some("Grey Lantern".into()),
            file_description: Some("Ashen Vale".into()),
            version: None,
        };
        let result = classify(
            "Ashen Vale",
            &[exe("AshenVale.exe", 8_000_000)],
            &FolderSignals::default(),
            Some(&pe),
        );
        assert!(result.is_game, "score {}", result.score);
    }

    #[test]
    fn rejects_small_tool_without_markers() {
        let result = verdict(
            "Tool",
            &[exe("tool.exe", 120_000)],
            FolderSignals::default(),
        );
        assert!(!result.is_game);
    }

    #[test]
    fn rejects_installer_product() {
        let pe = PeInfo {
            product_name: Some("Setup".into()),
            company_name: None,
            file_description: Some("Installer".into()),
            version: None,
        };
        let result = classify(
            "Ashen Vale",
            &[exe("AshenVale.exe", 8_000_000)],
            &FolderSignals::default(),
            Some(&pe),
        );
        assert!(!result.is_game);
    }
}
