use std::path::{Path, PathBuf};

use walkdir::WalkDir;

const EXPLICIT_NAMES: [&str; 6] = ["cover", "folder", "poster", "boxart", "grid", "art"];
const ART_DIRS: [&str; 6] = [
    "artwork",
    "art",
    "covers",
    "images",
    "screenshots",
    "wallpapers",
];
const EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

pub fn find_explicit_cover(game_dir: &Path) -> Option<PathBuf> {
    if let Some(root) = crate::images::find_local_cover(game_dir) {
        return Some(root);
    }

    let mut best: Option<(usize, u64, PathBuf)> = None;
    for dir in ["artwork", "art", "covers", "images"] {
        consider_dir(&game_dir.join(dir), &mut best);
    }

    best.map(|(_, _, path)| path)
}

pub fn find_artwork(game_dir: &Path) -> Option<PathBuf> {
    let folder_key = normalize(
        game_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default(),
    );
    let mut best: Option<((bool, bool, u64, bool), PathBuf)> = None;

    for entry in WalkDir::new(game_dir)
        .max_depth(3)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() || !has_image_extension(entry.path()) {
            continue;
        }
        let relative = match entry.path().strip_prefix(game_dir) {
            Ok(relative) => relative,
            Err(_) => continue,
        };
        let in_art_dir = relative.components().any(|component| {
            component
                .as_os_str()
                .to_str()
                .map(|name| ART_DIRS.contains(&name.to_lowercase().as_str()))
                .unwrap_or(false)
        });
        if !in_art_dir {
            continue;
        }
        let stem = entry
            .path()
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        let stem_lower = stem.to_lowercase();
        if EXPLICIT_NAMES.iter().any(|name| stem_lower == *name)
            || ["icon", "logo", "banner"]
                .iter()
                .any(|name| stem_lower.contains(name))
        {
            continue;
        }
        let Some((width, height)) = image::image_dimensions(entry.path()).ok() else {
            continue;
        };
        if width < 600 || height < 600 {
            continue;
        }
        let ratio = height as f32 / width as f32;
        let portrait = (1.15..=1.7).contains(&ratio);
        let square = (0.9..=1.1).contains(&ratio);
        let name_match = !folder_key.is_empty()
            && (normalize(stem).contains(&folder_key) || folder_key.contains(&normalize(stem)));
        let score = (
            portrait,
            square,
            u64::from(width) * u64::from(height),
            name_match,
        );
        if best.as_ref().map(|(best, _)| score > *best).unwrap_or(true) {
            best = Some((score, entry.path().to_path_buf()));
        }
    }

    best.map(|(_, path)| path)
}

fn consider_dir(dir: &Path, best: &mut Option<(usize, u64, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || !has_image_extension(&path) {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_lowercase();
        let Some(priority) = EXPLICIT_NAMES.iter().position(|name| *name == stem) else {
            continue;
        };
        let Ok((width, height)) = image::image_dimensions(&path) else {
            continue;
        };
        if width < 600 || height < 600 {
            continue;
        }
        let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        let replace = match best {
            None => true,
            Some((best_priority, best_size, _)) => {
                priority < *best_priority || (priority == *best_priority && size > *best_size)
            }
        };
        if replace {
            *best = Some((priority, size, path));
        }
    }
}

fn has_image_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|value| EXTENSIONS.contains(&value.to_lowercase().as_str()))
        .unwrap_or(false)
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};
    use tempfile::tempdir;

    fn png(path: &Path, width: u32, height: u32) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        RgbImage::from_pixel(width, height, Rgb([120, 40, 80]))
            .save(path)
            .unwrap();
    }

    #[test]
    fn prefers_root_cover_over_folder() {
        let tmp = tempdir().unwrap();
        png(&tmp.path().join("cover.png"), 800, 1000);
        png(&tmp.path().join("folder.jpg"), 900, 1200);
        let found = find_explicit_cover(tmp.path()).unwrap();
        assert_eq!(found.file_name().unwrap(), "cover.png");
    }

    #[test]
    fn finds_an_explicit_cover_in_artwork() {
        let tmp = tempdir().unwrap();
        png(&tmp.path().join("artwork/cover.png"), 800, 1000);
        let found = find_explicit_cover(tmp.path()).unwrap();
        assert_eq!(found, tmp.path().join("artwork/cover.png"));
    }

    #[test]
    fn screenshots_are_generic_art_not_explicit_covers() {
        let tmp = tempdir().unwrap();
        png(&tmp.path().join("screenshots/shot.png"), 800, 1000);
        assert!(find_explicit_cover(tmp.path()).is_none());
        assert_eq!(
            find_artwork(tmp.path()).unwrap(),
            tmp.path().join("screenshots/shot.png")
        );
    }

    #[test]
    fn ignores_small_artwork() {
        let tmp = tempdir().unwrap();
        png(&tmp.path().join("artwork/small.png"), 400, 400);
        assert!(find_explicit_cover(tmp.path()).is_none());
        assert!(find_artwork(tmp.path()).is_none());
    }
}
