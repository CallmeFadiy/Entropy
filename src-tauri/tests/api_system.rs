use antropic_core::db;
use antropic_core::models::{Game, Installation, InstallationStatus, Session, SessionStatus};
use antropic_launcher_lib::backup::{ensure_daily_backup, prune_backups};
use antropic_launcher_lib::settings::{
    cover_downloads_enabled, get_settings, set_settings, validate_root, SettingsPatchDto,
};
use antropic_launcher_lib::stats::{get_stats, refresh_install_size};
use chrono::{Duration, Utc};
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;

fn game() -> Game {
    let now = Utc::now();
    Game {
        id: "g1".into(),
        title: "Ashen Vale".into(),
        sort_title: "ashen vale".into(),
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
    }
}

fn installation(root: PathBuf) -> Installation {
    Installation {
        id: "i1".into(),
        game_id: "g1".into(),
        root_path: root.clone(),
        exe_path: root.join("Game.exe"),
        working_dir: root,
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
        added_at: Utc::now(),
    }
}

fn seed(conn: &Connection, root: PathBuf) {
    db::insert_game(conn, &game()).unwrap();
    db::insert_installation(conn, &installation(root)).unwrap();
}

fn add_session(
    conn: &Connection,
    id: &str,
    started_at: chrono::DateTime<Utc>,
    duration: i64,
    status: SessionStatus,
) {
    db::insert_session(
        conn,
        &Session {
            id: id.into(),
            game_id: "g1".into(),
            installation_id: Some("i1".into()),
            started_at,
            ended_at: Some(started_at + Duration::seconds(duration)),
            last_heartbeat: started_at,
            duration_sec: duration,
            exit_code: Some(0),
            status,
            error: None,
            tracker_pid: None,
            created_at: started_at,
        },
    )
    .unwrap();
}

#[test]
fn settings_round_trip_and_validation() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let data = tempdir().unwrap();
    let settings = get_settings(&conn, data.path(), "0.1.0").unwrap();
    assert_eq!(settings.after_launch, "close");
    assert!(settings.return_after_game);
    assert!(settings.root_path.is_none());
    assert_eq!(settings.download_covers, None);

    let root = tempdir().unwrap();
    let patch = SettingsPatchDto {
        root_path: Some(root.path().to_string_lossy().to_string()),
        after_launch: Some("keep".into()),
        return_after_game: Some(false),
        download_covers: Some(true),
        show_hidden: Some(true),
        steamgriddb_enabled: None,
        steamgriddb_api_key: None,
    };
    let saved = set_settings(&conn, &patch, data.path(), "0.1.0").unwrap();
    assert_eq!(saved.after_launch, "keep");
    assert!(!saved.return_after_game);
    assert_eq!(saved.download_covers, Some(true));
    assert!(saved.show_hidden);
    assert_eq!(
        saved.root_path.as_deref(),
        Some(root.path().to_string_lossy().as_ref())
    );
}

#[test]
fn cover_downloads_are_off_until_chosen() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    assert!(!cover_downloads_enabled(&conn).unwrap());

    let patch = SettingsPatchDto {
        download_covers: Some(false),
        ..Default::default()
    };
    set_settings(&conn, &patch, std::path::Path::new("."), "0.1.0").unwrap();
    assert!(!cover_downloads_enabled(&conn).unwrap());

    let patch = SettingsPatchDto {
        download_covers: Some(true),
        ..Default::default()
    };
    set_settings(&conn, &patch, std::path::Path::new("."), "0.1.0").unwrap();
    assert!(cover_downloads_enabled(&conn).unwrap());
}

#[test]
fn rejects_system_roots() {
    assert!(validate_root(std::path::Path::new(r"C:\")).is_err());
    assert!(validate_root(std::path::Path::new(r"c:\windows")).is_err());
    assert!(validate_root(std::path::Path::new(r"C:\Program Files")).is_err());
    let temp = tempdir().unwrap();
    assert!(validate_root(temp.path()).is_ok());
}

#[test]
fn stats_filter_by_period_and_exclude_failed() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let data = tempdir().unwrap();
    seed(&conn, data.path().join("game"));

    let now = Utc::now();
    add_session(
        &conn,
        "s1",
        now - Duration::days(10),
        3600,
        SessionStatus::Ended,
    );
    add_session(
        &conn,
        "s2",
        now - Duration::days(40),
        1800,
        SessionStatus::Ended,
    );
    add_session(
        &conn,
        "s3",
        now - Duration::days(5),
        600,
        SessionStatus::Failed,
    );

    let month = get_stats(&conn, Some(30), now).unwrap();
    assert_eq!(month.total_sec, 3600);
    assert_eq!(month.session_count, 1);
    assert_eq!(month.games_played, 1);
    assert_eq!(month.average_sec, 3600);
    assert_eq!(month.top.len(), 1);
    assert_eq!(month.recent.len(), 1);

    let all = get_stats(&conn, None, now).unwrap();
    assert_eq!(all.total_sec, 5400);
    assert_eq!(all.session_count, 2);
}

#[test]
fn prunes_backups_to_five_newest() {
    let dir = tempdir().unwrap();
    for index in 0..6 {
        fs::write(
            dir.path().join(format!("library-2026010{index}-000000.db")),
            b"backup",
        )
        .unwrap();
    }
    let removed = prune_backups(dir.path(), 5).unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(
        removed[0].file_name().unwrap().to_string_lossy(),
        "library-20260100-000000.db"
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 5);
}

#[test]
fn creates_a_daily_backup() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("library.db");
    let mut conn = db::open(&db_path).unwrap();
    db::migrate(&mut conn).unwrap();
    let path = ensure_daily_backup(&conn, dir.path(), Utc::now(), true)
        .unwrap()
        .expect("backup path");
    assert!(path.exists());
    let backup = db::open(&path).unwrap();
    let version: i64 = backup
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 3);
}

#[test]
fn size_cache_recomputes_after_24h() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let root = tempdir().unwrap();
    fs::write(root.path().join("a.bin"), vec![0_u8; 100]).unwrap();
    fs::write(root.path().join("b.bin"), vec![0_u8; 200]).unwrap();
    seed(&conn, root.path().to_path_buf());

    let now = Utc::now();
    let first = refresh_install_size(&conn, "g1", now).unwrap();
    assert_eq!(first, Some(300));

    fs::write(root.path().join("c.bin"), vec![0_u8; 300]).unwrap();
    let cached = refresh_install_size(&conn, "g1", now + Duration::hours(1)).unwrap();
    assert_eq!(cached, Some(300));

    let mut installation = db::installation_for_game(&conn, "g1").unwrap().unwrap();
    installation.size_checked_at = Some(now - Duration::hours(25));
    db::update_installation(&conn, &installation).unwrap();
    let refreshed = refresh_install_size(&conn, "g1", now).unwrap();
    assert_eq!(refreshed, Some(600));
}
