use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};

use crate::images::{import_cover, import_hero, import_image, import_logo, CoverFiles};

use super::{
    appid_from_manifests, appid_from_txt, cached_cover, custom_cover, download_portrait,
    extract_artbook, extract_icon, find_artbook, find_artwork, find_explicit_cover, search,
    CoverSource, HttpClient, SteamGridDb, SteamLibraries,
};

pub struct ResolveInput<'a> {
    pub title: &'a str,
    pub folder_name: &'a str,
    pub game_dir: &'a Path,
    pub exe_path: Option<&'a Path>,
    pub cover_dir: &'a Path,
    pub steam_app_id: Option<u32>,
    pub manual: bool,
}

pub struct ResolveContext<'a> {
    pub http: Option<&'a dyn HttpClient>,
    pub steam: Option<&'a SteamLibraries>,
    pub sgdb: Option<&'a SteamGridDb>,
    pub allow_network: bool,
    pub now: DateTime<Utc>,
}

pub struct ResolvedCover {
    pub files: CoverFiles,
    pub source: CoverSource,
    pub source_path: Option<PathBuf>,
    pub steam_app_id: Option<u32>,
    pub hero: Option<PathBuf>,
    pub logo: Option<PathBuf>,
}

pub fn resolve(input: &ResolveInput, ctx: &ResolveContext) -> Option<ResolvedCover> {
    if input.manual {
        return None;
    }

    if let Some(source) = find_explicit_cover(input.game_dir) {
        return imported(
            input,
            &source,
            CoverSource::Local,
            Some(source.clone()),
            None,
        );
    }

    let mut appid = input
        .steam_app_id
        .or_else(|| appid_from_txt(input.game_dir));
    if appid.is_none() {
        if let Some(steam) = ctx.steam {
            appid = appid_from_manifests(steam, input.folder_name);
        }
    }

    if let Some(steam) = ctx.steam {
        if let Some(appid) = appid {
            if let Some(source) = custom_cover(steam, appid) {
                return imported(
                    input,
                    &source,
                    CoverSource::SteamCache,
                    Some(source.clone()),
                    Some(appid),
                );
            }
            if let Some(source) = cached_cover(steam, appid) {
                return imported(
                    input,
                    &source,
                    CoverSource::SteamCache,
                    Some(source.clone()),
                    Some(appid),
                );
            }
        }
    }

    if let (Some(sgdb), Some(http)) = (ctx.sgdb, ctx.http) {
        if let Some(assets) = sgdb.fetch(http, input.title, input.folder_name) {
            if let Ok(image) = image::load_from_memory(&assets.grid) {
                if let Ok(files) = import_image(image, input.cover_dir) {
                    let hero = assets
                        .hero
                        .as_deref()
                        .and_then(|bytes| image::load_from_memory(bytes).ok())
                        .and_then(|image| import_hero(image, input.cover_dir).ok());
                    let logo = assets
                        .logo
                        .as_deref()
                        .and_then(|bytes| image::load_from_memory(bytes).ok())
                        .and_then(|image| import_logo(image, input.cover_dir).ok());
                    tracing::debug!(
                        title = input.title,
                        sgdb_id = assets.game_id,
                        "using SteamGridDB artwork"
                    );
                    return Some(ResolvedCover {
                        files,
                        source: CoverSource::SteamGridDb,
                        source_path: None,
                        steam_app_id: appid,
                        hero,
                        logo,
                    });
                }
            }
            tracing::debug!(
                title = input.title,
                "SteamGridDB grid could not be imported"
            );
        }
    }

    if ctx.allow_network {
        if let Some(http) = ctx.http {
            if appid.is_none() {
                appid = search(http, input.title);
                if appid.is_none() {
                    tracing::debug!(title = input.title, "Steam Store did not match a title");
                }
            }
            if let Some(appid) = appid {
                match download_portrait(http, appid) {
                    Ok(bytes) => match image::load_from_memory(&bytes) {
                        Ok(image) => match import_image(image, input.cover_dir) {
                            Ok(files) => {
                                return Some(ResolvedCover {
                                    files,
                                    source: CoverSource::SteamCdn,
                                    source_path: None,
                                    steam_app_id: Some(appid),
                                    hero: None,
                                    logo: None,
                                });
                            }
                            Err(err) => {
                                tracing::debug!(appid, error = %err, "could not import Steam cover")
                            }
                        },
                        Err(err) => {
                            tracing::debug!(appid, error = %err, "Steam cover is not an image")
                        }
                    },
                    Err(err) => tracing::debug!(appid, error = %err, "Steam cover download failed"),
                }
            }
        }
    }

    if let Some(source) = find_artbook(input.game_dir) {
        match extract_artbook(&source) {
            Ok(image) => match import_image(image, input.cover_dir) {
                Ok(files) => {
                    return Some(ResolvedCover {
                        files,
                        source: CoverSource::Artbook,
                        source_path: Some(source),
                        steam_app_id: appid,
                        hero: None,
                        logo: None,
                    });
                }
                Err(err) => {
                    tracing::debug!(path = %source.display(), error = %err, "could not import artbook image")
                }
            },
            Err(err) => {
                tracing::debug!(path = %source.display(), error = %err, "artbook extraction failed")
            }
        }
    }

    if let Some(source) = find_artwork(input.game_dir) {
        return imported(
            input,
            &source,
            CoverSource::Local,
            Some(source.clone()),
            appid,
        );
    }

    if let Some(exe) = input.exe_path {
        if let Some(icon) = extract_icon(exe, input.cover_dir) {
            if let Ok(files) = import_cover(&icon, input.cover_dir) {
                return Some(ResolvedCover {
                    files,
                    source: CoverSource::Icon,
                    source_path: None,
                    steam_app_id: appid,
                    hero: None,
                    logo: None,
                });
            }
        } else {
            tracing::debug!(path = %exe.display(), "could not extract an exe icon");
        }
    }

    None
}

