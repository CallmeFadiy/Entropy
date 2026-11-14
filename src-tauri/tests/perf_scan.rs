use antropic_launcher_lib::scan::{discover, rank};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use tempfile::tempdir;

#[test]
#[ignore]
fn scan_500_folders_under_two_seconds() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    fs::create_dir_all(&root).unwrap();
    let exe = std::env::current_exe().unwrap();

    for index in 0..500 {
        let game = root.join(format!("Game {index:03}"));
        fs::create_dir_all(&game).unwrap();
        fs::hard_link(&exe, game.join("Game.exe")).unwrap();
    }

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
        "scan_500: {} folders, {} ranked, {:?}",
        folders.len(),
        ranked,
        elapsed
    );
    assert_eq!(folders.len(), 500);
    assert!(elapsed.as_millis() < 2_000, "scan took {elapsed:?}");
    let _ = PathBuf::new();
}
