use antropic_core::models::LaunchCandidate;

use super::DiscoveredExe;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ranked {
    pub chosen: Option<DiscoveredExe>,
    pub candidates: Vec<LaunchCandidate>,
}

pub fn rank(folder_name: &str, exes: &[DiscoveredExe]) -> Ranked {
    let folder_key = name_key(folder_name);
    let mut scored: Vec<(i32, &DiscoveredExe)> = exes
        .iter()
        .filter_map(|exe| {
            let stem = exe.exe_path.file_stem()?.to_string_lossy();
            if hard_excluded(&stem) {
                return None;
            }

            let key = name_key(&stem);
            let mut score = 0;
            if key == folder_key {
                score += 100;
            } else if !folder_key.is_empty()
                && (key.contains(&folder_key) || folder_key.contains(&key))
            {
                score += 40;
            }

            score += match exe.depth {
                0 => 10,
                1 => 5,
                _ => 0,
            };
            if stem.to_lowercase().contains("launcher") {
                score -= 30;
            }
            score += (exe.size.max(1) as f64).ln() as i32;
            Some((score, exe))
        })
        .collect();

    scored.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| right.1.size.cmp(&left.1.size))
            .then_with(|| left.1.exe_path.cmp(&right.1.exe_path))
    });

    let candidates = scored
        .iter()
        .map(|(score, exe)| LaunchCandidate {
            path: exe.exe_path.clone(),
            score: *score,
            product_name: None,
            size: exe.size,
        })
        .collect();

    let chosen = match scored.as_slice() {
        [] => None,
        [only] => Some((*only).1.clone()),
        [first, second, ..] if first.0 - second.0 < 20 => None,
        [first, ..] => Some((*first).1.clone()),
    };

    Ranked { chosen, candidates }
}

fn name_key(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn hard_excluded(name: &str) -> bool {
    let name = name.to_lowercase();
    [
        "unins",
        "uninstall",
        "setup",
        "installer",
        "vc_redist",
        "dxsetup",
        "directx",
        "dotnet",
        "crash",
        "helper",
        "updater",
    ]
    .iter()
    .any(|pattern| name.contains(pattern))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn exe(name: &str, depth: u32) -> DiscoveredExe {
        DiscoveredExe {
            game_dir: PathBuf::from("game"),
            exe_path: PathBuf::from(name),
            depth,
            size: 1_000,
        }
    }

    #[test]
    fn prefers_exe_matching_folder_name() {
        let exes = vec![
            exe("AshenVale.exe", 0),
            exe("UnityCrashHandler64.exe", 1),
            exe("unins000.exe", 1),
        ];
        assert_eq!(
            rank("Ashen Vale", &exes).chosen.unwrap().exe_path,
            Path::new("AshenVale.exe")
        );
    }

    #[test]
    fn ambiguous_exes_need_choice() {
        let exes = vec![exe("Ashen Vale.exe", 0), exe("AshenVale.exe", 0)];
        let ranked = rank("Ashen Vale", &exes);
        assert!(ranked.chosen.is_none());
        assert_eq!(ranked.candidates.len(), 2);
    }

    #[test]
    fn launcher_suffix_is_penalized() {
        let exes = vec![
            exe("Game.exe", 0),
            exe("GameLauncher.exe", 0),
            exe("unins000.exe", 0),
        ];
        assert_eq!(
            rank("Game", &exes).chosen.unwrap().exe_path,
            Path::new("Game.exe")
        );
    }
}
