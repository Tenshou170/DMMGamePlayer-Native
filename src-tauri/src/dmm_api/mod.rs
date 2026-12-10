use crate::api_error::{ApiError, local_error};

const API_BASE: &str = "https://apidgp-gameplayer.games.dmm.com";
/// Notification/WS service. It answers plain HTTP too, but only with the
/// `service_token` JWT from /v5/userinfo passed as `token` in the body.
const WS_API_BASE: &str = "https://api-wsdgp.games.dmm.com";
const DEFAULT_CLIENT_VERSION: &str = "5.5.29";
/// The official client includes its Electron runtime version in the API User-Agent.
const CLIENT_ELECTRON_VERSION: &str = "45.3.3";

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

        let mut session = UserSession::default();
        let session_file = paths.config_file("session.json");
        if let crate::storage::Loaded::Present(parsed) =
            crate::storage::read_json::<UserSession>(&session_file)
        {
            session = parsed;
        }

        // Dynamic client version handling
        let mut version = DEFAULT_CLIENT_VERSION.to_string();
        let version_file = paths.config_file("version.json");
        if let crate::storage::Loaded::Present(parsed) =
            crate::storage::read_json::<serde_json::Value>(&version_file)
            && let Some(v) = parsed["version"].as_str()
        {
            version = v.to_string();
        }
        let user_agent = format!(
            "DMMGamePlayer5-Win/{} Electron/{}",
            version, CLIENT_ELECTRON_VERSION
        );

        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            "Client-App",
            reqwest::header::HeaderValue::from_static("DMMGamePlayer5"),
        );
        if let Ok(hv) = reqwest::header::HeaderValue::from_str(&version) {
            headers.insert("Client-version", hv);
        }
        if let Ok(hv) = reqwest::header::HeaderValue::from_str(&user_agent) {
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

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .unwrap_or_default();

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

        let resp = self
            .http
            .post(format!("{}{}", API_BASE, endpoint))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|e| ApiError::transport(endpoint, &e))?;

        let status = resp.status().as_u16();
        let res: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ApiError::transport(endpoint, &e))?;

        if res["result_code"].as_i64() == Some(100) {
            return Ok(res["data"].clone());
        }
        Err(ApiError::classify(endpoint, status, &res))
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
