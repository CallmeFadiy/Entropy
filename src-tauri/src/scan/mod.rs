pub mod apply;
pub mod classify;
pub mod discover;
pub mod metadata;
pub mod rank;
pub mod service;

pub use apply::{apply_exe_choice, apply_scan, path_key, ScanSummary, ScannedGame};
pub use classify::{classify, FolderSignals, Verdict};
pub use discover::{discover, discover_collect, DiscoveredExe, Discovery, FolderCandidate};
pub use metadata::{clean_title, default_working_dir, is_pe_file, read_pe, PeInfo};
pub use rank::{rank, Ranked};

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("root unavailable: {0}")]
    RootUnavailable(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("parse: {0}")]
    Parse(String),
    #[error("db: {0}")]
    Db(#[from] antropic_core::db::DbError),
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}
