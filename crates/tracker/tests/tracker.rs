use antropic_core::db;
use antropic_core::instance::create_ui_mutex;
use antropic_core::launch::LaunchRequest;
use antropic_core::models::{Game, Installation, InstallationStatus, Session, SessionStatus};
use chrono::Utc;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tempfile::{tempdir, TempDir};

static UI_TESTS: Mutex<()> = Mutex::new(());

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

fn make_request(db_path: &Path, tmp: &TempDir, args: &str) -> LaunchRequest {
    LaunchRequest {
        db: db_path.to_path_buf(),
        session_id: "s1".into(),
        game_id: "g1".into(),
        installation_id: "i1".into(),
        exe: PathBuf::from(env!("CARGO_BIN_EXE_test-game")),
        cwd: tmp.path().to_path_buf(),
        args: args.to_string(),
        return_ui: false,
        ui_exe: PathBuf::new(),
    }
}

fn write_request(dir: &TempDir, request: &LaunchRequest) -> PathBuf {
    let path = dir.path().join("launch.json");
    std::fs::write(&path, serde_json::to_vec_pretty(request).unwrap()).unwrap();
    path
}

fn run_tracker(
    request: &LaunchRequest,
    tmp: &TempDir,
    heartbeat_ms: &str,
    marker: Option<&Path>,
) -> (ExitStatus, Duration) {
    let request_path = write_request(tmp, request);
    let mut command = Command::new(env!("CARGO_BIN_EXE_antropic-tracker"));
    command.args([
        "--request",
        request_path.to_str().unwrap(),
        "--heartbeat-ms",
        heartbeat_ms,
    ]);
    if let Some(marker) = marker {
        command.env("TEST_UI_MARKER", marker);
    }
    let started = Instant::now();
    let status = command.status().unwrap();
    (status, started.elapsed())
}

fn session_status(db_path: &Path) -> SessionStatus {
    let conn = db::open(db_path).unwrap();
    db::get_session(&conn, "s1").unwrap().unwrap().status
}

