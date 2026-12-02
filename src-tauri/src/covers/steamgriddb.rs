use serde_json::Value;

use super::http::{HttpClient, HttpError, MAX_IMAGE_BYTES};

const API_ROOT: &str = "https://www.steamgriddb.com/api/v2";
const MAX_JSON_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct SteamGridDb {
    api_key: String,
}

#[derive(Debug, Clone)]
pub struct SgdbAssets {
    pub game_id: u64,
    pub name: String,
    pub grid: Vec<u8>,
    pub hero: Option<Vec<u8>>,
    pub logo: Option<Vec<u8>>,
}

impl SteamGridDb {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
        }
    }

    pub fn fetch(
        &self,
        http: &dyn HttpClient,
        title: &str,
        folder_name: &str,
    ) -> Option<SgdbAssets> {
        let mut game = self.search(http, title);
        if game.is_none() {
            game = self.search(http, folder_name);
        }
        let (game_id, name) = game?;

        let grid_url = self
            .pick_asset(http, &format!("/grids/game/{game_id}"), AssetKind::Grid)
            .or_else(|| {
                self.pick_asset(
                    http,
                    &format!("/grids/game/{game_id}?dimensions=600x900,342x482"),
                    AssetKind::Grid,
                )
            })?;
        let grid = download(http, &grid_url)?;
        if image::load_from_memory(&grid).is_err() {
            return None;
        }

        let hero = self
            .pick_asset(http, &format!("/heroes/game/{game_id}"), AssetKind::Hero)
            .and_then(|url| download(http, &url));
        let logo = self
            .pick_asset(http, &format!("/logos/game/{game_id}"), AssetKind::Logo)
            .and_then(|url| download(http, &url));

        Some(SgdbAssets {
            game_id,
            name,
            grid,
            hero,
            logo,
        })
    }

    fn search(&self, http: &dyn HttpClient, query: &str) -> Option<(u64, String)> {
        let query = query.trim();
        if query.is_empty() {
            return None;
        }
        let encoded = urlencoding::encode(query);
        let url = format!("{API_ROOT}/search/autocomplete/{encoded}");
        let value = self.api_json(http, &url)?;
        let items = value.get("data")?.as_array()?;
        let target = normalize(query);
        let mut best: Option<(u8, u64, String)> = None;
        for item in items {
            let Some(id) = item.get("id").and_then(Value::as_u64) else {
                continue;
            };
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let normalized = normalize(&name);
            let rank = if normalized == target {
                0
            } else if normalized.contains(&target) || target.contains(&normalized) {
                1
            } else {
                2
            };
            if best.as_ref().is_none_or(|(current, _, _)| rank < *current) {
                best = Some((rank, id, name));
            }
        }
        best.map(|(_, id, name)| (id, name))
    }

    fn api_json(&self, http: &dyn HttpClient, url: &str) -> Option<Value> {
        let bytes = http
            .get_auth(url, &self.api_key, MAX_JSON_BYTES)
            .map_err(|err| tracing::debug!(url, error = %err, "SteamGridDB request failed"))
            .ok()?;
        serde_json::from_slice(&bytes)
            .map_err(|err| tracing::debug!(url, error = %err, "SteamGridDB returned invalid JSON"))
            .ok()
    }

    fn pick_asset(&self, http: &dyn HttpClient, path: &str, kind: AssetKind) -> Option<String> {
        let url = format!("{API_ROOT}{path}");
        let value = self.api_json(http, &url)?;
        let items = value.get("data")?.as_array()?;
        let mut best: Option<(i32, String)> = None;
        for item in items {
            let Some(url) = item.get("url").and_then(Value::as_str) else {
                continue;
            };
            if !allowed_image_url(url) {
                continue;
            }
            let width = item.get("width").and_then(Value::as_u64).unwrap_or(0);
            let height = item.get("height").and_then(Value::as_u64).unwrap_or(0);
            let ratio = if height > 0 {
                width as f32 / height as f32
            } else {
                0.0
            };
            let style = item
                .get("style")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mut score = 0;
            if style.eq_ignore_ascii_case("official") {
                score -= 20;
            }
            match kind {
                AssetKind::Grid => {
                    if (0.66..=0.80).contains(&ratio) {
                        score -= 10;
                    }
                    if width >= 600 {
                        score -= 4;
                    }
                }
                AssetKind::Hero => {
                    if (1.60..=1.85).contains(&ratio) {
                        score -= 10;
                    }
                    if width >= 1280 {
                        score -= 4;
                    }
                }
                AssetKind::Logo => {}
            }
            if best.as_ref().is_none_or(|(current, _)| score < *current) {
                best = Some((score, url.to_string()));
            }
        }
        best.map(|(_, url)| url)
    }
}

#[derive(Debug, Clone, Copy)]
enum AssetKind {
    Grid,
    Hero,
    Logo,
}

fn download(http: &dyn HttpClient, url: &str) -> Option<Vec<u8>> {
    if !allowed_image_url(url) {
        return None;
    }
    http.get(url, MAX_IMAGE_BYTES).ok()
}

