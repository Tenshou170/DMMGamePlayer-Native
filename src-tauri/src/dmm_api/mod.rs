use crate::api_error::{ApiError, local_error};
use std::time::Duration;

const API_BASE: &str = "https://apidgp-gameplayer.games.dmm.com";
/// Notification/WS service. It answers plain HTTP too, but only with the
/// `service_token` JWT from /v5/userinfo passed as `token` in the body.
const WS_API_BASE: &str = "https://api-wsdgp.games.dmm.com";
const DEFAULT_CLIENT_VERSION: &str = "5.5.30";
/// The official client includes its Electron runtime version in the API User-Agent.
const CLIENT_ELECTRON_VERSION: &str = "45.3.3";
/// Total attempts for one request when the failure is worth retrying.
const REQUEST_ATTEMPTS: usize = 3;

fn build_user_agent(version: &str) -> String {
    format!("DMMGamePlayer5-Win/{version} Electron/{CLIENT_ELECTRON_VERSION}")
}

fn client_headers(version: &str, user_agent: &str) -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        "Client-App",
        reqwest::header::HeaderValue::from_static("DMMGamePlayer5"),
    );
    if let Ok(hv) = reqwest::header::HeaderValue::from_str(version) {
        headers.insert("Client-version", hv);
    }
    if let Ok(hv) = reqwest::header::HeaderValue::from_str(user_agent) {
        headers.insert(reqwest::header::USER_AGENT, hv);
    }
    headers.insert(
        reqwest::header::ACCEPT,
        reqwest::header::HeaderValue::from_static("application/json"),
    );
    headers.insert(
        reqwest::header::CONTENT_TYPE,
        reqwest::header::HeaderValue::from_static("application/json"),
    );
    headers.insert(
        "Sec-Fetch-Site",
        reqwest::header::HeaderValue::from_static("none"),
    );
    headers.insert(
        "Sec-Fetch-Mode",
        reqwest::header::HeaderValue::from_static("no-cors"),
    );
    headers.insert(
        "Sec-Fetch-Dest",
        reqwest::header::HeaderValue::from_static("empty"),
    );
    headers.insert(
        reqwest::header::ACCEPT_LANGUAGE,
        reqwest::header::HeaderValue::from_static("ja"),
    );
    headers
}

pub(super) fn build_http_client(version: &str, user_agent: &str) -> reqwest::Client {
    reqwest::Client::builder()
        .default_headers(client_headers(version, user_agent))
        .connect_timeout(Duration::from_secs(15))
        .build()
        .unwrap_or_default()
}

/// One request attempt failed in a way that another try may fix.
fn is_retryable_status(status: u16) -> bool {
    status == 429 || (500..600).contains(&status)
}

fn is_retryable_transport(error: &reqwest::Error) -> bool {
    !error.is_decode() && !error.is_builder()
}

fn retry_delay(attempt: usize) -> Duration {
    Duration::from_millis(250 * 3u64.pow(attempt.saturating_sub(1) as u32))
}

fn parse_latest_version(text: &str) -> Option<String> {
    for line in text.lines() {
        let Some(raw) = line.strip_prefix("version:") else {
            continue;
        };
        let value = raw.trim().trim_matches(['\'', '"']).trim();
        let valid = !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte == b'.')
            && value.bytes().any(|byte| byte.is_ascii_digit());
        if valid {
            return Some(value.to_string());
        }
        return None;
    }
    None
}

