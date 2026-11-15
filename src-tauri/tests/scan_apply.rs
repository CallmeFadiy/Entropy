use antropic_core::db;
use antropic_core::models::LaunchCandidate;
use antropic_core::models::{InstallationStatus, Session, SessionStatus};
use antropic_launcher_lib::scan::apply::{apply_exe_choice, apply_scan, ScannedGame};
use antropic_launcher_lib::scan::metadata::PeInfo;
use antropic_launcher_lib::scan::DiscoveredExe;
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

fn create_game(root: &Path, folder: &str, exe: &str) -> PathBuf {
    let dir = root.join(folder);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(exe), b"fake exe").unwrap();
    dir
}

fn scanned(folder: &str, game_dir: &Path, exe: &str) -> ScannedGame {
    let exe_path = game_dir.join(exe);
    ScannedGame {
        folder_name: folder.to_string(),
        game_dir: game_dir.to_path_buf(),
        chosen: Some(DiscoveredExe {
            game_dir: game_dir.to_path_buf(),
            exe_path,
            depth: 0,
            size: 1_000,
        }),
        candidates: Vec::new(),
        pe: Some(PeInfo {
            product_name: Some(folder.to_string()),
            company_name: Some("Test Studio".into()),
            file_description: None,
            version: Some("1.0.0.0".into()),
        }),
        cover: None,
    }
}

fn ambiguous(folder: &str, game_dir: &Path, exes: &[&str]) -> ScannedGame {
    let candidates = exes
        .iter()
        .map(|exe| LaunchCandidate {
            path: game_dir.join(exe),
            score: 100,
            product_name: None,
            size: 1_000,
        })
        .collect();
    ScannedGame {
        folder_name: folder.to_string(),
        game_dir: game_dir.to_path_buf(),
        chosen: None,
        candidates,
        pe: None,
        cover: None,
    }
}

fn count_games(conn: &rusqlite::Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM games", [], |row| row.get(0))
        .unwrap()
}

fn game_id(conn: &rusqlite::Connection, title: &str) -> String {
    conn.query_row("SELECT id FROM games WHERE title = ?1", [title], |row| {
        row.get(0)
    })
    .unwrap()
}

fn installation(conn: &rusqlite::Connection, game_id: &str) -> antropic_core::models::Installation {
    db::installation_for_game(conn, game_id).unwrap().unwrap()
}

#[test]
fn first_scan_adds_games_and_rescan_does_not_duplicate() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let ashen = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    let neon = create_game(tmp.path(), "Neon Drift", "NeonDrift.exe");
    let games = vec![
        scanned("Ashen Vale", &ashen, "AshenVale.exe"),
        scanned("Neon Drift", &neon, "NeonDrift.exe"),
    ];

    let first = apply_scan(&mut conn, tmp.path(), &games, true, &[], Utc::now()).unwrap();
    assert_eq!(first.added, 2);
    assert_eq!(count_games(&conn), 2);

    let second = apply_scan(&mut conn, tmp.path(), &games, true, &[], Utc::now()).unwrap();
    assert_eq!(second.added, 0);
    assert_eq!(count_games(&conn), 2);
}

#[test]
fn missing_folder_keeps_game_and_sessions() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let ashen = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &ashen, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();

    let id = game_id(&conn, "Ashen Vale");
    let inst = installation(&conn, &id);
    let now = Utc::now();
    db::insert_session(
        &conn,
        &Session {
            id: "s1".into(),
            game_id: id.clone(),
            installation_id: Some(inst.id),
            started_at: now - chrono::Duration::hours(1),
            ended_at: Some(now),
            last_heartbeat: now,
            duration_sec: 3600,
            exit_code: Some(0),
            status: SessionStatus::Ended,
            error: None,
            tracker_pid: None,
            created_at: now - chrono::Duration::hours(1),
        },
    )
    .unwrap();

    fs::remove_dir_all(&ashen).unwrap();
    let summary = apply_scan(&mut conn, tmp.path(), &[], true, &[], Utc::now()).unwrap();
    assert_eq!(summary.missing, 1);

    let stats = db::stats_for_game(&conn, &id).unwrap();
    assert_eq!(stats.total_sec, 3600);
    assert_eq!(installation(&conn, &id).status, InstallationStatus::Missing);
}

