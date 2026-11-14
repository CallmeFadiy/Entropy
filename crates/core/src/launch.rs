use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LaunchRequest {
    pub db: PathBuf,
    pub session_id: String,
    pub game_id: String,
    pub installation_id: String,
    pub exe: PathBuf,
    pub cwd: PathBuf,
    pub args: String,
    pub return_ui: bool,
    pub ui_exe: PathBuf,
}
