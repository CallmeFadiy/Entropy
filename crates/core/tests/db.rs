use antropic_core::db::*;
use antropic_core::models::*;
use chrono::{Duration, Timelike, Utc};

fn test_game(id: &str) -> Game {
    let now = Utc::now();
    Game {
        id: id.to_string(),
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
        manual_fields: Vec::new(),
        created_at: now,
        updated_at: now,
    }
}

fn test_session(
    id: &str,
    game_id: &str,
    started_at: chrono::DateTime<Utc>,
    heartbeat: chrono::DateTime<Utc>,
    duration_sec: i64,
    status: SessionStatus,
) -> Session {
    Session {
        id: id.to_string(),
        game_id: game_id.to_string(),
        installation_id: None,
        started_at,
        ended_at: None,
        last_heartbeat: heartbeat,
        duration_sec,
        exit_code: None,
        status,
        error: None,
        tracker_pid: None,
        created_at: started_at,
    }
}

#[test]
fn migrate_creates_schema_and_view() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, 1);
    let view: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='view' AND name='game_stats'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(view, 1);
}

#[test]
fn stats_count_only_finished_sessions() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    insert_game(&conn, &test_game("g1")).unwrap();

    let now = Utc::now();
    insert_session(
        &conn,
        &test_session(
            "s1",
            "g1",
            now - Duration::hours(2),
            now - Duration::hours(1),
            3600,
            SessionStatus::Ended,
        ),
    )
    .unwrap();
    insert_session(
        &conn,
        &test_session(
            "s2",
            "g1",
            now - Duration::minutes(5),
            now - Duration::minutes(4),
            60,
            SessionStatus::Failed,
        ),
    )
    .unwrap();

    let stats = stats_for_game(&conn, "g1").unwrap();
    assert_eq!(stats.total_sec, 3600);
    assert_eq!(stats.session_count, 1);
    assert!(stats.last_played.is_some());
}

#[test]
fn reconcile_closes_stale_sessions() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    insert_game(&conn, &test_game("g1")).unwrap();

    let now = Utc::now().with_nanosecond(0).unwrap();
    let starting = test_session(
        "s1",
        "g1",
        now - Duration::minutes(3),
        now - Duration::minutes(3),
        0,
        SessionStatus::Starting,
    );
    insert_session(&conn, &starting).unwrap();

    let stale = test_session(
        "s2",
        "g1",
        now - Duration::minutes(20),
        now - Duration::minutes(10),
        600,
        SessionStatus::Running,
    );
    insert_session(&conn, &stale).unwrap();

    let fresh = test_session(
        "s3",
        "g1",
        now - Duration::minutes(20),
        now - Duration::minutes(1),
        1140,
        SessionStatus::Running,
    );
    insert_session(&conn, &fresh).unwrap();

    let report = reconcile_sessions(&conn, now).unwrap();
    assert_eq!(report.failed_starting, 1);
    assert_eq!(report.interrupted_running, 1);
    assert_eq!(report.untouched_running, 1);

    let failed = get_session(&conn, "s1").unwrap().unwrap();
    assert_eq!(failed.status, SessionStatus::Failed);

    let interrupted = get_session(&conn, "s2").unwrap().unwrap();
    assert_eq!(interrupted.status, SessionStatus::Interrupted);
    assert_eq!(interrupted.duration_sec, 600);
    assert_eq!(interrupted.ended_at.unwrap(), now - Duration::minutes(10));

    let untouched = get_session(&conn, "s3").unwrap().unwrap();
    assert_eq!(untouched.status, SessionStatus::Running);
}
