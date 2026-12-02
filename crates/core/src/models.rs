use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub sort_title: String,
    pub description: String,
    pub notes: String,
    pub cover_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub accent: Option<String>,
    pub developer: Option<String>,
    pub release_year: Option<i32>,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub hidden: bool,
    pub manual_fields: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum InstallationStatus {
    Installed,
    Missing,
    NeedsChoice,
}

impl InstallationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::Missing => "missing",
            Self::NeedsChoice => "needs_choice",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "installed" => Some(Self::Installed),
            "missing" => Some(Self::Missing),
            "needs_choice" => Some(Self::NeedsChoice),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LaunchCandidate {
    pub path: PathBuf,
    pub score: i32,
    pub product_name: Option<String>,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    pub id: String,
    pub game_id: String,
    pub root_path: PathBuf,
    pub exe_path: PathBuf,
    pub working_dir: PathBuf,
    pub args: String,
    pub status: InstallationStatus,
    pub launch_candidates: Vec<LaunchCandidate>,
    pub manual_install_fields: Vec<String>,
    pub fingerprint_strong: String,
    pub fingerprint_weak: String,
    pub exe_size: Option<u64>,
    pub install_size_bytes: Option<u64>,
    pub size_checked_at: Option<DateTime<Utc>>,
    pub version: Option<String>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub added_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SessionStatus {
    Starting,
    Running,
    Ended,
    Crashed,
    Interrupted,
    Failed,
}

impl SessionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Ended => "ended",
            Self::Crashed => "crashed",
            Self::Interrupted => "interrupted",
            Self::Failed => "failed",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "starting" => Some(Self::Starting),
            "running" => Some(Self::Running),
            "ended" => Some(Self::Ended),
            "crashed" => Some(Self::Crashed),
            "interrupted" => Some(Self::Interrupted),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    pub fn counts_playtime(self) -> bool {
        matches!(self, Self::Ended | Self::Crashed | Self::Interrupted)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub game_id: String,
    pub installation_id: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub last_heartbeat: DateTime<Utc>,
    pub duration_sec: i64,
    pub exit_code: Option<i32>,
    pub status: SessionStatus,
    pub error: Option<String>,
    pub tracker_pid: Option<u32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub sort_order: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameStats {
    pub game_id: String,
    pub total_sec: i64,
    pub session_count: i64,
    pub last_played: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameWithStats {
    pub game: Game,
    pub installation: Option<Installation>,
    pub stats: GameStats,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReconcileReport {
    pub failed_starting: u32,
    pub interrupted_running: u32,
    pub untouched_running: u32,
}