fn load_session(paths: &crate::paths::AppPaths) -> UserSession {
    let session_file = paths.config_file("session.json");
    let mut session = match crate::storage::read_json::<UserSession>(&session_file) {
        crate::storage::Loaded::Present(session) => session,
        _ => UserSession::default(),
    };

    // Carry forward the selected account once, without deleting any saved credentials.
    let active_file = paths.config_file("active-account.json");
    if let crate::storage::Loaded::Present(active) =
        crate::storage::read_json::<serde_json::Value>(&active_file)
        && let Some(profile_id) = active["profile_id"].as_str()
        && profile_id.strip_prefix("profile-").is_some_and(|suffix| {
            !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        })
    {
        let profile_file = paths
            .config
            .join("accounts")
            .join(format!("{profile_id}.json"));
        if let crate::storage::Loaded::Present(profile_session) =
            crate::storage::read_json::<UserSession>(&profile_file)
        {
            match crate::storage::write_json(&session_file, &profile_session, true) {
                Ok(()) => {
                    session = profile_session;
                    if let Err(error) = std::fs::remove_file(&active_file) {
                        crate::logging::log_line(
                            paths,
                            &format!("Failed to clear migrated account selection: {error}"),
                        );
                    }
                }
                Err(error) => {
                    crate::logging::log_line(
                        paths,
                        &format!("Failed to migrate the selected account session: {error}"),
                    );
                }
            }
        }
    }

    session
}

pub mod types;
pub use types::*;

mod agreements;
mod auth;
mod catalog;
mod devices;
mod games;
mod initial_view;
mod install;
mod launcher;
mod library;
mod missions;
mod notifications;
mod products;
mod store;

pub(super) fn media_url(value: Option<&str>) -> Option<String> {
    value.map(|url| {
        if let Some(host_and_path) = url.strip_prefix("//") {
            format!("https://{host_and_path}")
        } else if let Some(host_and_path) = url.strip_prefix("http://") {
            format!("https://{host_and_path}")
        } else {
            url.to_string()
        }
    })
}

fn mission_reward_partially_failed(response: &serde_json::Value) -> bool {
    let data = &response["data"];
    data["PartiallyFail"]
        .as_bool()
        .or_else(|| data["partiallyFail"].as_bool())
        .or_else(|| response["PartiallyFail"].as_bool())
        .or_else(|| response["partiallyFail"].as_bool())
        .or_else(|| data["PartiallyFail"].as_i64().map(|value| value != 0))
        .or_else(|| data["partiallyFail"].as_i64().map(|value| value != 0))
        .or_else(|| response["PartiallyFail"].as_i64().map(|value| value != 0))
        .or_else(|| response["partiallyFail"].as_i64().map(|value| value != 0))
        .unwrap_or(false)
}

fn parse_mission_user_action(
    data: &serde_json::Value,
) -> Result<Option<MissionUserAction>, String> {
    let action = data
        .get("action")
        .filter(|value| !value.is_null())
        .or_else(|| {
            data.get("actionButton")
                .and_then(|button| button.get("action"))
        });
    match action {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(action) => {
            let id = action
                .get("id")
                .filter(|id| id.is_string() || id.is_number())
                .cloned()
                .ok_or_else(|| local_error("the_mission_action_response_was_invalid", &[]))?;
            let action_key = action
                .get("key")
                .or_else(|| action.get("actionKey"))
                .or_else(|| action.get("action_key"))
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| local_error("the_mission_action_response_was_invalid", &[]))?
                .to_string();
            Ok(Some(MissionUserAction { id, action_key }))
        }
    }
}

impl DmmClient {
    pub fn new() -> Self {
        let paths = crate::paths::AppPaths::from_xdg();
        let config_dir = paths.config.clone();

        let session = load_session(&paths);

        // Dynamic client version handling
        let mut version = DEFAULT_CLIENT_VERSION.to_string();
        let version_file = paths.config_file("version.json");
        if let crate::storage::Loaded::Present(parsed) =
            crate::storage::read_json::<serde_json::Value>(&version_file)
            && let Some(v) = parsed["version"].as_str()
            && parse_latest_version(&format!("version: {v}")).is_some()
        {
            version = v.to_string();
        }
        let user_agent = build_user_agent(&version);
        let http = build_http_client(&version, &user_agent);

        let device_file = paths.config_file("device.json");
        let mut device = DeviceParams::default();
        if let crate::storage::Loaded::Present(parsed) =
            crate::storage::read_json::<DeviceParams>(&device_file)
        {
            device = parsed;
        }
        // Always Windows-shaped, and stable across runs.
        device = device.sanitized();
        if let Err(error) = crate::storage::write_json(&device_file, &device, false) {
            crate::logging::log_line(
                &paths,
                &format!("Failed to persist device identity: {error}"),
            );
        }

        Self {
            http,
            session,
            device,
            version,
            user_agent,
            config_dir,
        }
    }

