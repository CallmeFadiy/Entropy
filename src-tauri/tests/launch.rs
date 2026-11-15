use antropic_core::db;
use antropic_core::models::{Game, Installation, InstallationStatus, Session, SessionStatus};
use antropic_launcher_lib::launch::{
    build_request, parse_initial_route, resolve_tracker_path, wait_for_start, StartOutcome,
};
use chrono::Utc;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tempfile::tempdir;

fn seed(db_path: &Path, status: SessionStatus, error: Option<&str>) {
    let mut conn = db::open(db_path).unwrap();
    db::migrate(&mut conn).unwrap();
    let now = Utc::now();

    let game = Game {
        id: "g1".into(),
        title: "Test Game".into(),
        sort_title: "test game".into(),
        description: String::new(),
        notes: String::new(),
        cover_path: None,
        backdrop_path: None,
        accent: None,
        developer: None,
        release_year: None,
        tags: Vec::new(),
        favorite: false,
        hidden: false,
        manual_fields: Vec::new(),
        created_at: now,
        updated_at: now,
    };
    db::insert_game(&conn, &game).unwrap();

    let installation = Installation {
        id: "i1".into(),
        game_id: "g1".into(),
        root_path: PathBuf::from(r"D:\Games\Test"),
        exe_path: PathBuf::from(r"D:\Games\Test\Game.exe"),
        working_dir: PathBuf::from(r"D:\Games\Test"),
        args: String::new(),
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
        added_at: now,
    };
    db::insert_installation(&conn, &installation).unwrap();

    let session = Session {
        id: "s1".into(),
        game_id: "g1".into(),
        installation_id: Some("i1".into()),
        started_at: now,
        ended_at: None,
        last_heartbeat: now,
        duration_sec: 0,
        exit_code: None,
        status,
        error: error.map(str::to_string),
        tracker_pid: None,
        created_at: now,
    };
    db::insert_session(&conn, &session).unwrap();
}

fn installation_fixture() -> Installation {
    let root = PathBuf::from(r"D:\Игры\Стальная Тень");
    Installation {
        id: "i1".into(),
        game_id: "g1".into(),
        root_path: root.clone(),
        exe_path: root.join("SteelShade.exe"),
        working_dir: root,
        args: "--windowed".into(),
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
    }
}

#[test]
fn waits_until_session_becomes_running() {
    let tmp = tempdir().unwrap();
    let db_path = tmp.path().join("library.db");
    seed(&db_path, SessionStatus::Starting, None);

    let path = db_path.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        let conn = db::open(&path).unwrap();
        db::update_session_running(&conn, "s1", 1234, Utc::now()).unwrap();
    });

    let outcome = wait_for_start(&db_path, "s1", Duration::from_millis(500)).unwrap();
    assert_eq!(outcome, StartOutcome::Running);
}

#[test]
fn returns_failed_and_timeout() {
    let tmp = tempdir().unwrap();
    let failed_db = tmp.path().join("failed.db");
    seed(&failed_db, SessionStatus::Failed, Some("boom"));
    let outcome = wait_for_start(&failed_db, "s1", Duration::from_millis(200)).unwrap();
    assert_eq!(outcome, StartOutcome::Failed("boom".into()));

    let timeout_db = tmp.path().join("timeout.db");
    seed(&timeout_db, SessionStatus::Starting, None);
    let outcome = wait_for_start(&timeout_db, "s1", Duration::from_millis(150)).unwrap();
    assert_eq!(outcome, StartOutcome::Timeout);
}

#[test]
fn preserves_cyrillic_and_spaces_in_request() {
    let installation = installation_fixture();
    let request = build_request(
        Path::new("library.db"),
        "s1",
        "g1",
        &installation,
        Path::new("ui.exe"),
        true,
    );

    assert!(request.exe.to_string_lossy().contains("Стальная Тень"));
    assert_eq!(request.args, "--windowed");
    assert_eq!(request.cwd, installation.working_dir);
    assert!(request.return_ui);
}

#[test]
fn parses_initial_route_flags() {
    assert_eq!(
        parse_initial_route(&["--game-id".into(), "g1".into()])
            .game_id
            .as_deref(),
        Some("g1")
    );
    assert_eq!(
        parse_initial_route(&["--error=launch".into()])
            .error
            .as_deref(),
        Some("launch")
    );
}

#[test]
fn env_override_wins_for_tracker_path() {
    let override_path = PathBuf::from(r"C:\custom\antropic-tracker.exe");
    let resolved = resolve_tracker_path(
        Some(override_path.clone()),
        Path::new(r"C:\app\antropic-launcher.exe"),
        Path::new(r"C:\repo\src-tauri"),
    );
    assert_eq!(resolved, override_path);
}
