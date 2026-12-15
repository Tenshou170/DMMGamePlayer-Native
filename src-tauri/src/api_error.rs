//! Typed API failures.
//!
//! Before this existed every command returned `Result<T, String>`, so the UI could not tell a
//! dead endpoint (HTTP 404) from an expired session (rc 203), a rejected body (rc 910) or a VPN
//! timeout. All four arrived as opaque text. `ApiError` keeps the distinction and serialises it to
//! the frontend as `{ kind, endpoint, code?, status?, message? }`.

use serde::Serialize;
use std::fmt;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ApiError {
    /// No `actauth` token in the session file.
    NotLoggedIn,
    /// rc 203 — the access token expired; the app must re-authenticate.
    AuthExpired { endpoint: String },
    /// rc 800 — DMM's service gateway is under maintenance.
    Maintenance { endpoint: String },
    /// rc 912 — the spoofed DMM client version is too old for this endpoint.
    ClientVersionOutdated { endpoint: String },
    /// Any other non-100 `result_code` (910 body parse failure, 803 missing context, 999 bad enum…).
    ResultCode {
        endpoint: String,
        code: i64,
        message: Option<String>,
    },
    /// Transport-level HTTP failure, including 404s for paths that do not exist.
    Http { endpoint: String, status: u16 },
    /// Connection refused/timeout/DNS — typically the VPN or the network, not the payload.
    Transport { endpoint: String, message: String },
    /// Response was not JSON.
    Decode { endpoint: String, message: String },
}

impl ApiError {
    pub fn endpoint(&self) -> &str {
        match self {
            ApiError::NotLoggedIn => "session",
            ApiError::AuthExpired { endpoint }
            | ApiError::Maintenance { endpoint }
            | ApiError::ClientVersionOutdated { endpoint }
            | ApiError::ResultCode { endpoint, .. }
            | ApiError::Http { endpoint, .. }
            | ApiError::Transport { endpoint, .. }
            | ApiError::Decode { endpoint, .. } => endpoint,
        }
    }

    /// Build the right variant from a finished HTTP exchange.
    pub fn classify(endpoint: &str, status: u16, body: &serde_json::Value) -> Self {
        if status == 404 {
            return ApiError::Http {
                endpoint: endpoint.to_string(),
                status,
            };
        }

        match body["result_code"].as_i64() {
            Some(100) => ApiError::Http {
                endpoint: endpoint.to_string(),
                status,
            },
            Some(203) => ApiError::AuthExpired {
                endpoint: endpoint.to_string(),
            },
            Some(800) => ApiError::Maintenance {
                endpoint: endpoint.to_string(),
            },
            Some(912) => ApiError::ClientVersionOutdated {
                endpoint: endpoint.to_string(),
            },
            Some(code) => ApiError::ResultCode {
                endpoint: endpoint.to_string(),
                code,
                message: body["error"].as_str().map(String::from),
            },
            None => ApiError::Decode {
                endpoint: endpoint.to_string(),
                message: format!("result_code missing (HTTP {status})"),
            },
        }
    }

    pub fn transport(endpoint: &str, error: &dyn fmt::Display) -> Self {
        ApiError::Transport {
            endpoint: endpoint.to_string(),
            message: error.to_string(),
        }
    }
}

impl fmt::Display for ApiError {
    // Display is reserved for Rust-side diagnostics; commands localize errors through the
    // symbolic catalog keys in `From<ApiError> for String`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::NotLoggedIn => write!(f, "ログインしていません"),
            ApiError::AuthExpired { .. } => {
                write!(
                    f,
                    "セッションの有効期限が切れました。再ログインしてください。"
                )
            }
            ApiError::Maintenance { .. } => write!(
                f,
                "DMMサービスはメンテナンス中です。しばらくしてから再試行してください。"
            ),
            ApiError::ClientVersionOutdated { .. } => {
                write!(f, "The DMM client compatibility version is outdated")
            }
            ApiError::ResultCode {
                endpoint,
                code,
                message,
            } => match message {
                Some(m) => write!(f, "{} が失敗しました (rc {}): {}", endpoint, code, m),
                None => write!(f, "{} が失敗しました (rc {})", endpoint, code),
            },
            ApiError::Http { endpoint, status } => {
                write!(f, "{} が HTTP {} を返しました", endpoint, status)
            }
            ApiError::Transport { endpoint, message } => {
                write!(f, "{} に接続できません: {}", endpoint, message)
            }
            ApiError::Decode { endpoint, message } => {
                write!(f, "{} の応答を解釈できません: {}", endpoint, message)
            }
        }
    }
}

