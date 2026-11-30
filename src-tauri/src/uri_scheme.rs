use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedDmmUri {
    pub raw_uri: String,
    pub action: String, // "play", "detail", "login", "open_url", "mission", "unknown"
    pub product_id: Option<String>,
    pub game_type: Option<String>,
    pub is_adult: bool,
    pub floor_type: Option<String>,
    pub auth_code: Option<String>,
    pub target_url: Option<String>,
}

pub struct UriSchemeHandler;

impl UriSchemeHandler {
    pub fn parse(uri: &str) -> Option<ParsedDmmUri> {
        let trimmed = uri.trim();
        if !trimmed.starts_with("dmmgameplayer://") {
            return None;
        }

        let without_proto = &trimmed["dmmgameplayer://".len()..];

        // 1. Notification / external link redirection
        // dmmgameplayer://open/notification/url?value=<url>
        if let Some(target_encoded) = without_proto.strip_prefix("open/notification/url?value=") {
            let target_url = percent_decode(target_encoded);
            return Some(ParsedDmmUri {
                raw_uri: trimmed.to_string(),
                action: "open_url".to_string(),
                product_id: None,
                game_type: None,
                is_adult: false,
                floor_type: None,
                auth_code: None,
                target_url: Some(target_url),
            });
        }

        // 2. Play game scheme
        // dmmgameplayer://play/<game_type>/<product_id>/<cl|main|emulator>/<win|mac>
        if without_proto.starts_with("play/") {
            let parts: Vec<&str> = without_proto.split('/').collect();
            if parts.len() >= 3 {
                let game_type = parts[1].to_uppercase();
                let product_id = parts[2].split('?').next().unwrap_or(parts[2]).to_string();
                let is_adult = game_type.starts_with('A');

                return Some(ParsedDmmUri {
                    raw_uri: trimmed.to_string(),
                    action: "play".to_string(),
                    product_id: Some(product_id),
                    game_type: Some(game_type),
                    is_adult,
                    floor_type: None,
                    auth_code: None,
                    target_url: None,
                });
            }
        }

        // 3. Store / game detail scheme
        // dmmgameplayer://detail/<free|paid|premium>/<general|adult>/<product_id>
        if without_proto.starts_with("detail/") {
            let parts: Vec<&str> = without_proto.split('/').collect();
            if parts.len() >= 4 {
                let floor_type = parts[1].to_string();
                let domain = parts[2].to_lowercase();
                let product_id = parts[3].split('?').next().unwrap_or(parts[3]).to_string();
                let is_adult = domain == "adult";

                return Some(ParsedDmmUri {
                    raw_uri: trimmed.to_string(),
                    action: "detail".to_string(),
                    product_id: Some(product_id),
                    game_type: None,
                    is_adult,
                    floor_type: Some(floor_type),
                    auth_code: None,
                    target_url: None,
                });
            }
        }

        // 4. Mission list page
        // dmmgameplayer://view/page/mission/list
        if without_proto.starts_with("view/page/mission/list") {
            let is_adult = trimmed.contains("isAdult=true");
            return Some(ParsedDmmUri {
                raw_uri: trimmed.to_string(),
                action: "mission".to_string(),
                product_id: None,
                game_type: None,
                is_adult,
                floor_type: None,
                auth_code: None,
                target_url: None,
            });
        }

        // 5. Login OAuth callback
        // dmmgameplayer://view/page?code=<code...>
        if without_proto.starts_with("view/page") && trimmed.contains("code=") {
            let code = trimmed
                .split("code=")
                .nth(1)
                .and_then(|c| c.split('&').next())
                .unwrap_or_default()
                .to_string();

            return Some(ParsedDmmUri {
                raw_uri: trimmed.to_string(),
                action: "login".to_string(),
                product_id: None,
                game_type: None,
                is_adult: false,
                floor_type: None,
                auth_code: if code.is_empty() { None } else { Some(code) },
                target_url: None,
            });
        }

        // 6. Legacy format: dmmgameplayer://<product_id>/(cl|main|emulator)/(general|adult)
        let parts: Vec<&str> = without_proto.split('/').collect();
        if parts.len() >= 3
            && !without_proto.starts_with("view/")
            && !without_proto.starts_with("open/")
        {
            let product_id = parts[0].to_string();
            let domain = parts[2].to_lowercase();
            let is_adult = domain == "adult";

            return Some(ParsedDmmUri {
                raw_uri: trimmed.to_string(),
                action: "detail".to_string(),
                product_id: Some(product_id),
                game_type: None,
                is_adult,
                floor_type: None,
                auth_code: None,
                target_url: None,
            });
        }

        Some(ParsedDmmUri {
            raw_uri: trimmed.to_string(),
            action: "unknown".to_string(),
            product_id: None,
            game_type: None,
            is_adult: false,
            floor_type: None,
            auth_code: None,
            target_url: None,
        })
    }
}

