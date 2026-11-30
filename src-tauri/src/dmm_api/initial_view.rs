use super::*;

impl DmmClient {
    pub async fn get_account_startup_page(&self) -> Result<Option<String>, ApiError> {
        let data = self.post_v5("/v5/initview", serde_json::json!({})).await?;
        Ok(parse_account_startup_page(&data).map(str::to_string))
    }

    pub async fn set_account_startup_page(&self, page: &str) -> Result<(), String> {
        let body = account_startup_page_request_body(page)
            .ok_or_else(|| local_error("startup_page_is_not_supported_for_account_sync", &[]))?;
        self.post_v5("/v5/initview/regist", body)
            .await
            .map(|_| ())
            .map_err(String::from)
    }
}

fn parse_account_startup_page(data: &serde_json::Value) -> Option<&'static str> {
    let view_file = data["view_file"]
        .as_str()
        .or_else(|| data["viewFile"].as_str())?;
    match view_file {
        "myGame" => Some("mygames"),
        "store" => Some("store"),
        _ => None,
    }
}

fn account_startup_page_request_body(page: &str) -> Option<serde_json::Value> {
    let (view_file, option_hash) = match page {
        "mygames" => ("myGame", "/myGame"),
        "store" => ("store", "/store"),
        _ => return None,
    };
    Some(serde_json::json!({
        "view_file": view_file,
        "option_hash": option_hash,
    }))
}

#[cfg(test)]
mod tests {
    use super::{account_startup_page_request_body, parse_account_startup_page};
    use serde_json::json;

    #[test]
    fn maps_official_startup_views_to_launcher_pages() {
        assert_eq!(
            parse_account_startup_page(&json!({"viewFile": "myGame"})),
            Some("mygames")
        );
        assert_eq!(
            parse_account_startup_page(&json!({"view_file": "store"})),
            Some("store")
        );
        assert_eq!(
            parse_account_startup_page(&json!({"viewFile": "mission"})),
            None
        );
    }

    #[test]
    fn builds_official_startup_view_registration_bodies() {
        assert_eq!(
            account_startup_page_request_body("mygames"),
            Some(json!({
                "view_file": "myGame",
                "option_hash": "/myGame"
            }))
        );
        assert_eq!(
            account_startup_page_request_body("store"),
            Some(json!({
                "view_file": "store",
                "option_hash": "/store"
            }))
        );
        assert_eq!(account_startup_page_request_body("subscription"), None);
    }
}