fn allowed_image_url(url: &str) -> bool {
    url.starts_with("https://cdn2.steamgriddb.com/")
        || url.starts_with("https://cdn.steamgriddb.com/")
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

#[allow(dead_code)]
fn error_status(error: HttpError) -> Option<u16> {
    match error {
        HttpError::Status(code) => Some(code),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_allows_steamgriddb_cdn_urls() {
        assert!(allowed_image_url(
            "https://cdn2.steamgriddb.com/file/sgdb-storage-proxy/abc"
        ));
        assert!(!allowed_image_url("https://example.com/cover.png"));
        assert!(!allowed_image_url("http://cdn2.steamgriddb.com/cover.png"));
    }

    #[test]
    fn normalizes_localized_titles() {
        assert_eq!(normalize("Dragon Age™: Инквизиция"), "dragonageинквизиция");
        assert_eq!(normalize("  BALL x PIT  "), "ballxpit");
    }

    const GRID_URL: &str = "https://cdn2.steamgriddb.com/grid.png";
    const HERO_URL: &str = "https://cdn2.steamgriddb.com/hero.png";
    const LOGO_URL: &str = "https://cdn2.steamgriddb.com/logo.png";

    fn png_bytes() -> Vec<u8> {
        let image = image::RgbImage::from_pixel(4, 4, image::Rgb([20, 30, 40]));
        let mut cursor = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut cursor, image::ImageFormat::Png)
            .expect("png");
        cursor.into_inner()
    }

    struct FakeApi {
        png: Vec<u8>,
        tokens: std::sync::Mutex<Vec<String>>,
        requests: std::sync::Mutex<Vec<String>>,
    }

    impl FakeApi {
        fn new() -> Self {
            Self {
                png: png_bytes(),
                tokens: std::sync::Mutex::new(Vec::new()),
                requests: std::sync::Mutex::new(Vec::new()),
            }
        }

        fn json(&self, body: &str) -> Result<Vec<u8>, HttpError> {
            Ok(body.as_bytes().to_vec())
        }
    }

    impl HttpClient for FakeApi {
        fn get(&self, url: &str, _max_bytes: u64) -> Result<Vec<u8>, HttpError> {
            self.requests.lock().unwrap().push(url.to_string());
            match url {
                GRID_URL | HERO_URL | LOGO_URL => Ok(self.png.clone()),
                _ => Err(HttpError::Status(404)),
            }
        }

        fn get_auth(&self, url: &str, token: &str, _max_bytes: u64) -> Result<Vec<u8>, HttpError> {
            self.tokens.lock().unwrap().push(token.to_string());
            self.requests.lock().unwrap().push(url.to_string());
            if url.contains("/search/autocomplete/") {
                return self.json(
                    r#"{"data":[
                        {"id": 7, "name": "Dragon Age: Inquisition"},
                        {"id": 9, "name": "Dragon Age II"}
                    ]}"#,
                );
            }
            if url.ends_with("/grids/game/7") {
                return self.json(&format!(
                    r#"{{"data":[
                        {{"url": "https://example.com/evil.png", "width": 600, "height": 900, "style": "official"}},
                        {{"url": "{GRID_URL}", "width": 600, "height": 900, "style": "official"}}
                    ]}}"#
                ));
            }
            if url.ends_with("/heroes/game/7") {
                return self.json(&format!(
                    r#"{{"data":[{{"url": "{HERO_URL}", "width": 1920, "height": 1080}}]}}"#
                ));
            }
            if url.ends_with("/logos/game/7") {
                return self.json(&format!(
                    r#"{{"data":[{{"url": "{LOGO_URL}", "width": 800, "height": 300}}]}}"#
                ));
            }
            Err(HttpError::Status(404))
        }
    }

    #[test]
    fn fetches_grid_hero_and_logo_with_bearer_key() {
        let http = FakeApi::new();
        let sgdb = SteamGridDb::new("secret-key");
        let assets = sgdb
            .fetch(&http, "Dragon Age: Inquisition", "Dragon Age Inquisition")
            .expect("assets");

        assert_eq!(assets.game_id, 7);
        assert_eq!(assets.name, "Dragon Age: Inquisition");
        assert_eq!(assets.grid, http.png);
        assert_eq!(assets.hero.as_deref(), Some(http.png.as_slice()));
        assert_eq!(assets.logo.as_deref(), Some(http.png.as_slice()));

        let tokens = http.tokens.lock().unwrap();
        assert!(!tokens.is_empty());
        assert!(tokens.iter().all(|token| token == "secret-key"));

        let requests = http.requests.lock().unwrap();
        assert!(requests.contains(&GRID_URL.to_string()));
        assert!(requests.contains(&HERO_URL.to_string()));
        assert!(requests.contains(&LOGO_URL.to_string()));
        assert!(!requests
            .iter()
            .any(|url| url.starts_with("https://example.com")));
    }

    #[test]
    fn falls_back_to_folder_name_when_title_has_no_match() {
        let http = FakeApi::new();
        let sgdb = SteamGridDb::new("secret-key");
        let assets = sgdb
            .fetch(&http, "   ", "Dragon Age: Inquisition")
            .expect("folder name search");
        assert_eq!(assets.game_id, 7);
    }

    #[test]
    fn returns_none_when_search_is_empty() {
        let http = FakeApi::new();
        let sgdb = SteamGridDb::new("secret-key");
        assert!(sgdb.fetch(&http, " ", "  ").is_none());
    }
}