fn percent_decode(input: &str) -> String {
    let mut bytes = Vec::new();
    let mut chars = input.bytes().peekable();
    while let Some(b) = chars.next() {
        if b == b'%' {
            if let (Some(h1), Some(h2)) = (chars.next(), chars.next()) {
                let hex_str = [h1, h2];
                if let Ok(s) = std::str::from_utf8(&hex_str)
                    && let Ok(val) = u8::from_str_radix(s, 16)
                {
                    bytes.push(val);
                    continue;
                }
                bytes.push(b'%');
                bytes.push(h1);
                bytes.push(h2);
            } else {
                bytes.push(b'%');
            }
        } else if b == b'+' {
            bytes.push(b' ');
        } else {
            bytes.push(b);
        }
    }
    String::from_utf8_lossy(&bytes).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_play_uri() {
        let uri = "dmmgameplayer://play/GCL/umamusume/cl/win";
        let parsed = UriSchemeHandler::parse(uri).expect("Should parse");
        assert_eq!(parsed.action, "play");
        assert_eq!(parsed.product_id.as_deref(), Some("umamusume"));
        assert_eq!(parsed.game_type.as_deref(), Some("GCL"));
        assert!(!parsed.is_adult);
    }

    /// The shape a generated shortcut uses for an adult title.
    #[test]
    fn test_parse_adult_play_uri() {
        let parsed = UriSchemeHandler::parse("dmmgameplayer://play/ACL/girlscreation_r/cl/win")
            .expect("Should parse");
        assert_eq!(parsed.action, "play");
        assert_eq!(parsed.product_id.as_deref(), Some("girlscreation_r"));
        assert_eq!(parsed.game_type.as_deref(), Some("ACL"));
        assert!(parsed.is_adult);
    }

    #[test]
    fn test_parse_detail_uri() {
        let uri = "dmmgameplayer://detail/free/general/umamusume";
        let parsed = UriSchemeHandler::parse(uri).expect("Should parse");
        assert_eq!(parsed.action, "detail");
        assert_eq!(parsed.product_id.as_deref(), Some("umamusume"));
        assert_eq!(parsed.floor_type.as_deref(), Some("free"));
        assert!(!parsed.is_adult);
    }

    #[test]
    fn test_parse_detail_adult_uri() {
        let uri = "dmmgameplayer://detail/paid/adult/sample_game";
        let parsed = UriSchemeHandler::parse(uri).expect("Should parse");
        assert_eq!(parsed.action, "detail");
        assert_eq!(parsed.product_id.as_deref(), Some("sample_game"));
        assert_eq!(parsed.floor_type.as_deref(), Some("paid"));
        assert!(parsed.is_adult);
    }

    #[test]
    fn test_parse_open_notification_url() {
        let uri =
            "dmmgameplayer://open/notification/url?value=https%3A%2F%2Fgames.dmm.com%2Fcp%2Finfo";
        let parsed = UriSchemeHandler::parse(uri).expect("Should parse");
        assert_eq!(parsed.action, "open_url");
        assert_eq!(
            parsed.target_url.as_deref(),
            Some("https://games.dmm.com/cp/info")
        );
    }

    #[test]
    fn test_parse_login_callback() {
        let uri = "dmmgameplayer://view/page?code=auth_token_code_sample123456";
        let parsed = UriSchemeHandler::parse(uri).expect("Should parse");
        assert_eq!(parsed.action, "login");
        assert_eq!(
            parsed.auth_code.as_deref(),
            Some("auth_token_code_sample123456")
        );
    }

    #[test]
    fn test_parse_legacy_uri() {
        let uri = "dmmgameplayer://flowerknights/cl/general";
        let parsed = UriSchemeHandler::parse(uri).expect("Should parse");
        assert_eq!(parsed.action, "detail");
        assert_eq!(parsed.product_id.as_deref(), Some("flowerknights"));
        assert!(!parsed.is_adult);
    }
}
