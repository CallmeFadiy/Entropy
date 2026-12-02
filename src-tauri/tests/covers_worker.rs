use antropic_core::db;
use antropic_core::models::{Game, Installation, InstallationStatus};
use antropic_launcher_lib::covers::meta::{write as write_meta, CoverMeta, CoverSource};
use antropic_launcher_lib::covers::worker::{load_targets, process_targets, CoverUpdated};
use antropic_launcher_lib::covers::{HttpClient, HttpError, ResolveContext};
use chrono::{Duration, Utc};
use image::{ImageFormat, Rgb, RgbImage};
use rusqlite::Connection;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use tempfile::tempdir;

fn game(id: &str, title: &str, cover_path: Option<&Path>, manual: bool) -> Game {
    let now = Utc::now();
    Game {
        id: id.into(),
        title: title.into(),
        sort_title: title.to_lowercase(),
        description: String::new(),
        notes: String::new(),
        cover_path: cover_path.map(|path| path.to_string_lossy().to_string()),
        backdrop_path: None,
        accent: None,
        developer: None,
        release_year: None,
        tags: Vec::new(),
        favorite: false,
        hidden: false,
        manual_fields: if manual {
            vec!["cover".into()]
        } else {
            Vec::new()
        },
        created_at: now,
        updated_at: now,
    }
}

fn installation(game_id: &str, root: &Path, status: InstallationStatus) -> Installation {
    Installation {
        id: format!("i-{game_id}"),
        game_id: game_id.into(),
        root_path: root.to_path_buf(),
        exe_path: root.join("game.exe"),
        working_dir: root.to_path_buf(),
        args: String::new(),
        status,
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

fn png(path: &Path, width: u32, height: u32) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    RgbImage::from_pixel(width, height, Rgb([120, 40, 80]))
        .save(path)
        .unwrap();
}

fn seed(conn: &Connection, game_dir: &Path, data_dir: &Path) -> PathBuf {
    png(&game_dir.join("cover.png"), 800, 1000);
    db::insert_game(conn, &game("g1", "Test Game", None, false)).unwrap();
    db::insert_installation(
        conn,
        &installation("g1", game_dir, InstallationStatus::Installed),
    )
    .unwrap();
    data_dir.join("covers").join("g1")
}

fn context() -> ResolveContext<'static> {
    ResolveContext {
        http: None,
        steam: None,
        sgdb: None,
        allow_network: false,
        now: Utc::now(),
    }
}

struct FakeHttp {
    png: Vec<u8>,
}

impl HttpClient for FakeHttp {
    fn get(&self, _url: &str, _max_bytes: u64) -> Result<Vec<u8>, HttpError> {
        Ok(self.png.clone())
    }
}

fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_pixel(width, height, Rgb([120, 40, 80]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

#[test]
fn loads_targets_with_manual_and_status_flags() {
    let conn = {
        let mut conn = db::open_in_memory().unwrap();
        db::migrate(&mut conn).unwrap();
        conn
    };
    let tmp = tempdir().unwrap();
    let game_dir = tmp.path().join("game");
    std::fs::create_dir_all(&game_dir).unwrap();
    db::insert_game(&conn, &game("g1", "Manual", None, true)).unwrap();
    db::insert_installation(
        &conn,
        &installation("g1", &game_dir, InstallationStatus::Installed),
    )
    .unwrap();
    db::insert_game(&conn, &game("g2", "Missing", None, false)).unwrap();
    db::insert_installation(
        &conn,
        &installation("g2", &game_dir, InstallationStatus::Missing),
    )
    .unwrap();

    let targets = load_targets(&conn, None).unwrap();
    assert_eq!(targets.len(), 2);
    assert!(
        targets
            .iter()
            .find(|target| target.game_id == "g1")
            .unwrap()
            .manual
    );
    assert!(
        !targets
            .iter()
            .find(|target| target.game_id == "g2")
            .unwrap()
            .installed
    );
}

#[test]
fn writes_a_local_cover_and_generates_metadata_for_an_empty_game() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let tmp = tempdir().unwrap();
    let game_dir = tmp.path().join("game");
    let data_dir = tmp.path().join("data");
    let cover_dir = seed(&conn, &game_dir, &data_dir);
    db::insert_game(&conn, &game("g2", "No Art", None, false)).unwrap();
    let empty_dir = tmp.path().join("empty");
    std::fs::create_dir_all(&empty_dir).unwrap();
    db::insert_installation(
        &conn,
        &installation("g2", &empty_dir, InstallationStatus::Installed),
    )
    .unwrap();

    let targets = load_targets(&conn, None).unwrap();
    let mut updates = Vec::new();
    let summary = process_targets(
        &mut conn,
        &targets,
        &data_dir,
        &context(),
        false,
        &AtomicBool::new(false),
        |event: &CoverUpdated| updates.push(event.clone()),
        |_| {},
    );

    assert_eq!(summary.updated, 1);
    let saved = db::get_game(&conn, "g1").unwrap().unwrap();
    let cover = PathBuf::from(saved.cover_path.unwrap());
    assert_eq!(image::image_dimensions(&cover).unwrap(), (600, 800));
    assert!(cover_dir.join("meta.json").exists());

    let empty = db::get_game(&conn, "g2").unwrap().unwrap();
    assert!(empty.cover_path.is_none());
    let meta =
        antropic_launcher_lib::covers::meta::read(&data_dir.join("covers").join("g2")).unwrap();
    assert_eq!(meta.source, CoverSource::Generated);
    assert_eq!(updates.len(), 2);
}

#[test]
fn skips_a_manual_cover_and_a_missing_installation() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let tmp = tempdir().unwrap();
    let manual_dir = tmp.path().join("manual");
    let missing_dir = tmp.path().join("missing");
    std::fs::create_dir_all(&manual_dir).unwrap();
    std::fs::create_dir_all(&missing_dir).unwrap();
    db::insert_game(&conn, &game("g1", "Manual", None, true)).unwrap();
    db::insert_installation(
        &conn,
        &installation("g1", &manual_dir, InstallationStatus::Installed),
    )
    .unwrap();
    db::insert_game(&conn, &game("g2", "Missing", None, false)).unwrap();
    db::insert_installation(
        &conn,
        &installation("g2", &missing_dir, InstallationStatus::Missing),
    )
    .unwrap();

    let targets = load_targets(&conn, None).unwrap();
    let summary = process_targets(
        &mut conn,
        &targets,
        tmp.path(),
        &context(),
        true,
        &AtomicBool::new(false),
        |_| {},
        |_| {},
    );
    assert_eq!(summary.updated, 0);
    assert_eq!(summary.skipped, 2);
    assert!(db::get_game(&conn, "g1")
        .unwrap()
        .unwrap()
        .cover_path
        .is_none());
}