impl std::error::Error for ApiError {}

/// A local (non-HTTP) failure whose text lives in the UI catalog.
///
/// Commands return `Result<T, String>`, so the message travels as a small JSON envelope with a
/// symbolic catalog key and unformatted values. The UI renders it in the active locale.
pub fn local_error(key: &str, vars: &[(&str, String)]) -> String {
    let vars: std::collections::BTreeMap<&str, &String> =
        vars.iter().map(|(name, value)| (*name, value)).collect();
    serde_json::json!({ "localError": { "key": key, "vars": vars } }).to_string()
}

/// Lets the remaining `Result<T, String>` commands keep working during the migration.
///
/// The text is not formatted here: it goes out as the same catalog key and values
/// `formatApiError` uses for typed errors, so converting an `ApiError` to a `String` does not
/// lose the translation.
impl From<ApiError> for String {
    fn from(error: ApiError) -> Self {
        match error {
            ApiError::NotLoggedIn => local_error("not_logged_in", &[]),
            ApiError::AuthExpired { .. } => local_error("your_session_expired_please_sign", &[]),
            ApiError::Maintenance { .. } => local_error("dmm_service_is_under_maintenance", &[]),
            ApiError::ClientVersionOutdated { .. } => {
                local_error("dmm_client_version_is_outdated", &[])
            }
            ApiError::ResultCode {
                endpoint,
                code,
                message: Some(detail),
            } => local_error(
                "failed_rc_2",
                &[
                    ("endpoint", endpoint),
                    ("code", code.to_string()),
                    ("detail", detail),
                ],
            ),
            ApiError::ResultCode {
                endpoint,
                code,
                message: None,
            } => local_error(
                "failed_rc",
                &[("endpoint", endpoint), ("code", code.to_string())],
            ),
            ApiError::Http { endpoint, status } => local_error(
                "returned_http",
                &[("endpoint", endpoint), ("status", status.to_string())],
            ),
            ApiError::Transport { endpoint, message } => local_error(
                "can_t_reach",
                &[("endpoint", endpoint), ("detail", message)],
            ),
            ApiError::Decode { endpoint, message } => local_error(
                "couldn_t_parse_the_response",
                &[("endpoint", endpoint), ("detail", message)],
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    //! The UI (`localErrorText` in `lib/api.ts`) reads exactly this shape, so the envelope is a
    //! contract: a key, its values, and nothing else.
    use super::*;

    fn envelope(text: &str) -> serde_json::Value {
        serde_json::from_str(text).expect("local errors are JSON")
    }

    #[test]
    fn local_error_keeps_the_key_and_values() {
        let text = local_error(
            "could_not_open_the_folder",
            &[("detail", "boom".to_string())],
        );
        let parsed = envelope(&text);
        assert_eq!(parsed["localError"]["key"], "could_not_open_the_folder");
        assert_eq!(parsed["localError"]["vars"]["detail"], "boom");
    }

    #[test]
    fn api_errors_become_envelopes_instead_of_formatted_text() {
        let text: String = ApiError::Http {
            endpoint: "/v5/mygames".to_string(),
            status: 500,
        }
        .into();
        let parsed = envelope(&text);
        assert_eq!(parsed["localError"]["key"], "returned_http");
        assert_eq!(parsed["localError"]["vars"]["endpoint"], "/v5/mygames");
        assert_eq!(parsed["localError"]["vars"]["status"], "500");
    }

    #[test]
    fn maintenance_result_code_is_classified_separately() {
        let error =
            ApiError::classify("/v5/mygames", 500, &serde_json::json!({"result_code": 800}));
        assert!(matches!(error, ApiError::Maintenance { .. }));
    }

    #[test]
    fn outdated_client_version_is_classified_separately() {
        let error =
            ApiError::classify("/v5/mygames", 200, &serde_json::json!({"result_code": 912}));
        assert!(matches!(error, ApiError::ClientVersionOutdated { .. }));
        let text: String = error.into();
        assert_eq!(
            envelope(&text)["localError"]["key"],
            "dmm_client_version_is_outdated"
        );
    }

    #[test]
    fn maintenance_error_uses_a_symbolic_locale_key() {
        let text: String = ApiError::Maintenance {
            endpoint: "/v5/mygames".to_string(),
        }
        .into();
        assert_eq!(
            envelope(&text)["localError"]["key"],
            "dmm_service_is_under_maintenance"
        );
    }
}