#[test]
fn moved_folder_keeps_game_id() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let first_dir = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &first_dir, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();
    let id = game_id(&conn, "Ashen Vale");

    let moved = tmp.path().join("Ashen Vale Moved");
    fs::rename(&first_dir, &moved).unwrap();
    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &moved, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();

    assert_eq!(game_id(&conn, "Ashen Vale"), id);
    assert_eq!(
        installation(&conn, &id).exe_path,
        moved.join("AshenVale.exe")
    );
    assert_eq!(count_games(&conn), 1);
}

#[test]
fn second_copy_is_a_separate_game() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let first = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &first, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();

    let copy = create_game(tmp.path(), "Ashen Vale Copy", "AshenVale.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[
            scanned("Ashen Vale", &first, "AshenVale.exe"),
            scanned("Ashen Vale", &copy, "AshenVale.exe"),
        ],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();

    assert_eq!(count_games(&conn), 2);
}

#[test]
fn manual_title_and_exe_survive_rescan() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let dir = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &dir, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();
    let id = game_id(&conn, "Ashen Vale");
    let inst = installation(&conn, &id);

    conn.execute(
        "UPDATE games SET title = 'Manual Name', manual_fields = '[\"title\"]' WHERE id = ?1",
        [&id],
    )
    .unwrap();
    conn.execute(
        "UPDATE installations SET exe_path = ?2, args = '--manual', manual_install_fields = '[\"exe_path\",\"args\"]' WHERE id = ?1",
        [&inst.id, dir.join("Manual.exe").to_string_lossy().as_ref()],
    )
    .unwrap();

    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &dir, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();

    let game = db::get_game(&conn, &id).unwrap().unwrap();
    assert_eq!(game.title, "Manual Name");
    let updated = installation(&conn, &id);
    assert_eq!(updated.exe_path, dir.join("Manual.exe"));
    assert_eq!(updated.args, "--manual");
}

#[test]
fn ambiguous_exe_stores_candidates_and_choice_wins() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let dir = create_game(tmp.path(), "Ashen Vale", "Ashen Vale.exe");
    fs::write(dir.join("AshenVale.exe"), b"other").unwrap();
    let game = ambiguous("Ashen Vale", &dir, &["Ashen Vale.exe", "AshenVale.exe"]);
    apply_scan(&mut conn, tmp.path(), &[game], true, &[], Utc::now()).unwrap();

    let id = game_id(&conn, "Ashen Vale");
    let inst = installation(&conn, &id);
    assert_eq!(inst.status, InstallationStatus::NeedsChoice);
    assert_eq!(inst.launch_candidates.len(), 2);

    apply_exe_choice(&mut conn, &id, &dir.join("AshenVale.exe"), Utc::now()).unwrap();
    let chosen = installation(&conn, &id);
    assert_eq!(chosen.status, InstallationStatus::Installed);
    assert_eq!(chosen.exe_path, dir.join("AshenVale.exe"));
    assert!(chosen
        .manual_install_fields
        .iter()
        .any(|field| field == "exe_path"));
}

