use antropic_core::instance::ui_running;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::TrackerError;

pub fn maybe_spawn(
    ui_exe: &Path,
    game_id: &str,
    failed: bool,
    return_ui: bool,
) -> Result<(), TrackerError> {
    if !return_ui && !failed {
        return Ok(());
    }
    if ui_exe.as_os_str().is_empty() {
        return Ok(());
    }

    // The closing UI can hold the mutex for a few hundred milliseconds after
    // `launch_game` acknowledges the running session.
    for _ in 0..20 {
        if !ui_running() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if ui_running() {
        return Ok(());
    }

    let mut command = Command::new(ui_exe);
    command.arg("--game-id").arg(game_id);
    if failed {
        command.arg("--error=launch");
    }
    if let Err(err) = command.spawn() {
        tracing::error!(error = %err, "could not restart the launcher UI");
        return Err(err.into());
    }
    Ok(())
}