    pub(super) fn save_session(&self) -> Result<(), String> {
        let session_file = self.config_dir.join("session.json");
        // Atomic and 0600: the access token is the whole account.
        crate::storage::write_json(&session_file, &self.session, true)
            .map_err(|error| error.to_string())
    }

    /// Rebuild the shared HTTP client after the client version changes, so default headers
    /// (used by `post_v5` and any request that omits them) no longer carry the old version.
    pub(super) fn rebuild_http_client(&mut self) {
        self.http = build_http_client(&self.version, &self.user_agent);
    }

    /// Shared authenticated POST for the endpoints that already use typed errors.
    pub(super) async fn post_v5(
        &self,
        endpoint: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, ApiError> {
        let token = self
            .session
            .access_token
            .as_ref()
            .ok_or(ApiError::NotLoggedIn)?;
        let url = format!("{}{}", API_BASE, endpoint);
        self.post_json_with_retry(&url, endpoint, token, &body)
            .await
    }

    /// POST JSON with a small bounded retry for transient network and server failures.
    async fn post_json_with_retry(
        &self,
        url: &str,
        endpoint: &str,
        token: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ApiError> {
        let mut attempt = 0;
        loop {
            attempt += 1;
            let response = self
                .http
                .post(url)
                .header("actauth", token)
                .header("Cookie", "age_check_done=1")
                .json(body)
                .send()
                .await;
            let resp = match response {
                Ok(resp) => resp,
                Err(error) if attempt < REQUEST_ATTEMPTS && is_retryable_transport(&error) => {
                    tokio::time::sleep(retry_delay(attempt)).await;
                    continue;
                }
                Err(error) => return Err(ApiError::transport(endpoint, &error)),
            };

            let status = resp.status().as_u16();
            if attempt < REQUEST_ATTEMPTS && is_retryable_status(status) {
                tokio::time::sleep(retry_delay(attempt)).await;
                continue;
            }
            let res: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| ApiError::transport(endpoint, &e))?;

            if res["result_code"].as_i64() == Some(100) {
                return Ok(res["data"].clone());
            }
            return Err(ApiError::classify(endpoint, status, &res));
        }
    }
}

#[cfg(test)]
mod session_migration_tests {
    use super::*;

