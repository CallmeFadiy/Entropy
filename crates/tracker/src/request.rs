use antropic_core::launch::LaunchRequest;
use std::path::Path;

use crate::TrackerError;

pub fn read_request(path: &Path) -> Result<LaunchRequest, TrackerError> {
    let bytes = std::fs::read(path)?;
    let request: LaunchRequest = serde_json::from_slice(&bytes)?;
    let _ = std::fs::remove_file(path);
    Ok(request)
}