fn wait_for_status(db_path: &Path, wanted: SessionStatus, timeout: Duration) -> Session {
    let deadline = Instant::now() + timeout;
    loop {
        let conn = db::open(db_path).unwrap();
        if let Some(session) = db::get_session(&conn, "s1").unwrap() {
            if session.status == wanted {
                return session;
            }
        }
        if Instant::now() > deadline {
            panic!("session did not become {wanted:?} in time");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn wait_for_file(path: &Path, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while !path.exists() {
        if Instant::now() > deadline {
            panic!("file {} did not appear", path.display());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[test]
fn runs_game_and_records_session() {
    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let request = make_request(&db_path, &tmp, "--sleep-ms 600");

    let (status, _) = run_tracker(&request, &tmp, "100", None);
    assert!(status.success(), "tracker exited with {status}");

    let conn = db::open(&db_path).unwrap();
    let session = db::get_session(&conn, "s1").unwrap().unwrap();
    assert_eq!(session.status, SessionStatus::Ended);
    assert!((0..=5).contains(&session.duration_sec));
}

#[test]
fn launches_game_from_a_path_longer_than_260_chars() {
    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let long_dir = tmp.path().join("a".repeat(120)).join("b".repeat(120));
    std::fs::create_dir_all(&long_dir).unwrap();
    let long_exe = long_dir.join("test-game.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_test-game"), &long_exe).unwrap();
    assert!(long_exe.to_string_lossy().len() > 260);

    let mut request = make_request(&db_path, &tmp, "--sleep-ms 100");
    request.exe = long_exe;
    let (status, _) = run_tracker(&request, &tmp, "100", None);
    assert!(status.success(), "tracker exited with {status}");
    assert_eq!(session_status(&db_path), SessionStatus::Ended);
}

#[test]
fn tracks_child_after_parent_exits() {
    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let request = make_request(&db_path, &tmp, "--spawn-child-sleep-ms 700");

    let (status, elapsed) = run_tracker(&request, &tmp, "100", None);
    assert!(status.success());
    assert!(
        elapsed >= Duration::from_millis(500),
        "tracker returned before the child exited: {elapsed:?}"
    );
    assert_eq!(session_status(&db_path), SessionStatus::Ended);
}

#[test]
fn records_abnormal_exit_as_crashed() {
    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let request = make_request(&db_path, &tmp, "--abort");

    let (status, _) = run_tracker(&request, &tmp, "100", None);
    assert!(status.success());
    assert_eq!(session_status(&db_path), SessionStatus::Crashed);
}

#[test]
fn spawns_ui_unless_mutex_exists() {
    let _guard = UI_TESTS.lock().unwrap();

    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let marker = tmp.path().join("ui-marker");
    let mut request = make_request(&db_path, &tmp, "--sleep-ms 100");
    request.return_ui = true;
    request.ui_exe = PathBuf::from(env!("CARGO_BIN_EXE_test-ui"));

    let (status, _) = run_tracker(&request, &tmp, "100", Some(&marker));
    assert!(status.success());
    wait_for_file(&marker, Duration::from_secs(2));
    let content = std::fs::read_to_string(&marker).unwrap();
    assert_eq!(content, "g1|");

    let tmp2 = tempdir().unwrap();
    let db_path2 = seed(tmp2.path());
    let marker2 = tmp2.path().join("ui-marker-2");
    let mut request2 = make_request(&db_path2, &tmp2, "--sleep-ms 100");
    request2.return_ui = true;
    request2.ui_exe = PathBuf::from(env!("CARGO_BIN_EXE_test-ui"));
    let _mutex = create_ui_mutex().unwrap();

    let (status, _) = run_tracker(&request2, &tmp2, "100", Some(&marker2));
    assert!(status.success());
    std::thread::sleep(Duration::from_millis(300));
    assert!(!marker2.exists(), "tracker spawned UI while mutex was held");
}

#[test]
fn does_not_spawn_ui_when_return_ui_is_false() {
    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let marker = tmp.path().join("ui-marker-off");
    let mut request = make_request(&db_path, &tmp, "--sleep-ms 100");
    request.return_ui = false;
    request.ui_exe = PathBuf::from(env!("CARGO_BIN_EXE_test-ui"));

    let (status, _) = run_tracker(&request, &tmp, "100", Some(&marker));
    assert!(status.success());
    std::thread::sleep(Duration::from_millis(300));
    assert!(!marker.exists(), "tracker ignored return_ui=false");
}

#[test]
fn writes_pending_journal_when_db_is_locked() {
    let tmp = tempdir().unwrap();
    let db_path = seed(tmp.path());
    let request = make_request(&db_path, &tmp, "--sleep-ms 2000");

    let request_path = write_request(&tmp, &request);
    let mut child = Command::new(env!("CARGO_BIN_EXE_antropic-tracker"))
        .args([
            "--request",
            request_path.to_str().unwrap(),
            "--heartbeat-ms",
            "100",
        ])
        .spawn()
        .unwrap();

    wait_for_status(&db_path, SessionStatus::Running, Duration::from_secs(2));
    let lock = db::open(&db_path).unwrap();
    lock.execute_batch("BEGIN EXCLUSIVE").unwrap();

    let status = child.wait().unwrap();
    assert!(status.success());
    lock.execute_batch("ROLLBACK").unwrap();

    let pending = tmp.path().join("pending");
    let journal = pending.join("session-s1.json");
    assert!(
        journal.exists(),
        "journal was not written to {}",
        pending.display()
    );

    let conn = db::open(&db_path).unwrap();
    let imported = db::import_pending(&conn, &pending).unwrap();
    assert_eq!(imported, 1);
    let session = db::get_session(&conn, "s1").unwrap().unwrap();
    assert_eq!(session.status, SessionStatus::Ended);
    assert!(!journal.exists());
}