#[test]
fn respects_freshness_and_force_refresh() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let tmp = tempdir().unwrap();
    let game_dir = tmp.path().join("game");
    let data_dir = tmp.path().join("data");
    let cover_dir = seed(&conn, &game_dir, &data_dir);
    std::fs::create_dir_all(&cover_dir).unwrap();
    png(&cover_dir.join("cover.webp"), 600, 800);
    let saved = db::get_game(&conn, "g1").unwrap().unwrap();
    let mut fresh = game(
        "g1",
        "Test Game",
        Some(&cover_dir.join("cover.webp")),
        false,
    );
    fresh.updated_at = saved.updated_at;
    db::update_game(&conn, &fresh).unwrap();
    write_meta(
        &cover_dir,
        &CoverMeta {
            schema: 1,
            source: CoverSource::SteamCdn,
            checked_at: Utc::now() - Duration::days(1),
            steam_app_id: Some(248390),
            source_path: None,
        },
    )
    .unwrap();

    let targets = load_targets(&conn, None).unwrap();
    let skipped = process_targets(
        &mut conn,
        &targets,
        &data_dir,
        &context(),
        false,
        &AtomicBool::new(false),
        |_| {},
        |_| {},
    );
    assert_eq!(skipped.skipped, 1);

    let refreshed = process_targets(
        &mut conn,
        &targets,
        &data_dir,
        &context(),
        true,
        &AtomicBool::new(false),
        |_| {},
        |_| {},
    );
    assert_eq!(refreshed.updated, 1);
}

#[test]
fn resolves_a_steam_cover_from_appid_txt() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let tmp = tempdir().unwrap();
    let game_dir = tmp.path().join("Craft The World");
    std::fs::create_dir_all(&game_dir).unwrap();
    std::fs::write(game_dir.join("steam_appid.txt"), "248390\n").unwrap();
    let data_dir = tmp.path().join("data");
    db::insert_game(&conn, &game("g1", "Craft The World", None, false)).unwrap();
    db::insert_installation(
        &conn,
        &installation("g1", &game_dir, InstallationStatus::Installed),
    )
    .unwrap();

    let http = FakeHttp {
        png: png_bytes(600, 900),
    };
    let ctx = ResolveContext {
        http: Some(&http),
        steam: None,
        sgdb: None,
        allow_network: true,
        now: Utc::now(),
    };
    let targets = load_targets(&conn, None).unwrap();
    let summary = process_targets(
        &mut conn,
        &targets,
        &data_dir,
        &ctx,
        true,
        &AtomicBool::new(false),
        |_| {},
        |_| {},
    );
    assert_eq!(summary.updated, 1);
    let saved = db::get_game(&conn, "g1").unwrap().unwrap();
    let cover = PathBuf::from(saved.cover_path.unwrap());
    assert_eq!(image::image_dimensions(&cover).unwrap(), (600, 800));
    let meta = antropic_launcher_lib::covers::meta::read(cover.parent().unwrap()).unwrap();
    assert_eq!(meta.source, CoverSource::SteamCdn);
    assert_eq!(meta.steam_app_id, Some(248390));
}

#[test]
fn clears_a_dead_cover_path_when_nothing_resolves() {
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let tmp = tempdir().unwrap();
    let game_dir = tmp.path().join("Empty");
    std::fs::create_dir_all(&game_dir).unwrap();
    let data_dir = tmp.path().join("data");
    let dead = data_dir.join("covers").join("g1").join("cover.webp");
    db::insert_game(&conn, &game("g1", "Empty", Some(&dead), false)).unwrap();
    db::insert_installation(
        &conn,
        &installation("g1", &game_dir, InstallationStatus::Installed),
    )
    .unwrap();

    let targets = load_targets(&conn, None).unwrap();
    let mut events = Vec::new();
    let summary = process_targets(
        &mut conn,
        &targets,
        &data_dir,
        &context(),
        true,
        &AtomicBool::new(false),
        |event| events.push(event.clone()),
        |_| {},
    );
    assert_eq!(summary.skipped, 1);
    assert!(db::get_game(&conn, "g1")
        .unwrap()
        .unwrap()
        .cover_path
        .is_none());
    assert_eq!(events[0].cover_file, None);
    let meta = antropic_launcher_lib::covers::meta::read(dead.parent().unwrap()).unwrap();
    assert_eq!(meta.source, CoverSource::Generated);
}