    #[test]
    fn migrates_selected_profile_without_deleting_saved_credentials() {
        let config_dir = std::env::temp_dir().join(format!(
            "dmmgp-native-session-migration-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let accounts_dir = config_dir.join("accounts");
        std::fs::create_dir_all(&accounts_dir).unwrap();
        let legacy = UserSession {
            access_token: Some("legacy-token".into()),
            ..UserSession::default()
        };
        let selected = UserSession {
            access_token: Some("selected-token".into()),
            ..UserSession::default()
        };
        let legacy_file = config_dir.join("session.json");
        let selected_file = accounts_dir.join("profile-123.json");
        let active_file = config_dir.join("active-account.json");
        crate::storage::write_json(&legacy_file, &legacy, true).unwrap();
        crate::storage::write_json(&selected_file, &selected, true).unwrap();
        crate::storage::write_json(
            &active_file,
            &serde_json::json!({"profile_id": "profile-123"}),
            true,
        )
        .unwrap();

        let paths = crate::paths::AppPaths {
            config: config_dir.clone(),
            state: config_dir.join("state"),
            cache: config_dir.join("cache"),
            data: config_dir.join("data"),
        };
        assert_eq!(
            load_session(&paths).access_token.as_deref(),
            Some("selected-token")
        );
        let crate::storage::Loaded::Present(saved) =
            crate::storage::read_json::<UserSession>(&legacy_file)
        else {
            panic!("the selected session was not migrated");
        };
        assert_eq!(saved.access_token.as_deref(), Some("selected-token"));
        assert!(selected_file.exists());
        assert!(!active_file.exists());

        std::fs::remove_dir_all(config_dir).unwrap();
    }
}

#[cfg(test)]
mod rotation_banner_tests {
    use super::*;

    /// Shape captured from `POST /v5/view/banner/rotation {floor:"premium"}`.
    const PAYLOAD: &str = r#"[
      {"id":"019955d0","type":"image","title":"AlgoBot","description":null,
       "background_image":"","banner":"https://p.dmm.com/p/dgp/bnr/rotation/dlsoft/algobot_dmmg_ro.jpg",
       "thumbnail":"https://p.dmm.com/p/dgp/bnr/thumb/dlsoft/thumbnail.gif",
       "product_type":"gameplayer",
       "link":{"url":"/detail/app-gameplayer.dmm.com/free/gp_86ax8f7n","page_link_type":"store"},
       "link_video":null,"DisplayOrder":5}
    ]"#;

    #[test]
    fn parses_rotation_banner() {
        let data: serde_json::Value = serde_json::from_str(PAYLOAD).unwrap();
        let banners = parse_rotation_banners(&data);
        assert_eq!(banners.len(), 1);
        assert_eq!(banners[0].title, "AlgoBot");
        assert_eq!(banners[0].description, None);
        assert!(
            banners[0]
                .image_url
                .as_deref()
                .unwrap()
                .ends_with("algobot_dmmg_ro.jpg")
        );
        assert_eq!(
            banners[0].link_url.as_deref(),
            Some("/detail/app-gameplayer.dmm.com/free/gp_86ax8f7n")
        );
    }
}

#[cfg(test)]
mod product_id_tests {
    use super::*;

    /// Free rankings list browser titles with `product_id: ""` and only a numeric `app_id`;
    /// without a fallback those cards carry no id at all and cannot be opened.
    #[test]
    fn ranking_item_without_product_id_uses_app_id() {
        let item = serde_json::json!({
            "product_id": "",
            "app_id": 671613,
            "title": "対魔忍RPGX",
            "link": {
                "url": "https://games.dmm.co.jp/detail/taimanin_rpgx",
                "page_link_type": "external"
            }
        });
        let parsed = home_item_from_value(&item, true);
        assert_eq!(parsed.product_id, "app_671613");
        assert_eq!(parsed.link_type.as_deref(), Some("external"));
    }

    /// Prerelease entries ship a banner UUID in `id`; the real id is in the store route.
    #[test]
    fn product_id_is_read_from_store_routes() {
        assert_eq!(
            product_id_from_link("/detail/app-gameplayer.dmm.co.jp/free/makedrama_cl").as_deref(),
            Some("makedrama_cl")
        );
        assert_eq!(
            product_id_from_link("https://games.dmm.co.jp/detail/yakin_newope").as_deref(),
            Some("yakin_newope")
        );
        assert_eq!(product_id_from_link("https://byoin.mongo.games/"), None);
    }
}

#[cfg(test)]
mod parser_shape_tests {
    use super::*;

