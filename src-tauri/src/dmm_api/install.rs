use super::*;

impl DmmClient {
    pub async fn get_install_info(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<InstallInfo, String> {
        let mut res = self.post_install_info(product_id, game_type).await?;

        // rc 314 = the title is not in マイゲーム yet. The official client's store button
        // carries the `addMyGame` action for exactly this case, so a free title is added
        // first and install info is requested once more. Only an explicit download click
        // reaches here, so this stays a user-initiated mutation.
        if res["result_code"].as_i64() == Some(314) {
            self.add_store_game_to_mygame(product_id, game_type).await?;
            res = self.post_install_info(product_id, game_type).await?;
        }

        if res["result_code"].as_i64() != Some(100) {
            if res["result_code"].as_i64() == Some(314) {
                return Err(
                    "this_game_is_not_in_my_games_get_it_for_free_from_the_store_then_try_again"
                        .to_string(),
                );
            }
            if res["result_code"].as_i64() == Some(308) {
                return Err("this_game_s_terms_of_service_have_to_be_accepted_first_accept_them_on_the_download_screen".to_string());
            }
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_install_information")
                .to_string());
        }

        let data = &res["data"];
        Ok(InstallInfo {
            product_id: product_id.to_string(),
            title: data["title"].as_str().unwrap_or_default().to_string(),
            install_dir: data["install_dir"]
                .as_str()
                .unwrap_or(product_id)
                .to_string(),
            latest_version: data["latest_version"]
                .as_str()
                .unwrap_or("1.0.0")
                .to_string(),
            file_list_url: data["file_list_url"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            sign: data["sign"].as_str().unwrap_or_default().to_string(),
        })
    }

    pub async fn get_file_list_info(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<FileListInfo, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let endpoint = Self::file_list_endpoint(game_type);
        let url = format!("{API_BASE}{endpoint}");
        let body = file_list_request_body(product_id, game_type);
        let response = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        let status = response.status().as_u16();
        let result: serde_json::Value = response.json().await.map_err(|error| error.to_string())?;
        if !(200..300).contains(&status) || result["result_code"].as_i64() != Some(100) {
            return Err(ApiError::classify(endpoint, status, &result).into());
        }

        parse_file_list_info(&result["data"])
    }

    /// Raw `/v5/r2/install/{cl,pkg}` call; `get_install_info` decides what a rc means.
    async fn post_install_info(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<serde_json::Value, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let endpoint = if game_type == "GMAIN" || game_type == "AMAIN" {
            "/v5/r2/install/pkg"
        } else {
            "/v5/r2/install/cl"
        };
        let url = format!("{}{}", API_BASE, endpoint);

        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": game_type,
            "game_os": "win",
            "mac_address": self.device.mac_address,
            "hdd_serial": self.device.hdd_serial,
            "motherboard": self.device.motherboard,
            "user_os": "win"
        });

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        resp.json().await.map_err(|e| e.to_string())
    }

    fn file_list_endpoint(game_type: &str) -> &'static str {
        if game_type == "GMAIN" || game_type == "AMAIN" {
            "/v5/r2/filelist/pkg"
        } else {
            "/v5/r2/filelist/cl"
        }
    }

    pub async fn get_manifest(&self, file_list_url: &str) -> Result<ManifestData, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}{}", API_BASE, file_list_url);

        let resp = self
            .http
            .get(&url)
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_file_manifest")
                .to_string());
        }

        let domain = res["data"]["domain"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let mut file_list = Vec::new();

        if let Some(files) = res["data"]["file_list"].as_array() {
            for f in files {
                file_list.push(ManifestFile {
                    path: f["path"].as_str().unwrap_or_default().to_string(),
                    local_path: f["local_path"].as_str().unwrap_or_default().to_string(),
                    size: f["size"].as_u64().unwrap_or(0),
                    hash: f["hash"].as_str().unwrap_or_default().to_string(),
                    check_hash_flg: f["check_hash_flg"].as_bool().unwrap_or(true),
                    force_delete_flg: f["force_delete_flg"].as_bool().unwrap_or(false),
                });
            }
        }

        Ok(ManifestData { domain, file_list })
    }

    pub async fn launch_game(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<LaunchResult, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let endpoint = if game_type == "GMAIN" || game_type == "AMAIN" {
            "/v5/r2/launch/pkg"
        } else {
            "/v5/r2/launch/cl"
        };
        let url = format!("{}{}", API_BASE, endpoint);

        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": game_type,
            "game_os": "win",
            "launch_type": "LIB",
            "mac_address": self.device.mac_address,
            "hdd_serial": self.device.hdd_serial,
            "motherboard": self.device.motherboard,
            "user_os": "win"
        });

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("launch_authorization_failed")
                .to_string());
        }

        let data = &res["data"];
        Ok(LaunchResult {
            product_id: product_id.to_string(),
            title: data["title"].as_str().map(String::from),
            exec_file_name: data["exec_file_name"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            execute_args: data["execute_args"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            drm_auth_token: data["drm_auth_token"].as_str().map(String::from),
            latest_version: data["latest_version"].as_str().map(String::from),
        })
    }
}

fn file_list_request_body(product_id: &str, game_type: &str) -> serde_json::Value {
    serde_json::json!({
        "product_id": product_id,
        "game_type": game_type,
        "game_os": "win"
    })
}

fn parse_file_list_info(data: &serde_json::Value) -> Result<FileListInfo, String> {
    let file_list_url = data["file_list_url"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| local_error("could_not_get_the_file_list_information", &[]))?
        .to_string();
    let sign = data["sign"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| local_error("could_not_get_the_file_list_information", &[]))?
        .to_string();
    Ok(FileListInfo {
        file_list_url,
        sign,
    })
}

#[cfg(test)]
mod tests {
    use super::{DmmClient, file_list_request_body, parse_file_list_info};
    use serde_json::json;

    #[test]
    fn selects_package_file_list_for_package_games() {
        assert_eq!(
            DmmClient::file_list_endpoint("GMAIN"),
            "/v5/r2/filelist/pkg"
        );
        assert_eq!(
            DmmClient::file_list_endpoint("AMAIN"),
            "/v5/r2/filelist/pkg"
        );
    }

    #[test]
    fn selects_client_file_list_for_other_games() {
        assert_eq!(DmmClient::file_list_endpoint("DMM"), "/v5/r2/filelist/cl");
        assert_eq!(DmmClient::file_list_endpoint(""), "/v5/r2/filelist/cl");
    }

    #[test]
    fn file_list_request_uses_official_fields() {
        assert_eq!(
            file_list_request_body("game-1", "GCL"),
            json!({
                "product_id": "game-1",
                "game_type": "GCL",
                "game_os": "win"
            })
        );
    }

    #[test]
    fn file_list_info_requires_url_and_signature() {
        let parsed = parse_file_list_info(&json!({
            "file_list_url": "/file-list",
            "sign": "signed-cookie"
        }))
        .unwrap();
        assert_eq!(parsed.file_list_url, "/file-list");
        assert_eq!(parsed.sign, "signed-cookie");
        assert!(parse_file_list_info(&json!({"file_list_url": "/file-list"})).is_err());
    }
}
