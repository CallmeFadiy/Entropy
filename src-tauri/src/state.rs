use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use antropic_core::instance::UiMutex;
use rusqlite::Connection;

use crate::launch::InitialRoute;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub db_path: std::path::PathBuf,
    pub data_dir: std::path::PathBuf,
    pub started_at: std::time::Instant,
    pub initial_route: InitialRoute,
    pub scan_cancel: Arc<AtomicBool>,
    pub scan_running: Arc<AtomicBool>,
    pub covers_cancel: Arc<AtomicBool>,
    pub covers_running: Arc<AtomicBool>,
    pub _ui_mutex: UiMutex,
}
