pub mod artbook;
pub mod http;
pub mod icon;
pub mod local;
pub mod meta;
pub mod resolver;
pub mod steam;
pub mod steamgriddb;
pub mod store;
pub mod worker;

pub use artbook::{extract_artbook, find_artbook, ArtbookError};
pub use http::{HttpClient, HttpError, UreqClient, MAX_IMAGE_BYTES};
pub use icon::extract_icon;
pub use local::{find_artwork, find_explicit_cover};
pub use meta::{
    is_fresh, legacy_is_fresh, read as read_meta, source_is_newer, write as write_meta, CoverMeta,
    CoverSource,
};
pub use resolver::{resolve, ResolveContext, ResolveInput, ResolvedCover};
pub use steam::{
    appid_from_manifests, appid_from_txt, cached_cover, custom_cover, download_portrait,
    parse_appid_txt, SteamLibraries,
};
pub use steamgriddb::{SgdbAssets, SteamGridDb};
pub use store::{parse_search, pick, score, search, search_url, StoreItem};
pub use worker::{
    load_targets, process_targets, run_worker, start_cover_worker, CoverTarget, CoverUpdated,
    CoversProgress, CoversSummary,
};
