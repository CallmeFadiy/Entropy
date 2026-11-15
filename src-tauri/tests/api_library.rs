use antropic_core::db;
use antropic_core::models::{Game, Installation, InstallationStatus, Session, SessionStatus};
use antropic_launcher_lib::library::{
    choose_exe, delete_game, get_game_page, list_games, relink_game, set_game_cover, update_game,
    UpdateGameDto,
};
use chrono::{Duration, Utc};
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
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

fn installation() -> Installation {
    Installation {
        id: "i1".into(),
        game_id: "g1".into(),
        root_path: PathBuf::from(r"D:\Games\Ashen Vale"),
        exe_path: PathBuf::from(r"D:\Games\Ashen Vale\AshenVale.exe"),
        working_dir: PathBuf::from(r"D:\Games\Ashen Vale"),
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

fn seed(conn: &Connection) {
    db::insert_game(conn, &game()).unwrap();
    db::insert_installation(conn, &installation()).unwrap();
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

fn write_exe(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, b"fake exe").unwrap();
    path
}

#[test]
fn list_games_includes_stats_and_status() {
    let conn = db::open_in_memory().unwrap();
    let mut conn = conn;
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    let now = Utc::now();
    add_session(
        &conn,
        "s1",
        now - Duration::hours(2),
        3600,
        SessionStatus::Ended,
    );
    add_session(
        &conn,
        "s2",
        now - Duration::minutes(5),
        60,
        SessionStatus::Failed,
    );

    let data = tempdir().unwrap();
    let cards = list_games(&conn, data.path()).unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].total_sec, 3600);
    assert_eq!(cards[0].session_count, 1);
    assert_eq!(cards[0].status, "installed");
    assert!(!cards[0].added_at.is_empty());
}

#[test]
fn get_game_returns_last_ten_sessions_newest_first() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    let now = Utc::now();
    for index in 0..12 {
        add_session(
            &conn,
            &format!("s{index}"),
            now - Duration::hours(index),
            index + 1,
            SessionStatus::Ended,
        );
    }

    let data = tempdir().unwrap();
    let page = get_game_page(&conn, "g1", data.path()).unwrap();
    assert_eq!(page.sessions.len(), 10);
    assert_eq!(page.sessions[0].id, "s0");
    assert_eq!(page.sessions[9].id, "s9");
    assert!(!page.needs_choice);
}

#[test]
fn update_marks_manual_fields_and_rejects_empty_title() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    let data = tempdir().unwrap();
    let patch = UpdateGameDto {
        title: Some("Manual Name".into()),
        description: Some("description".into()),
        notes: None,
        tags: Some(vec!["RPG".into()]),
        args: None,
        working_dir: None,
        hidden: None,
    };
    let page = update_game(&conn, "g1", &patch, Utc::now(), data.path()).unwrap();
    assert_eq!(page.game.title, "Manual Name");
    assert_eq!(page.game.description, "description");
    assert!(page.game.manual_fields.contains(&"title".into()));
    assert!(page.game.manual_fields.contains(&"description".into()));
    assert!(page.game.manual_fields.contains(&"tags".into()));

    let error = update_game(
        &conn,
        "g1",
        &UpdateGameDto {
            title: Some("   ".into()),
            ..Default::default()
        },
        Utc::now(),
        data.path(),
    )
    .unwrap_err();
    assert_eq!(error.code, "invalid_title");
}

#[test]
fn hide_and_unhide_game_keeps_the_record() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    let data = tempdir().unwrap();

    let hidden = update_game(
        &conn,
        "g1",
        &UpdateGameDto {
            hidden: Some(true),
            ..Default::default()
        },
        Utc::now(),
        data.path(),
    )
    .unwrap();
    assert!(hidden.game.hidden);

    let cards = list_games(&conn, data.path()).unwrap();
    let card = cards.iter().find(|card| card.id == "g1").unwrap();
    assert!(card.hidden);

    // A regular edit must not reset the visibility flag.
    let edited = update_game(
        &conn,
        "g1",
        &UpdateGameDto {
            notes: Some("still hidden".into()),
            ..Default::default()
        },
        Utc::now(),
        data.path(),
    )
    .unwrap();
    assert!(edited.game.hidden);
    assert_eq!(edited.game.notes, "still hidden");

    let visible = update_game(
        &conn,
        "g1",
        &UpdateGameDto {
            hidden: Some(false),
            ..Default::default()
        },
        Utc::now(),
        data.path(),
    )
    .unwrap();
    assert!(!visible.game.hidden);
}

