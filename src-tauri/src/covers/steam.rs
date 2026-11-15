use std::path::{Path, PathBuf};

use super::http::{HttpClient, HttpError, MAX_IMAGE_BYTES};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamLibraries {
    pub root: PathBuf,
    pub libraries: Vec<PathBuf>,
}

pub fn discover() -> Option<SteamLibraries> {
    let root = steam_root()?;
    if !root.is_dir() {
        return None;
    }
    let libraries = library_paths(&root);
    Some(SteamLibraries { root, libraries })
}

pub fn parse_appid_txt(text: &str) -> Option<u32> {
    let token = text.split_whitespace().next()?;
    let value: u32 = token.parse().ok()?;
    (value > 0).then_some(value)
}

pub fn appid_from_txt(game_dir: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(game_dir.join("steam_appid.txt")).ok()?;
    parse_appid_txt(&text)
}

pub fn appid_from_manifests(libs: &SteamLibraries, folder_name: &str) -> Option<u32> {
    let target = normalize_name(folder_name);
    let mut by_name: Option<u32> = None;

    for library in &libs.libraries {
        let steamapps = library.join("steamapps");
        let Ok(entries) = std::fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            let Some(appid) = quoted_value(&text, "appid").and_then(|value| value.parse().ok())
            else {
                continue;
            };
            let install_dir = quoted_value(&text, "installdir")
                .map(|value| normalize_name(&value))
                .unwrap_or_default();
            if install_dir == target {
                return Some(appid);
            }
            let game_name = quoted_value(&text, "name")
                .map(|value| normalize_name(&value))
                .unwrap_or_default();
            if by_name.is_none() && game_name == target {
                by_name = Some(appid);
            }
        }
    }

    by_name
}

pub fn custom_cover(libs: &SteamLibraries, appid: u32) -> Option<PathBuf> {
    let userdata = libs.root.join("userdata");
    let entries = std::fs::read_dir(userdata).ok()?;
    let mut portraits: Vec<(u64, PathBuf)> = Vec::new();
    let mut landscapes: Vec<(u64, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let grid = entry.path().join("config").join("grid");
        for (name, portrait) in [
            (format!("{appid}p.png"), true),
            (format!("{appid}.png"), false),
        ] {
            let path = grid.join(name);
            let Ok(metadata) = std::fs::metadata(&path) else {
                continue;
            };
            if !metadata.is_file() || metadata.len() < 1024 {
                continue;
            }
            if portrait {
                portraits.push((metadata.len(), path));
            } else {
                landscapes.push((metadata.len(), path));
            }
        }
    }
    portraits
        .into_iter()
        .max_by_key(|(size, _)| *size)
        .or_else(|| landscapes.into_iter().max_by_key(|(size, _)| *size))
        .map(|(_, path)| path)
}

pub fn cached_cover(libs: &SteamLibraries, appid: u32) -> Option<PathBuf> {
    let dir = libs
        .root
        .join("appcache")
        .join("librarycache")
        .join(appid.to_string());
    for name in ["library_600x900.jpg", "library_hero.jpg", "header.jpg"] {
        let path = dir.join(name);
        if let Ok(metadata) = std::fs::metadata(&path) {
            if metadata.is_file() && metadata.len() > 1024 {
                return Some(path);
            }
        }
    }
    None
}

pub fn cdn_candidates(appid: u32) -> Vec<String> {
    vec![
        format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_600x900.jpg"
        ),
        format!(
            "https://shared.cloudflare.steamstatic.com/store_item_assets/steam/apps/{appid}/library_600x900.jpg"
        ),
        format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_hero.jpg"),
        format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/header.jpg"),
    ]
}

pub fn download_portrait(http: &dyn HttpClient, appid: u32) -> Result<Vec<u8>, HttpError> {
    let mut last = HttpError::Status(404);
    for url in cdn_candidates(appid) {
        match http.get(&url, MAX_IMAGE_BYTES) {
            Ok(bytes) if image::load_from_memory(&bytes).is_ok() => return Ok(bytes),
            Ok(_) => last = HttpError::Network("response is not an image".into()),
            Err(err) => last = err,
        }
    }
    Err(last)
}

pub fn library_paths(root: &Path) -> Vec<PathBuf> {
    let mut paths = vec![root.to_path_buf()];
    if let Ok(text) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
        paths.extend(quoted_values(&text, "path").into_iter().map(PathBuf::from));
    }

    let mut seen = std::collections::HashSet::new();
    paths.retain(|path| seen.insert(normalize_path(path)));
    paths
}

fn steam_root() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey("Software\\Valve\\Steam") {
            if let Ok(path) = key.get_value::<String, _>("SteamPath") {
                let path = PathBuf::from(path);
                if path.is_dir() {
                    return Some(path);
                }
            }
        }
    }

    [r"C:\Program Files (x86)\Steam", r"C:\Program Files\Steam"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_dir())
}

pub fn quoted_value(text: &str, key: &str) -> Option<String> {
    quoted_values(text, key).into_iter().next()
}

pub fn quoted_values(text: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let mut rest = text;
    let mut values = Vec::new();
    while let Some(position) = rest.find(&needle) {
        rest = &rest[position + needle.len()..];
        let trimmed = rest.trim_start();
        let Some(trimmed) = trimmed.strip_prefix('"') else {
            continue;
        };
        let Some(end) = trimmed.find('"') else {
            break;
        };
        values.push(trimmed[..end].replace("\\\\", "\\"));
        rest = &trimmed[end + 1..];
    }
    values
}

