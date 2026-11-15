use antropic_core::db;
use antropic_core::launch::LaunchRequest;
use antropic_core::models::{Game, Installation, InstallationStatus, Session, SessionStatus};
use chrono::{Duration, Utc};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration as StdDuration, Instant};
use tempfile::tempdir;

fn seed(tmp: &Path) -> PathBuf {
    let db_path = tmp.join("library.db");
    let mut conn = db::open(&db_path).unwrap();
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
        root_path: tmp.to_path_buf(),
        exe_path: tmp.join("test-game.exe"),
        working_dir: tmp.to_path_buf(),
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
        status: SessionStatus::Starting,
        error: None,
        tracker_pid: None,
        created_at: now,
    };
    db::insert_session(&conn, &session).unwrap();
    drop(conn);
    db_path
}

fn session_status(db_path: &Path) -> SessionStatus {
    let conn = db::open(db_path).unwrap();
    db::get_session(&conn, "s1").unwrap().unwrap().status
}

fn wait_for_running(db_path: &Path) {
    let deadline = Instant::now() + StdDuration::from_secs(3);
    while session_status(db_path) != SessionStatus::Running {
        assert!(Instant::now() < deadline, "tracker never reported running");
        std::thread::sleep(StdDuration::from_millis(25));
    }
}

fn game_is_running() -> bool {
    let output = Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq test-game.exe"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).contains("test-game.exe")
}

#[test]
fn killing_tracker_does_not_kill_game_and_session_is_interrupted() {
    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let request = LaunchRequest {
        db: db_path.clone(),
        session_id: "s1".into(),
        game_id: "g1".into(),
        installation_id: "i1".into(),
        exe: PathBuf::from(env!("CARGO_BIN_EXE_test-game")),
        cwd: tmp.path().to_path_buf(),
        args: "--sleep-ms 3000".into(),
        return_ui: false,
        ui_exe: PathBuf::new(),
    };
    let request_path = tmp.path().join("launch.json");
    std::fs::write(&request_path, serde_json::to_vec(&request).unwrap()).unwrap();

    let mut tracker = Command::new(env!("CARGO_BIN_EXE_antropic-tracker"))
        .args([
            "--request",
            request_path.to_str().unwrap(),
            "--heartbeat-ms",
            "100",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    wait_for_running(&db_path);
    assert!(game_is_running());

    tracker.kill().unwrap();
    let _ = tracker.wait();
    std::thread::sleep(StdDuration::from_millis(200));
    assert!(game_is_running(), "game exited when the tracker was killed");

    let _ = Command::new("taskkill")
        .args(["/IM", "test-game.exe", "/F"])
        .output();

    let conn = db::open(&db_path).unwrap();
    let report = db::reconcile_sessions(&conn, Utc::now() + Duration::minutes(10)).unwrap();
    assert_eq!(report.interrupted_running, 1);
    let session = db::get_session(&conn, "s1").unwrap().unwrap();
    assert_eq!(session.status, SessionStatus::Interrupted);
    assert!(session.duration_sec >= 0);
}
