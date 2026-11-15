use std::collections::HashSet;

use super::http::HttpClient;

const STORE_MAX_BYTES: u64 = 2 * 1024 * 1024;
const EDITION_WORDS: [&str; 12] = [
    "definitive",
    "deluxe",
    "ultimate",
    "complete",
    "gold",
    "enhanced",
    "remastered",
    "edition",
    "game",
    "of",
    "the",
    "year",
];
const PENALTY_WORDS: [&str; 10] = [
    "demo",
    "playtest",
    "beta",
    "soundtrack",
    "artbook",
    "dlc",
    "season",
    "pass",
    "dedicated",
    "server",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreItem {
    pub appid: u32,
    pub name: String,
}

pub fn parse_search(bytes: &[u8]) -> Vec<StoreItem> {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return Vec::new();
    };
    let Some(items) = value.get("items").and_then(|items| items.as_array()) else {
        return Vec::new();
    };
    items
        .iter()
        .filter(|item| item.get("type").and_then(|value| value.as_str()) == Some("app"))
        .filter(|item| {
            item.get("platforms")
                .and_then(|platforms| platforms.get("windows"))
                .and_then(|value| value.as_bool())
                .unwrap_or(false)
        })
        .filter_map(|item| {
            let appid = item.get("id").and_then(|value| value.as_u64())? as u32;
            let name = item.get("name").and_then(|value| value.as_str())?;
            Some(StoreItem {
                appid,
                name: name.to_string(),
            })
        })
        .collect()
}

pub fn score(query: &str, name: &str) -> i32 {
    let query = normalize(query);
    let name = normalize(name);
    if query.is_empty() || name.is_empty() {
        return 0;
    }

    let query_tokens: Vec<&str> = query.split_whitespace().collect();
    let name_tokens: Vec<&str> = name.split_whitespace().collect();
    let mut score = if query == name {
        100
    } else if name.starts_with(&format!("{query} ")) {
        let extra = &name_tokens[query_tokens.len()..];
        if extra.iter().all(|token| EDITION_WORDS.contains(token)) {
            80
        } else {
            40
        }
    } else if query.starts_with(&format!("{name} ")) {
        40
    } else {
        let query_set: HashSet<&str> = query_tokens.iter().copied().collect();
        let name_set: HashSet<&str> = name_tokens.iter().copied().collect();
        let intersection = query_set.intersection(&name_set).count();
        let union = query_set.union(&name_set).count();
        if union > 0 && intersection as f32 / union as f32 >= 0.8 {
            50
        } else {
            0
        }
    };

    if PENALTY_WORDS.iter().any(|word| name_tokens.contains(word)) {
        score -= 50;
    }
    if name_tokens.iter().any(|token| {
        matches!(
            *token,
            "definitive" | "deluxe" | "ultimate" | "complete" | "gold" | "enhanced" | "remastered"
        )
    }) {
        score -= 5;
    }
    score.max(0)
}

pub fn pick(query: &str, items: &[StoreItem]) -> Option<u32> {
    let mut scored: Vec<(i32, u32)> = items
        .iter()
        .map(|item| (score(query, &item.name), item.appid))
        .collect();
    scored.sort_by_key(|left| std::cmp::Reverse(left.0));
    let (best, appid) = *scored.first()?;
    if best < 60 {
        return None;
    }
    if let Some((second, _)) = scored.get(1) {
        if best - second < 20 {
            return None;
        }
    }
    Some(appid)
}

pub fn search(http: &dyn HttpClient, title: &str) -> Option<u32> {
    let languages: &[&str] = if title
        .chars()
        .any(|ch| ('\u{0400}'..='\u{04ff}').contains(&ch))
    {
        &["russian", "english"]
    } else {
        &["english"]
    };
    for language in languages {
        let url = search_url(title, language);
        let Ok(bytes) = http.get(&url, STORE_MAX_BYTES) else {
            continue;
        };
        let items = parse_search(&bytes);
        if let Some(appid) = pick(title, &items) {
            return Some(appid);
        }
    }
    None
}

