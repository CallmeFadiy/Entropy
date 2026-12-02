use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverSource {
    Manual,
    Local,
    SteamCache,
    SteamCdn,
    SteamGridDb,
    Artbook,
    Icon,
    Generated,
    None,
    Legacy,
}

impl CoverSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Local => "local",
            Self::SteamCache => "steam_cache",
            Self::SteamCdn => "steam_cdn",
            Self::SteamGridDb => "steamgriddb",
            Self::Artbook => "artbook",
            Self::Icon => "icon",
            Self::Generated => "generated",
            Self::None => "none",
            Self::Legacy => "legacy",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverMeta {
    pub schema: u32,
    pub source: CoverSource,
    pub checked_at: DateTime<Utc>,
    pub steam_app_id: Option<u32>,
    pub source_path: Option<PathBuf>,
}

pub fn read(dir: &Path) -> Option<CoverMeta> {
    let bytes = std::fs::read(dir.join("meta.json")).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn write(dir: &Path, meta: &CoverMeta) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let target = dir.join("meta.json");
    let temp = dir.join("meta.json.tmp");
    let mut file = std::fs::File::create(&temp)?;
    serde_json::to_writer_pretty(&mut file, meta).map_err(std::io::Error::other)?;
    file.write_all(b"\n")?;
    drop(file);
    std::fs::rename(temp, target)
}

pub fn is_fresh(meta: &CoverMeta, now: DateTime<Utc>, online: bool) -> bool {
    let age = now.signed_duration_since(meta.checked_at);
    match meta.source {
        CoverSource::Manual => true,
        CoverSource::SteamCdn => age < Duration::days(90),
        CoverSource::SteamGridDb => age < Duration::days(90),
        CoverSource::SteamCache => age < Duration::days(7),
        CoverSource::Local | CoverSource::Artbook | CoverSource::Icon => age < Duration::days(30),
        CoverSource::Generated | CoverSource::None | CoverSource::Legacy => {
            age < Duration::days(if online { 7 } else { 30 })
        }
    }
}

pub fn source_is_newer(meta: &CoverMeta, cover: &Path) -> bool {
    let Some(source) = meta.source_path.as_deref() else {
        return false;
    };
    let source_time = std::fs::metadata(source)
        .and_then(|meta| meta.modified())
        .ok();
    let cover_time = std::fs::metadata(cover)
        .and_then(|meta| meta.modified())
        .ok();
    match (source_time, cover_time) {
        (Some(source_time), Some(cover_time)) => source_time > cover_time,
        _ => false,
    }
}

pub fn legacy_is_fresh(cover: &Path, now: DateTime<Utc>) -> bool {
    let Ok(modified) = std::fs::metadata(cover).and_then(|meta| meta.modified()) else {
        return false;
    };
    let modified: DateTime<Utc> = modified.into();
    now.signed_duration_since(modified) < Duration::days(30)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;
    use tempfile::tempdir;

    fn meta(source: CoverSource, checked_at: DateTime<Utc>) -> CoverMeta {
        CoverMeta {
            schema: 1,
            source,
            checked_at,
            steam_app_id: Some(248390),
            source_path: Some(PathBuf::from(r"C:\Games\Craft The World\cover.png")),
        }
    }

    #[test]
    fn round_trips_metadata() {
        let tmp = tempdir().unwrap();
        let expected = meta(CoverSource::SteamCdn, Utc::now());
        write(tmp.path(), &expected).unwrap();
        assert_eq!(read(tmp.path()), Some(expected));
        assert!(!tmp.path().join("meta.json.tmp").exists());
    }

    #[test]
    fn manual_metadata_never_goes_stale() {
        let old = Utc::now() - Duration::days(3650);
        assert!(is_fresh(&meta(CoverSource::Manual, old), Utc::now(), true));
    }

    #[test]
    fn steam_cdn_expires_after_ninety_days() {
        let now = Utc::now();
        assert!(is_fresh(
            &meta(CoverSource::SteamCdn, now - Duration::days(89)),
            now,
            true
        ));
        assert!(!is_fresh(
            &meta(CoverSource::SteamCdn, now - Duration::days(91)),
            now,
            true
        ));
    }

    #[test]
    fn generated_expires_sooner_when_online() {
        let now = Utc::now();
        let generated = meta(CoverSource::Generated, now - Duration::days(6));
        assert!(is_fresh(&generated, now, true));
        assert!(is_fresh(&generated, now, false));
        let older = meta(CoverSource::Generated, now - Duration::days(8));
        assert!(!is_fresh(&older, now, true));
        assert!(is_fresh(&older, now, false));
    }

    #[test]
    fn detects_a_newer_local_source() {
        let tmp = tempdir().unwrap();
        let source = tmp.path().join("cover.png");
        let cover = tmp.path().join("cover.webp");
        std::fs::write(&source, b"source").unwrap();
        std::fs::write(&cover, b"cover").unwrap();

        let old = SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options()
            .write(true)
            .open(&cover)
            .unwrap()
            .set_modified(old)
            .unwrap();

        let mut value = meta(CoverSource::Local, Utc::now());
        value.source_path = Some(source);
        assert!(source_is_newer(&value, &cover));

        std::fs::File::options()
            .write(true)
            .open(&cover)
            .unwrap()
            .set_modified(SystemTime::now() + std::time::Duration::from_secs(60))
            .unwrap();
        assert!(!source_is_newer(&value, &cover));
    }

    #[test]
    fn legacy_cover_is_fresh_for_thirty_days() {
        let tmp = tempdir().unwrap();
        let cover = tmp.path().join("cover.webp");
        std::fs::write(&cover, b"cover").unwrap();
        let now = Utc::now();
        assert!(legacy_is_fresh(&cover, now));
        std::fs::File::options()
            .write(true)
            .open(&cover)
            .unwrap()
            .set_modified(SystemTime::now() - std::time::Duration::from_secs(40 * 86_400))
            .unwrap();
        assert!(!legacy_is_fresh(&cover, now));
    }
}
