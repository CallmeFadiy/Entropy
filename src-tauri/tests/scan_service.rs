use antropic_core::db;
use antropic_core::models::InstallationStatus;
use antropic_launcher_lib::scan::service::{run_scan, ScanProgress};
use antropic_launcher_lib::scan::ScanError;
use chrono::Utc;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use tempfile::tempdir;

fn copy_test_exe(dest: &Path) {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).unwrap();
        fs::write(parent.join("UnityPlayer.dll"), b"").unwrap();
    }
    fs::copy(std::env::current_exe().unwrap(), dest).unwrap();
}

#[test]
fn scans_library_and_reports_progress() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    let ashen = root.join("Ashen Vale");
    let neon = root.join("Neon Drift");
    copy_test_exe(&ashen.join("AshenVale.exe"));
    copy_test_exe(&neon.join("NeonDrift.exe"));

    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let cancel = AtomicBool::new(false);
    let mut progress = Vec::<ScanProgress>::new();

    let summary = run_scan(
        &mut conn,
        &root,
        tmp.path(),
        &cancel,
        |event| progress.push(event),
        Utc::now(),
    )
    .unwrap();

    assert_eq!(summary.added, 2);
    assert!(!progress.is_empty());
    let games: i64 = conn
        .query_row("SELECT COUNT(*) FROM games", [], |row| row.get(0))
        .unwrap();
    assert_eq!(games, 2);
}

#[test]
fn cancelled_scan_does_not_mark_missing() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    let ashen = root.join("Ashen Vale");
    copy_test_exe(&ashen.join("AshenVale.exe"));

    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let cancel = AtomicBool::new(false);
    run_scan(&mut conn, &root, tmp.path(), &cancel, |_| {}, Utc::now()).unwrap();
    let id: String = conn
        .query_row("SELECT id FROM games", [], |row| row.get(0))
        .unwrap();

    fs::remove_dir_all(&ashen).unwrap();
    cancel.store(true, Ordering::SeqCst);
    run_scan(&mut conn, &root, tmp.path(), &cancel, |_| {}, Utc::now()).unwrap();

    let installation = db::installation_for_game(&conn, &id).unwrap().unwrap();
    assert_eq!(installation.status, InstallationStatus::Installed);
}

#[test]
fn unavailable_root_returns_error_without_changes() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    let ashen = root.join("Ashen Vale");
    copy_test_exe(&ashen.join("AshenVale.exe"));

    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let cancel = AtomicBool::new(false);
    run_scan(&mut conn, &root, tmp.path(), &cancel, |_| {}, Utc::now()).unwrap();
    let id: String = conn
        .query_row("SELECT id FROM games", [], |row| row.get(0))
        .unwrap();

    fs::remove_dir_all(&root).unwrap();
    let result = run_scan(&mut conn, &root, tmp.path(), &cancel, |_| {}, Utc::now());
    assert!(matches!(result, Err(ScanError::RootUnavailable(_))));

    let installation = db::installation_for_game(&conn, &id).unwrap().unwrap();
    assert_eq!(installation.status, InstallationStatus::Installed);
}

#[test]
fn empty_root_is_not_an_error() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("Games");
    fs::create_dir_all(&root).unwrap();
    let mut conn = db::open_in_memory().unwrap();
    db::migrate(&mut conn).unwrap();
    let cancel = AtomicBool::new(false);
    let summary = run_scan(&mut conn, &root, tmp.path(), &cancel, |_| {}, Utc::now()).unwrap();
    assert_eq!(summary.added, 0);
    let sessions: i64 = conn
        .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(sessions, 0);
}