pub fn search_url(title: &str, language: &str) -> String {
    format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l={language}&cc=us",
        encode_component(title)
    )
}

fn normalize(value: &str) -> String {
    let lowered: String = value.chars().flat_map(|ch| ch.to_lowercase()).collect();
    let cleaned: String = lowered
        .chars()
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect();
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn encode_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::super::http::HttpError;
    use super::*;
    use std::sync::Mutex;

    fn items(json: &str) -> Vec<StoreItem> {
        parse_search(json.as_bytes())
    }

    struct FakeHttp {
        body: Vec<u8>,
        urls: Mutex<Vec<String>>,
    }

    impl FakeHttp {
        fn new(body: &[u8]) -> Self {
            Self {
                body: body.to_vec(),
                urls: Mutex::new(Vec::new()),
            }
        }
    }

    impl HttpClient for FakeHttp {
        fn get(&self, url: &str, _max_bytes: u64) -> Result<Vec<u8>, HttpError> {
            self.urls.lock().unwrap().push(url.to_string());
            Ok(self.body.clone())
        }
    }

    #[test]
    fn keeps_only_windows_apps() {
        let parsed = items(
            r#"{"items":[
                {"type":"app","name":"ELDEN RING","id":1245620,"platforms":{"windows":true}},
                {"type":"app","name":"Mac Game","id":1,"platforms":{"windows":false}},
                {"type":"dlc","name":"DLC","id":2,"platforms":{"windows":true}},
                {"type":"app","name":"ELDEN RING NIGHTREIGN","id":2622380,"platforms":{"windows":true}}
            ]}"#,
        );
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].appid, 1245620);
    }

    #[test]
    fn picks_the_exact_game() {
        let parsed = items(
            r#"{"items":[
                {"type":"app","name":"ELDEN RING NIGHTREIGN","id":2622380,"platforms":{"windows":true}},
                {"type":"app","name":"ELDEN RING","id":1245620,"platforms":{"windows":true}}
            ]}"#,
        );
        assert_eq!(pick("ELDEN RING", &parsed), Some(1245620));
    }

    #[test]
    fn rejects_a_similar_but_different_game() {
        let parsed = items(
            r#"{"items":[
                {"type":"app","name":"Ashen Vale: Where They Fell","id":3869840,"platforms":{"windows":true}}
            ]}"#,
        );
        assert_eq!(pick("Ashen Vale", &parsed), None);
    }

    #[test]
    fn normalizes_trademarks_and_punctuation() {
        assert!(score("Dragon Age Inquisition", "Dragon Age™: Inquisition") >= 100);
    }

    #[test]
    fn penalizes_dlc_and_demo() {
        assert!(
            score("Craft The World", "Craft The World")
                > score("Craft The World", "Craft The World - Invasion")
        );
        assert!(score("Game", "Game Demo") < 60);
    }

    #[test]
    fn accepts_edition_suffixes() {
        assert!(
            score(
                "The Witcher 3 Wild Hunt",
                "The Witcher 3 Wild Hunt Game of the Year Edition"
            ) >= 70
        );
    }

    #[test]
    fn encodes_store_terms() {
        assert_eq!(
            encode_component("Dragon Age: Inquisition"),
            "Dragon%20Age%3A%20Inquisition"
        );
        assert!(search_url("ELDEN RING", "english").starts_with("https://store.steampowered.com/"));
    }

    #[test]
    fn searches_and_picks_an_appid() {
        let http = FakeHttp::new(
            br#"{"items":[{"type":"app","name":"Craft The World","id":248390,"platforms":{"windows":true}}]}"#,
        );
        assert_eq!(search(&http, "Craft The World"), Some(248390));
        assert!(http.urls.lock().unwrap()[0].contains("term=Craft%20The%20World"));
    }

    #[test]
    fn ignores_malformed_json() {
        let http = FakeHttp::new(b"not json");
        assert_eq!(search(&http, "Craft The World"), None);
    }
}
