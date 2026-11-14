use antropic_core::instance::ui_running;
use std::path::Path;
use std::process::Command;

use crate::TrackerError;

pub fn maybe_spawn(ui_exe: &Path, game_id: &str, failed: bool) -> Result<(), TrackerError> {
    if ui_exe.as_os_str().is_empty() || ui_running() {
        return Ok(());
    }

    let mut command = Command::new(ui_exe);
    command.arg("--game-id").arg(game_id);
    if failed {
        command.arg("--error=launch");
    }
    command.spawn()?;
    Ok(())
}
