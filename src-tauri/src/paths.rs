use std::path::{Path, PathBuf};

pub struct DataDir {
    pub path: PathBuf,
    pub migrated_from: Option<PathBuf>,
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Entropy")
}

pub fn legacy_data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("AntropicLauncher")
}

pub fn ensure_data_dir() -> std::io::Result<DataDir> {
    let new = data_dir();
    let old = legacy_data_dir();
    let mut migrated_from = None;

    if !new.exists() && old.exists() {
        match migrate_dir(&old, &new) {
            Ok(true) => migrated_from = Some(old),
            Ok(false) => {}
            Err(err) => {
                eprintln!("entropy: could not migrate data directory: {err}");
                return Ok(DataDir {
                    path: old,
                    migrated_from: None,
                });
            }
        }
    }

    std::fs::create_dir_all(&new)?;
    Ok(DataDir {
        path: new,
        migrated_from,
    })
}

pub(crate) fn migrate_dir(old: &Path, new: &Path) -> std::io::Result<bool> {
    if new.exists() || !old.exists() {
        return Ok(false);
    }
    if let Some(parent) = new.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::rename(old, new)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn migrates_old_directory_once() {
        let tmp = tempdir().unwrap();
        let old = tmp.path().join("AntropicLauncher");
        let new = tmp.path().join("Entropy");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("library.db"), b"db").unwrap();

        assert!(migrate_dir(&old, &new).unwrap());
        assert!(new.join("library.db").exists());
        assert!(!old.exists());
        assert!(!migrate_dir(&old, &new).unwrap());
    }

    #[test]
    fn leaves_both_directories_when_new_exists() {
        let tmp = tempdir().unwrap();
        let old = tmp.path().join("AntropicLauncher");
        let new = tmp.path().join("Entropy");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("old.txt"), b"old").unwrap();
        std::fs::write(new.join("new.txt"), b"new").unwrap();

        assert!(!migrate_dir(&old, &new).unwrap());
        assert!(old.join("old.txt").exists());
        assert!(new.join("new.txt").exists());
    }
}