#[test]
fn ambiguous_exe_choice_survives_rescan() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let dir = create_game(tmp.path(), "Ashen Vale", "Ashen Vale.exe");
    fs::write(dir.join("AshenVale.exe"), b"other").unwrap();
    let scan = || ambiguous("Ashen Vale", &dir, &["Ashen Vale.exe", "AshenVale.exe"]);
    apply_scan(&mut conn, tmp.path(), &[scan()], true, &[], Utc::now()).unwrap();
    let id = game_id(&conn, "Ashen Vale");
    apply_exe_choice(&mut conn, &id, &dir.join("AshenVale.exe"), Utc::now()).unwrap();
    let chosen = installation(&conn, &id);

    apply_scan(&mut conn, tmp.path(), &[scan()], true, &[], Utc::now()).unwrap();
    let installation = installation(&conn, &id);
    assert_eq!(installation.status, InstallationStatus::Installed);
    assert_eq!(installation.exe_path, dir.join("AshenVale.exe"));
    assert_eq!(installation.fingerprint_strong, chosen.fingerprint_strong);
}

#[test]
fn moved_library_root_keeps_game_id_and_stats() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let root1 = tmp.path().join("Games1");
    let first = create_game(&root1, "Ashen Vale", "AshenVale.exe");
    apply_scan(
        &mut conn,
        &root1,
        &[scanned("Ashen Vale", &first, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();
    let id = game_id(&conn, "Ashen Vale");
    let now = Utc::now();
    db::insert_session(
        &conn,
        &Session {
            id: "s1".into(),
            game_id: id.clone(),
            installation_id: Some(installation(&conn, &id).id),
            started_at: now - chrono::Duration::hours(1),
            ended_at: Some(now),
            last_heartbeat: now,
            duration_sec: 3600,
            exit_code: Some(0),
            status: SessionStatus::Ended,
            error: None,
            tracker_pid: None,
            created_at: now - chrono::Duration::hours(1),
        },
    )
    .unwrap();

    let root2 = tmp.path().join("Games2");
    fs::rename(&root1, &root2).unwrap();
    apply_scan(
        &mut conn,
        &root2,
        &[scanned(
            "Ashen Vale",
            &root2.join("Ashen Vale"),
            "AshenVale.exe",
        )],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();

    assert_eq!(game_id(&conn, "Ashen Vale"), id);
    assert_eq!(db::stats_for_game(&conn, &id).unwrap().total_sec, 3600);
    assert_eq!(count_games(&conn), 1);
}

#[test]
fn blocked_folder_is_not_marked_missing_while_others_are() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let ashen = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    let neon = create_game(tmp.path(), "Neon Drift", "NeonDrift.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[
            scanned("Ashen Vale", &ashen, "AshenVale.exe"),
            scanned("Neon Drift", &neon, "NeonDrift.exe"),
        ],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();

    fs::remove_dir_all(&neon).unwrap();
    let summary = apply_scan(&mut conn, tmp.path(), &[], true, &[ashen], Utc::now()).unwrap();

    assert_eq!(summary.missing, 1);
    assert_eq!(
        installation(&conn, &game_id(&conn, "Ashen Vale")).status,
        InstallationStatus::Installed
    );
    assert_eq!(
        installation(&conn, &game_id(&conn, "Neon Drift")).status,
        InstallationStatus::Missing
    );
}

#[test]
fn unavailable_root_changes_nothing() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let dir = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &dir, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();
    let id = game_id(&conn, "Ashen Vale");

    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(tmp.path()).unwrap();
    assert!(apply_scan(&mut conn, tmp.path(), &[], true, &[], Utc::now()).is_err());
    assert_eq!(
        installation(&conn, &id).status,
        InstallationStatus::Installed
    );
}

#[test]
fn incomplete_scan_does_not_mark_missing() {
    let tmp = tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();

    let dir = create_game(tmp.path(), "Ashen Vale", "AshenVale.exe");
    apply_scan(
        &mut conn,
        tmp.path(),
        &[scanned("Ashen Vale", &dir, "AshenVale.exe")],
        true,
        &[],
        Utc::now(),
    )
    .unwrap();
    let id = game_id(&conn, "Ashen Vale");

    fs::remove_dir_all(&dir).unwrap();
    apply_scan(&mut conn, tmp.path(), &[], false, &[], Utc::now()).unwrap();
    assert_eq!(
        installation(&conn, &id).status,
        InstallationStatus::Installed
    );
}