fn normalize_name(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn parses_appid_txt() {
        assert_eq!(parse_appid_txt("248390"), Some(248390));
        assert_eq!(parse_appid_txt(" 248390 \n"), Some(248390));
        assert_eq!(parse_appid_txt("0"), None);
        assert_eq!(parse_appid_txt("abc"), None);
        assert_eq!(parse_appid_txt(""), None);
    }

    #[test]
    fn finds_all_library_paths_and_deduplicates() {
        let tmp = tempdir().unwrap();
        let root = tmp.path().join("Steam");
        fs::create_dir_all(root.join("steamapps")).unwrap();
        fs::write(
            root.join("steamapps").join("libraryfolders.vdf"),
            r#"
"libraryfolders"
{
  "0" { "path" "C:\\Steam" }
  "1" { "path" "D:\\SteamLibrary" }
  "2" { "path" "D:\\SteamLibrary" }
}
"#,
        )
        .unwrap();

        let paths = library_paths(&root);
        assert_eq!(paths.len(), 3);
        assert_eq!(paths[0], root);
        assert!(paths.contains(&PathBuf::from(r"C:\Steam")));
        assert!(paths.contains(&PathBuf::from(r"D:\SteamLibrary")));
    }

    #[test]
    fn matches_an_appmanifest_by_install_dir() {
        let tmp = tempdir().unwrap();
        let root = tmp.path().join("Steam");
        let steamapps = root.join("steamapps");
        fs::create_dir_all(&steamapps).unwrap();
        fs::write(
            steamapps.join("appmanifest_248390.acf"),
            r#"
"AppState"
{
  "appid" "248390"
  "name" "Craft The World"
  "installdir" "Craft The World"
}
"#,
        )
        .unwrap();
        let libs = SteamLibraries {
            root: root.clone(),
            libraries: vec![root],
        };
        assert_eq!(appid_from_manifests(&libs, "Craft The World"), Some(248390));
        assert_eq!(appid_from_manifests(&libs, "Unknown"), None);
    }

    #[test]
    fn finds_the_cached_portrait() {
        let tmp = tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        let cache = root.join("appcache").join("librarycache").join("248390");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("library_600x900.jpg"), vec![1_u8; 2048]).unwrap();
        let libs = SteamLibraries {
            root,
            libraries: Vec::new(),
        };
        assert!(cached_cover(&libs, 248390)
            .unwrap()
            .ends_with("library_600x900.jpg"));
    }

    #[test]
    fn prefers_custom_grid_art_over_cache() {
        let tmp = tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        let grid = root
            .join("userdata")
            .join("123")
            .join("config")
            .join("grid");
        fs::create_dir_all(&grid).unwrap();
        fs::write(grid.join("248390p.png"), vec![1_u8; 2048]).unwrap();
        let libs = SteamLibraries {
            root,
            libraries: Vec::new(),
        };
        assert!(custom_cover(&libs, 248390)
            .unwrap()
            .ends_with("248390p.png"));
    }

    #[test]
    fn prefers_a_portrait_grid_even_when_landscape_is_larger() {
        let tmp = tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        let grid = root
            .join("userdata")
            .join("123")
            .join("config")
            .join("grid");
        fs::create_dir_all(&grid).unwrap();
        fs::write(grid.join("248390p.png"), vec![1_u8; 2048]).unwrap();
        fs::write(grid.join("248390.png"), vec![2_u8; 8192]).unwrap();
        let libs = SteamLibraries {
            root,
            libraries: Vec::new(),
        };
        assert!(custom_cover(&libs, 248390)
            .unwrap()
            .ends_with("248390p.png"));
    }

    #[test]
    fn cdn_candidates_include_both_hosts() {
        let urls = cdn_candidates(248390);
        assert!(urls[0].starts_with("https://cdn.cloudflare.steamstatic.com/"));
        assert!(urls
            .iter()
            .any(|url| url.starts_with("https://shared.cloudflare.steamstatic.com/")));
    }

    #[test]
    fn reads_appid_from_a_game_folder() {
        let tmp = tempdir().unwrap();
        fs::write(tmp.path().join("steam_appid.txt"), "248390\n").unwrap();
        assert_eq!(appid_from_txt(tmp.path()), Some(248390));
    }

    #[test]
    fn downloads_the_shared_fallback_when_cdn_is_missing() {
        use super::super::http::HttpError;
        use image::{ImageFormat, Rgb, RgbImage};
        use std::io::Cursor;
        use std::sync::Mutex;

        struct FakeHttp {
            calls: Mutex<Vec<String>>,
            png: Vec<u8>,
        }
        impl HttpClient for FakeHttp {
            fn get(&self, url: &str, _max_bytes: u64) -> Result<Vec<u8>, HttpError> {
                self.calls.lock().unwrap().push(url.to_string());
                if url.contains("shared.cloudflare.steamstatic.com") {
                    Ok(self.png.clone())
                } else {
                    Err(HttpError::Status(404))
                }
            }
        }

        let mut png = Cursor::new(Vec::new());
        RgbImage::from_pixel(600, 900, Rgb([120, 30, 90]))
            .write_to(&mut png, ImageFormat::Png)
            .unwrap();
        let http = FakeHttp {
            calls: Mutex::new(Vec::new()),
            png: png.into_inner(),
        };

        let bytes = download_portrait(&http, 248390).unwrap();
        assert!(image::load_from_memory(&bytes).is_ok());
        assert_eq!(http.calls.lock().unwrap().len(), 2);
    }
}
