use antropic_core::db;
use antropic_launcher_lib::scan::service::run_scan;
use antropic_launcher_lib::scan::{discover, rank};
use chrono::Utc;
use std::fs;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
use tempfile::tempdir;

fn create_500_games(root: &std::path::Path) {
    fs::create_dir_all(root).unwrap();
    let exe = std::env::current_exe().unwrap();
    for index in 0..500 {
        let game = root.join(format!("Game {index:03}"));
        fs::create_dir_all(&game).unwrap();
        fs::hard_link(&exe, game.join("Game.exe")).unwrap();
        fs::write(game.join("UnityPlayer.dll"), b"").unwrap();
    }
}

#[test]
#[ignore]
fn scan_500_folders_under_two_seconds() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    create_500_games(&root);

    let started = Instant::now();
    let folders = discover(&root).unwrap();
    let mut ranked = 0;
    for folder in &folders {
        let name = folder
            .game_dir
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        if rank(&name, &folder.exes).chosen.is_some() {
            ranked += 1;
        }
    }
    let elapsed = started.elapsed();
    println!(
        "discover_rank_500: {} folders, {} ranked, {:?}",
        folders.len(),
        ranked,
        elapsed
    );
    assert_eq!(folders.len(), 500);
    assert!(elapsed.as_millis() < 2_000, "scan took {elapsed:?}");
}

#[test]
#[ignore]
fn full_scan_500_folders_under_two_seconds() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    create_500_games(&root);

    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let cancel = AtomicBool::new(false);

    let started = Instant::now();
    let summary = run_scan(&mut conn, &root, tmp.path(), &cancel, |_| {}, Utc::now()).unwrap();
    let elapsed = started.elapsed();
    println!(
        "full_scan_500: added={} updated={} errors={} {:?}",
        summary.added,
        summary.updated,
        summary.errors.len(),
        elapsed
    );
    assert_eq!(summary.added, 500);
    assert!(elapsed.as_millis() < 2_000, "full scan took {elapsed:?}");
}