    #[test]
    fn parses_listing_variants_without_external_fixtures() {
        let payload = serde_json::json!({
            "data": [
                {
                    "product_id": "paid-test",
                    "title": "Paid test game",
                    "image_url": "https://example.test/paid.png",
                    "price": 1500,
                    "discount_campaign_info": { "discount_rate": 10 },
                    "maker": [{ "name": "Example Studio" }],
                    "genre": [{ "name": "RPG" }],
                    "os": [{ "name": "windows" }]
                },
                {
                    "product_id": "free-test",
                    "title": "Free test game",
                    "image_url": "https://example.test/free.png",
                    "maker": "Example Studio",
                    "genre": "Puzzle",
                    "os": ["windows"]
                },
                {
                    "product_id": "",
                    "app_id": 42,
                    "title": "Browser test game",
                    "image_url": "//pics.dmm.com/digital/game/browser.png",
                    "link": {
                        "url": "https://games.example.test/detail/browser-test",
                        "page_link_type": "external"
                    }
                },
                {
                    "product_id": "release-test",
                    "title": "Release test game",
                    "image_url": "https://example.test/release.png",
                    "formatted_release": { "date": "11.12", "week": "Thu" }
                }
            ]
        });

        let items = parse_home_items(&payload, false);
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].product_id, "paid-test");
        assert_eq!(items[0].discount_rate, Some(10));
        assert_eq!(items[0].maker.as_deref(), Some("Example Studio"));
        assert_eq!(items[0].tags, ["RPG"]);
        assert_eq!(items[0].os, ["windows"]);
        assert_eq!(items[1].tags, ["Puzzle"]);
        assert_eq!(items[2].product_id, "app_42");
        assert_eq!(items[2].link_type.as_deref(), Some("external"));
        assert_eq!(
            items[2].image_url.as_deref(),
            Some("https://pics.dmm.com/digital/game/browser.png")
        );
        assert_eq!(items[3].release_date.as_deref(), Some("11.12 Thu"));
        assert!(items.iter().all(|item| item.image_url.is_some()));
    }

    #[test]
    fn normalizes_scheme_relative_media_urls() {
        assert_eq!(
            media_url(Some("//pics.dmm.com/image.png")).as_deref(),
            Some("https://pics.dmm.com/image.png")
        );
        assert_eq!(
            media_url(Some("http://pics.dmm.com/image.png")).as_deref(),
            Some("https://pics.dmm.com/image.png")
        );
        assert_eq!(
            media_url(Some("https://pics.dmm.com/image.png")).as_deref(),
            Some("https://pics.dmm.com/image.png")
        );
        assert_eq!(media_url(None), None);
    }

    #[test]
    fn deserializes_generic_banner_transition() {
        let payload = serde_json::json!([{
            "id": "test-banner",
            "transition": {
                "src": "https://example.test/banner.png",
                "alt": "Test banner",
                "link_page": {
                    "url": "/detail/test-game",
                    "page_link_type": "store"
                }
            }
        }]);

        let banners: Vec<GenericBanner> = serde_json::from_value(payload).expect("banner shape");
        assert_eq!(banners.len(), 1);
        assert_eq!(banners[0].id, "test-banner");
        assert_eq!(
            banners[0]
                .transition
                .as_ref()
                .and_then(|transition| transition.link_page.as_ref())
                .and_then(|link| link.page_link_type.as_deref()),
            Some("store")
        );
    }
}

#[cfg(test)]
mod mission_user_action_tests {
    use super::*;

    #[test]
    fn parses_action_and_preserves_numeric_id() {
        let data = serde_json::json!({
            "action": { "id": 42, "actionKey": "challenge" }
        });

        assert_eq!(
            parse_mission_user_action(&data).expect("valid action"),
            Some(MissionUserAction {
                id: serde_json::json!(42),
                action_key: "challenge".to_string(),
            })
        );
    }

    #[test]
    fn reads_challenge_action_from_action_button() {
        let data = serde_json::json!({
            "actionButton": {
                "action": { "id": "42", "actionKey": "challenge" }
            }
        });

        assert_eq!(
            parse_mission_user_action(&data).expect("valid action button"),
            Some(MissionUserAction {
                id: serde_json::json!("42"),
                action_key: "challenge".to_string(),
            })
        );
    }

    #[test]
    fn parses_official_raw_action_key() {
        let data = serde_json::json!({
            "action": { "id": 42, "key": "challenge" }
        });

        assert_eq!(
            parse_mission_user_action(&data).expect("valid official action"),
            Some(MissionUserAction {
                id: serde_json::json!(42),
                action_key: "challenge".to_string(),
            })
        );
    }

    #[test]
    fn accepts_missing_optional_action() {
        assert_eq!(
            parse_mission_user_action(&serde_json::json!({})).unwrap(),
            None
        );
        assert_eq!(
            parse_mission_user_action(&serde_json::json!({ "action": null })).unwrap(),
            None
        );
    }

