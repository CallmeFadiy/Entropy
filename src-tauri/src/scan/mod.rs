pub mod discover;
pub mod metadata;
pub mod rank;

pub use discover::{discover, DiscoveredExe, FolderCandidate};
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
}
