pub mod http;
pub mod meta;
pub mod steam;

pub use http::{HttpClient, HttpError, UreqClient, MAX_IMAGE_BYTES};
pub use meta::{
    is_fresh, legacy_is_fresh, read as read_meta, source_is_newer, write as write_meta, CoverMeta,
    CoverSource,
};