#[test]
fn update_args_and_cwd_marks_manual() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    let data = tempdir().unwrap();
    let cwd = tempdir().unwrap();

    let patch = UpdateGameDto {
        args: Some("--windowed".into()),
        working_dir: Some(cwd.path().to_string_lossy().to_string()),
        ..Default::default()
    };
    let page = update_game(&conn, "g1", &patch, Utc::now(), data.path()).unwrap();
    let installation = page.installation.unwrap();
    assert_eq!(installation.args, "--windowed");
    assert_eq!(
        installation.working_dir,
        cwd.path().to_string_lossy().to_string()
    );
    assert!(installation.manual_fields.contains(&"args".into()));
    assert!(installation.manual_fields.contains(&"working_dir".into()));

    let error = update_game(
        &conn,
        "g1",
        &UpdateGameDto {
            working_dir: Some("Z:\\does-not-exist".into()),
            ..Default::default()
        },
        Utc::now(),
        data.path(),
    )
    .unwrap_err();
    assert_eq!(error.code, "invalid_working_dir");
}

#[test]
fn choose_exe_rejects_a_path_outside_candidates() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    let tmp = tempdir().unwrap();
    let first = write_exe(tmp.path(), "Ashen Vale.exe");
    let second = write_exe(tmp.path(), "AshenVale.exe");
    let third = write_exe(tmp.path(), "Other.exe");

    let mut inst = installation();
    inst.status = InstallationStatus::NeedsChoice;
    inst.launch_candidates = vec![
        antropic_core::models::LaunchCandidate {
            path: first.clone(),
            score: 100,
            product_name: None,
            size: 8,
        },
        antropic_core::models::LaunchCandidate {
            path: second.clone(),
            score: 100,
            product_name: None,
            size: 8,
        },
    ];
    db::update_installation(&conn, &inst).unwrap();

    let error = choose_exe(&mut conn, "g1", &third, Utc::now(), tmp.path()).unwrap_err();
    assert_eq!(error.code, "invalid_candidate");

    let page = choose_exe(&mut conn, "g1", &second, Utc::now(), tmp.path()).unwrap();
    assert_eq!(page.installation.unwrap().status, "installed");
}

#[test]
fn relink_missing_game_keeps_game_id_and_stats() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    add_session(
        &conn,
        "s1",
        Utc::now() - Duration::hours(1),
        1800,
        SessionStatus::Ended,
    );
    let mut inst = installation();
    inst.status = InstallationStatus::Missing;
    db::update_installation(&conn, &inst).unwrap();

    let tmp = tempdir().unwrap();
    let exe = write_exe(tmp.path(), "AshenVale.exe");
    let data = tempdir().unwrap();
    let page = relink_game(&mut conn, "g1", &exe, Utc::now(), data.path()).unwrap();

    assert_eq!(page.game.id, "g1");
    assert_eq!(page.installation.unwrap().status, "installed");
    assert_eq!(page.stats.total_sec, 1800);
}

#[test]
fn delete_game_removes_sessions() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    add_session(
        &conn,
        "s1",
        Utc::now() - Duration::hours(1),
        60,
        SessionStatus::Ended,
    );

    delete_game(&conn, "g1").unwrap();
    assert!(db::get_game(&conn, "g1").unwrap().is_none());
    let sessions: i64 = conn
        .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(sessions, 0);
}

#[test]
fn set_cover_imports_and_marks_manual() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    seed(&conn);
    let tmp = tempdir().unwrap();
    let src = tmp.path().join("cover.png");
    let image = image::RgbImage::from_pixel(100, 100, image::Rgb([200, 40, 40]));
    image.save(&src).unwrap();

    let page = set_game_cover(&conn, "g1", &src, tmp.path(), Utc::now()).unwrap();
    let cover = page.game.cover_file.unwrap();
    assert!(Path::new(&cover).exists());
    assert!(page.game.manual_fields.contains(&"cover".into()));
    assert_eq!(page.game.cover_source.as_deref(), Some("manual"));
}
