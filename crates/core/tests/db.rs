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
        hidden: false,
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
    assert_eq!(version, 3);
    let view: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='view' AND name='game_stats'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(view, 1);
    let collections: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='collections'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(collections, 1);
}

#[test]
fn migrates_v1_database_and_adds_hidden_column() {
    let mut conn = open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE games (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            sort_title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            cover_path TEXT,
            backdrop_path TEXT,
            accent TEXT,
            developer TEXT,
            release_year INTEGER,
            tags TEXT NOT NULL DEFAULT '[]',
            favorite INTEGER NOT NULL DEFAULT 0,
            manual_fields TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        PRAGMA user_version = 1;",
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 3);
    let hidden_columns: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('games') WHERE name = 'hidden'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(hidden_columns, 1);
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

#[test]
fn rewrites_cover_paths_after_data_dir_migration() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    let mut game = test_game("g1");
    game.cover_path = Some(r"C:\Old\covers\g1\cover.webp".into());
    game.backdrop_path = Some(r"C:\Old\covers\g1\backdrop.webp".into());
    insert_game(&conn, &game).unwrap();

    let changed = rewrite_cover_prefix(
        &conn,
        std::path::Path::new(r"C:\Old"),
        std::path::Path::new(r"C:\New"),
    )
    .unwrap();
    assert_eq!(changed, 1);
    let updated = get_game(&conn, "g1").unwrap().unwrap();
    assert_eq!(
        updated.cover_path.as_deref(),
        Some(r"C:\New\covers\g1\cover.webp")
    );
    assert_eq!(
        updated.backdrop_path.as_deref(),
        Some(r"C:\New\covers\g1\backdrop.webp")
    );
}

fn test_collection(id: &str, name: &str, sort_order: i64) -> Collection {
    let now = Utc::now();
    Collection {
        id: id.to_string(),
        name: name.to_string(),
        sort_order,
        created_at: now,
        updated_at: now,
    }
}

#[test]
fn collections_crud_and_membership() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    insert_game(&conn, &test_game("g1")).unwrap();
    insert_game(&conn, &test_game("g2")).unwrap();

    insert_collection(&conn, &test_collection("c2", "На вечер", 2)).unwrap();
    insert_collection(&conn, &test_collection("c1", "Кооператив", 1)).unwrap();
    let listed = list_collections(&conn).unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        vec!["c1", "c2"]
    );

    set_game_collections(
        &mut conn,
        "g1",
        &["c1".to_string(), "c2".to_string()],
        Utc::now(),
    )
    .unwrap();
    set_game_collections(&mut conn, "g1", &["c2".to_string()], Utc::now()).unwrap();
    assert_eq!(collection_ids_for_game(&conn, "g1").unwrap(), vec!["c2"]);
    assert_eq!(
        collections_for_game(&conn, "g1")
            .unwrap()
            .into_iter()
            .map(|item| item.name)
            .collect::<Vec<_>>(),
        vec!["На вечер"]
    );

    let counts: std::collections::HashMap<_, _> =
        collection_counts(&conn).unwrap().into_iter().collect();
    assert_eq!(counts.get("c1"), Some(&0));
    assert_eq!(counts.get("c2"), Some(&1));

    let mut updated = test_collection("c2", "На вечер вдвоём", 2);
    updated.updated_at = Utc::now();
    update_collection(&conn, &updated).unwrap();
    assert_eq!(list_collections(&conn).unwrap()[1].name, "На вечер вдвоём");

    assert!(delete_collection(&conn, "c2").unwrap());
    assert!(collection_ids_for_game(&conn, "g1").unwrap().is_empty());
    assert!(!delete_collection(&conn, "missing").unwrap());
}

#[test]
fn deleting_a_game_removes_its_membership() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    insert_game(&conn, &test_game("g1")).unwrap();
    insert_collection(&conn, &test_collection("c1", "Кооператив", 1)).unwrap();
    set_game_collections(&mut conn, "g1", &["c1".to_string()], Utc::now()).unwrap();

    conn.execute("DELETE FROM games WHERE id = 'g1'", [])
        .unwrap();
    let counts: std::collections::HashMap<_, _> =
        collection_counts(&conn).unwrap().into_iter().collect();
    assert_eq!(counts.get("c1"), Some(&0));
}

#[test]
fn migrates_v2_database_to_collections() {
    let mut conn = open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE games (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            sort_title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            cover_path TEXT,
            backdrop_path TEXT,
            accent TEXT,
            developer TEXT,
            release_year INTEGER,
            tags TEXT NOT NULL DEFAULT '[]',
            favorite INTEGER NOT NULL DEFAULT 0,
            hidden INTEGER NOT NULL DEFAULT 0,
            manual_fields TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        PRAGMA user_version = 2;",
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 3);
    assert!(list_collections(&conn).unwrap().is_empty());
}