fn imported(
    input: &ResolveInput,
    source: &Path,
    kind: CoverSource,
    source_path: Option<PathBuf>,
    steam_app_id: Option<u32>,
) -> Option<ResolvedCover> {
    match import_cover(source, input.cover_dir) {
        Ok(files) => Some(ResolvedCover {
            files,
            source: kind,
            source_path,
            steam_app_id,
            hero: None,
            logo: None,
        }),
        Err(err) => {
            tracing::debug!(path = %source.display(), error = %err, "local cover could not be imported");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};
    use std::io::{Cursor, Write};
    use std::path::PathBuf;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn png(path: &Path, width: u32, height: u32) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        RgbImage::from_pixel(width, height, Rgb([120, 40, 80]))
            .save(path)
            .unwrap();
    }

    fn jpeg(path: &Path, width: u32, height: u32) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        RgbImage::from_pixel(width, height, Rgb([120, 40, 80]))
            .save(path)
            .unwrap();
    }

    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        RgbImage::from_pixel(width, height, Rgb([120, 40, 80]))
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    struct FakeHttp {
        body: Vec<u8>,
    }

    impl HttpClient for FakeHttp {
        fn get(&self, _url: &str, _max_bytes: u64) -> Result<Vec<u8>, super::super::HttpError> {
            Ok(self.body.clone())
        }
    }

    struct PanicHttp;
    impl HttpClient for PanicHttp {
        fn get(&self, _url: &str, _max_bytes: u64) -> Result<Vec<u8>, super::super::HttpError> {
            panic!("network must not be called")
        }
    }

    fn input<'a>(
        game_dir: &'a Path,
        cover_dir: &'a Path,
        exe_path: Option<&'a Path>,
        appid: Option<u32>,
    ) -> ResolveInput<'a> {
        ResolveInput {
            title: "Test Game",
            folder_name: "Test Game",
            game_dir,
            exe_path,
            cover_dir,
            steam_app_id: appid,
            manual: false,
        }
    }

    fn context<'a>(
        http: Option<&'a dyn HttpClient>,
        steam: Option<&'a SteamLibraries>,
        allow_network: bool,
    ) -> ResolveContext<'a> {
        ResolveContext {
            http,
            steam,
            sgdb: None,
            allow_network,
            now: Utc::now(),
        }
    }

    #[test]
    fn resolves_an_explicit_local_cover() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        png(&game.join("cover.png"), 800, 1000);
        let cover_dir = tmp.path().join("covers");
        let result = resolve(
            &input(&game, &cover_dir, None, None),
            &context(None, None, false),
        )
        .unwrap();
        assert_eq!(result.source, CoverSource::Local);
        assert!(result.files.cover.exists());
    }

    #[test]
    fn refuses_to_replace_a_manual_cover() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        png(&game.join("cover.png"), 800, 1000);
        let cover_dir = tmp.path().join("covers");
        let mut value = input(&game, &cover_dir, None, None);
        value.manual = true;
        assert!(resolve(&value, &context(None, None, false)).is_none());
    }

    #[test]
    fn resolves_a_steam_cache_cover() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        std::fs::create_dir_all(&game).unwrap();
        let steam_root = tmp.path().join("Steam");
        jpeg(
            &steam_root
                .join("appcache")
                .join("librarycache")
                .join("248390")
                .join("library_600x900.jpg"),
            600,
            900,
        );
        std::fs::write(game.join("steam_appid.txt"), "248390\n").unwrap();
        let steam = SteamLibraries {
            root: steam_root,
            libraries: Vec::new(),
        };
        let result = resolve(
            &input(&game, &tmp.path().join("covers"), None, None),
            &context(None, Some(&steam), false),
        )
        .unwrap();
        assert_eq!(result.source, CoverSource::SteamCache);
    }

    #[test]
    fn resolves_a_steam_cdn_cover() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        std::fs::create_dir_all(&game).unwrap();
        let http = FakeHttp {
            body: png_bytes(600, 900),
        };
        let result = resolve(
            &input(&game, &tmp.path().join("covers"), None, Some(248390)),
            &context(Some(&http), None, true),
        )
        .unwrap();
        assert_eq!(result.source, CoverSource::SteamCdn);
        assert_eq!(result.steam_app_id, Some(248390));
    }

    #[test]
    fn resolves_an_artbook_when_steam_is_unavailable() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        std::fs::create_dir_all(&game).unwrap();
        let path = game.join("Artbook.cbz");
        let file = std::fs::File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file("page.png", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(&png_bytes(800, 1000)).unwrap();
        zip.finish().unwrap();

        let result = resolve(
            &input(&game, &tmp.path().join("covers"), None, None),
            &context(None, None, false),
        )
        .unwrap();
        assert_eq!(result.source, CoverSource::Artbook);
    }

    #[test]
    fn resolves_an_exe_icon_as_the_last_source() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        std::fs::create_dir_all(&game).unwrap();
        let notepad = PathBuf::from(r"C:\Windows\System32\notepad.exe");
        let result = resolve(
            &input(&game, &tmp.path().join("covers"), Some(&notepad), None),
            &context(None, None, false),
        )
        .unwrap();
        assert_eq!(result.source, CoverSource::Icon);
    }

    #[test]
    fn returns_none_when_nothing_is_available() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        std::fs::create_dir_all(&game).unwrap();
        assert!(resolve(
            &input(&game, &tmp.path().join("covers"), None, None),
            &context(None, None, false),
        )
        .is_none());
    }

    #[test]
    fn offline_mode_never_calls_http() {
        let tmp = tempdir().unwrap();
        let game = tmp.path().join("game");
        png(&game.join("cover.png"), 800, 1000);
        let result = resolve(
            &input(&game, &tmp.path().join("covers"), None, Some(248390)),
            &context(Some(&PanicHttp), None, false),
        )
        .unwrap();
        assert_eq!(result.source, CoverSource::Local);
    }
}
