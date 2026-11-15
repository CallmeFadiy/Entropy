use std::path::{Path, PathBuf};

use icoextract_rs::thumbnail::{generate_thumbnail, ThumbnailOptions};

pub fn extract_icon(exe: &Path, out_dir: &Path) -> Option<PathBuf> {
    if !exe.is_file() {
        return None;
    }
    if std::fs::create_dir_all(out_dir).is_err() {
        return None;
    }
    let output = out_dir.join("exe-icon.png");
    if generate_thumbnail(exe, &output, ThumbnailOptions::new(256, true)).is_err() {
        let _ = std::fs::remove_file(&output);
        return None;
    }
    match image::image_dimensions(&output) {
        Ok((width, height)) if width >= 16 && height >= 16 => Some(output),
        _ => {
            let _ = std::fs::remove_file(&output);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn notepad() -> PathBuf {
        std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
            .join("System32")
            .join("notepad.exe")
    }

    #[test]
    fn extracts_a_png_icon_from_notepad() {
        let tmp = tempdir().unwrap();
        let icon = extract_icon(&notepad(), tmp.path()).unwrap();
        let (width, height) = image::image_dimensions(&icon).unwrap();
        assert_eq!((width, height), (256, 256));
    }

    #[test]
    fn ignores_a_non_executable() {
        let tmp = tempdir().unwrap();
        let text = tmp.path().join("readme.txt");
        std::fs::write(&text, b"not a pe").unwrap();
        assert!(extract_icon(&text, tmp.path()).is_none());
    }
}