    #[test]
    fn rejects_malformed_action() {
        assert!(
            parse_mission_user_action(&serde_json::json!({
                "action": { "id": {}, "actionKey": "challenge" }
            }))
            .is_err()
        );
    }
}

#[cfg(test)]
mod compatibility_tests {
    use super::*;

    #[test]
    fn user_agent_carries_the_client_version() {
        assert_eq!(
            build_user_agent("5.5.30"),
            format!("DMMGamePlayer5-Win/5.5.30 Electron/{CLIENT_ELECTRON_VERSION}")
        );
    }

    #[test]
    fn client_headers_follow_the_version() {
        let version = "5.6.0";
        let user_agent = build_user_agent(version);
        let headers = client_headers(version, &user_agent);
        assert_eq!(headers["Client-App"], "DMMGamePlayer5");
        assert_eq!(headers["Client-version"], version);
        assert_eq!(headers[reqwest::header::USER_AGENT], user_agent.as_str());
        assert_eq!(headers[reqwest::header::ACCEPT_LANGUAGE], "ja");
    }

    #[test]
    fn only_transient_statuses_are_retryable() {
        assert!(is_retryable_status(429));
        assert!(is_retryable_status(500));
        assert!(is_retryable_status(503));
        assert!(!is_retryable_status(200));
        assert!(!is_retryable_status(400));
        assert!(!is_retryable_status(912));
    }

    #[test]
    fn retry_delay_grows_with_each_attempt() {
        assert_eq!(retry_delay(1), Duration::from_millis(250));
        assert_eq!(retry_delay(2), Duration::from_millis(750));
        assert_eq!(retry_delay(3), Duration::from_millis(2250));
    }
}

#[cfg(test)]
mod device_tests {
    //! The client must never look like a Linux host, and must look like the *same* Windows PC
    //! on every run (DMM device authentication keys off that stability).
    use super::*;

    #[test]
    fn default_identity_is_windows_shaped() {
        let device = DeviceParams::default();
        assert_eq!(device.user_os, "win");
        assert!(is_windows_mac(&device.mac_address));
        assert!(is_hex_serial(&device.hdd_serial));
        assert!(is_hex_serial(&device.motherboard));
    }

    #[test]
    fn sanitized_repairs_non_windows_identity() {
        let repaired = DeviceParams {
            mac_address: "aa:bb".to_string(),
            hdd_serial: "linux-machine".to_string(),
            motherboard: String::new(),
            user_os: "linux".to_string(),
        }
        .sanitized();

        assert_eq!(repaired.user_os, "win");
        let default = DeviceParams::default();
        assert_eq!(repaired.mac_address, default.mac_address);
        assert_eq!(repaired.hdd_serial, default.hdd_serial);
        assert_eq!(repaired.motherboard, default.motherboard);
    }

    #[test]
    fn valid_identity_is_preserved() {
        let identity = DeviceParams {
            mac_address: "0A:1B:2C:3D:4E:5F".to_string(),
            hdd_serial: "a".repeat(40),
            motherboard: "b".repeat(40),
            user_os: "win".to_string(),
        };
        let kept = identity.clone().sanitized();
        assert_eq!(kept.mac_address, identity.mac_address);
        assert_eq!(kept.hdd_serial, identity.hdd_serial);
        assert_eq!(kept.motherboard, identity.motherboard);
    }

    #[test]
    fn find_string_prefers_known_keys_and_recurses() {
        let payload = serde_json::json!({
            "meta": {"note": "not this one"},
            "product": {"product_id": "gakumas", "title": "学園アイドルマスター"}
        });
        assert_eq!(
            find_string(&payload, &["title", "product_name", "name"]).as_deref(),
            Some("学園アイドルマスター")
        );
        assert_eq!(
            find_string(&payload, &["product_id", "productId"]).as_deref(),
            Some("gakumas")
        );
        assert_eq!(find_string(&payload, &["missing"]), None);
    }
}
