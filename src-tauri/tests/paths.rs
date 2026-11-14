use antropic_core::models::{Installation, InstallationStatus};
use antropic_launcher_lib::launch::build_request;
use antropic_launcher_lib::scan::{default_working_dir, discover, rank, read_pe};
use chrono::Utc;
use std::path::Path;
use tempfile::tempdir;

#[test]
fn discovers_game_in_a_path_longer_than_260_chars() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    let game_dir = root.join(format!("game-{}", "a".repeat(120)));
    let bin_dir = game_dir.join(format!("bin-{}", "b".repeat(120)));
    std::fs::create_dir_all(&bin_dir).unwrap();
    let exe = bin_dir.join("LongGame.exe");
    std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();

    assert!(exe.to_string_lossy().len() > 260, "{}", exe.display());
    let folders = discover(&root).unwrap();
    assert_eq!(folders.len(), 1);
    let folder_name = folders[0]
        .game_dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    let ranked = rank(&folder_name, &folders[0].exes);
    let chosen = ranked.chosen.expect("long-path exe should be chosen");
    assert!(read_pe(&chosen.exe_path).is_some());
    assert_eq!(default_working_dir(&chosen.exe_path), bin_dir);

    let installation = Installation {
        id: "i1".into(),
        game_id: "g1".into(),
        root_path: game_dir.clone(),
        exe_path: chosen.exe_path.clone(),
        working_dir: bin_dir.clone(),
        args: "--test".into(),
        status: InstallationStatus::Installed,
        launch_candidates: Vec::new(),
        manual_install_fields: Vec::new(),
        fingerprint_strong: String::new(),
        fingerprint_weak: String::new(),
        exe_size: None,
        install_size_bytes: None,
        size_checked_at: None,
        version: None,
        last_seen_at: None,
        added_at: Utc::now(),
    };
    let request = build_request(
        Path::new("C:\\data\\library.db"),
        "s1",
        "g1",
        &installation,
        Path::new("ui.exe"),
        true,
    );
    assert!(request.exe.to_string_lossy().len() > 260);
}
