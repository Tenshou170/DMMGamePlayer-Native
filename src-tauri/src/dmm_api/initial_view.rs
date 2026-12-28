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

    /// Server-provided list of allowed startup views (`POST /v5/initviews/viewable`).
    #[allow(dead_code)]
    pub async fn get_viewable_init_views(&self) -> Result<Vec<String>, ApiError> {
        let data = self
            .post_v5("/v5/initviews/viewable", serde_json::json!({}))
            .await?;
        Ok(parse_viewable_init_views(&data))
    }
}

fn parse_viewable_init_views(data: &serde_json::Value) -> Vec<String> {
    data["view_files"]
        .as_array()
        .or_else(|| data["viewFiles"].as_array())
        .or_else(|| data.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    item.as_str()
                        .or_else(|| item["view_file"].as_str())
                        .or_else(|| item["viewFile"].as_str())
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default()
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
    use super::{
        account_startup_page_request_body, parse_account_startup_page, parse_viewable_init_views,
    };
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

    #[test]
    fn parses_viewable_init_views_shapes() {
        assert_eq!(
            parse_viewable_init_views(&json!({"view_files": ["myGame", "store"]})),
            vec!["myGame", "store"]
        );
        assert_eq!(
            parse_viewable_init_views(&json!([{"viewFile": "myGame"}, {"view_file": "store"}])),
            vec!["myGame", "store"]
        );
    }
}
