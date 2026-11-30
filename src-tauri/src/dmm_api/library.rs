use super::*;

impl DmmClient {
    pub async fn get_my_games(&self) -> Result<Vec<GameItem>, ApiError> {
        let data = self
            .post_v5("/v5/mygames", serde_json::json!({ "user_os": "win" }))
            .await?;

        let mut list = Vec::new();
        if let Some(items) = data.as_array() {
            for item in items {
                let p_id = item["product_id"].as_str().unwrap_or_default().to_string();
                let title = item["title"].as_str().unwrap_or_default().to_string();
                let title_ruby = item["title_ruby"].as_str().map(String::from);
                let game_type = item["type"].as_str().unwrap_or("GCL").to_string();
                let package_image_url = media_url(item["package_image_url"].as_str());
                let is_adult = game_type.starts_with('A');
                let is_favorite = item["is_favorite"].as_bool();
                let is_download_game = item["is_game_requires_install"].as_bool().unwrap_or(true);
                let target_os_display = item["target_os_display"].as_str().map(String::from);

                list.push(GameItem {
                    product_id: p_id,
                    title,
                    title_ruby,
                    game_type,
                    package_image_url,
                    is_adult,
                    is_favorite,
                    is_download_game,
                    target_os_display,
                    last_played: item["last_played"].as_str().map(String::from),
                    last_played_text: item["latest_playing_relative_text"]
                        .as_str()
                        .map(String::from),
                    is_new_release: item["is_new_release"].as_bool().unwrap_or(false),
                    is_pre_registered: item["is_pre_registered"].as_bool().unwrap_or(false),
                    is_subscription: item["is_subsc"].as_bool().unwrap_or(false),
                    total_play_time: item["total_play_time"].as_u64().unwrap_or(0),
                    expiration_at: item["expiration_at"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(String::from),
                    is_expiration_for_play: item["is_expiration_for_play"]
                        .as_bool()
                        .unwrap_or(false),
                });
            }
        }
        Ok(list)
    }

    /// Browser (non-install) games owned by the account.
    pub async fn get_my_browser_games(&self) -> Result<Vec<BrowserGame>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mybrowsergames", API_BASE);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "user_os": "win" }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_browser_games")
                .to_string());
        }

        Ok(res["data"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|i| {
                        let game_type = i["type"].as_str().map(String::from);
                        let is_adult = game_type
                            .as_deref()
                            .map(|t| t.starts_with('A'))
                            .unwrap_or(false);
                        BrowserGame {
                            product_id: i["product_id"].as_str().unwrap_or_default().to_string(),
                            title: i["title"].as_str().unwrap_or_default().to_string(),
                            image_url: media_url(
                                i["image_url"]
                                    .as_str()
                                    .or_else(|| i["package_image_url"].as_str()),
                            ),
                            game_type,
                            is_adult,
                            last_played: i["last_played"].as_str().map(String::from),
                            last_played_text: i["latest_playing_relative_text"]
                                .as_str()
                                .map(String::from),
                            is_favorite: i["is_favorite"].as_bool().unwrap_or(false),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Resolve a browser game's direct play URL (POST /v5/launch/browsergame).
    pub async fn launch_browser_game(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<String, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/launch/browsergame", API_BASE);
        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": game_type,
            "game_os": "win",
            "user_os": "win",
        });

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_browser_game_s_launch_url")
                .to_string());
        }

        res["data"]["launch_url"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| "launch_url_was_not_found".to_string())
    }

    /// Games removed from the library (POST /v5/mygames/deleted).
    pub async fn get_deleted_games(&self) -> Result<Vec<DeletedGame>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mygames/deleted", API_BASE);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "user_os": "win" }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_deleted_games")
                .to_string());
        }

        Ok(res["data"]["my_game_deleted_list"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|i| DeletedGame {
                        product_id: i["product_id"].as_str().unwrap_or_default().to_string(),
                        title: i["title"].as_str().unwrap_or_default().to_string(),
                        image_url: media_url(
                            i["package_image_url"]
                                .as_str()
                                .or_else(|| i["image_url"].as_str()),
                        ),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Restore a previously removed game (POST /v5/mygame/restore).
    pub async fn restore_game(&self, product_id: &str) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mygame/restore", API_BASE);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "product_id": product_id, "user_os": "win" }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_restore_the_game")
                .to_string());
        }
        Ok(())
    }

    /// Pin / hide a game in マイゲーム (POST /v5/mygame/favorite, /v5/mygame/viewflag).
    pub async fn set_game_favorite(
        &self,
        product_id: &str,
        game_type: &str,
        is_favorite: bool,
    ) -> Result<(), String> {
        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": game_type,
            "is_favorite": is_favorite,
        });
        self.my_game_flag_call("favorite", body, "could_not_pin_the_game")
            .await
    }

    pub async fn set_game_visibility(
        &self,
        product_id: &str,
        game_type: &str,
        game_os: &str,
        is_view: bool,
    ) -> Result<(), String> {
        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": game_type,
            "game_os": game_os,
            "is_view": is_view,
        });
        self.my_game_flag_call("viewflag", body, "could_not_update_the_visibility_setting")
            .await
    }

    /// マイゲームから削除 (POST /v5/mygame/remove) — the game stays restorable.
    pub async fn remove_from_mygames(
        &self,
        product_id: &str,
        game_type: &str,
        game_os: &str,
    ) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mygame/remove", API_BASE);
        let body = serde_json::json!({
            "my_games": [{
                "product_id": product_id,
                "game_type": game_type,
                "game_os": game_os,
            }],
        });

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_remove_the_game_from_my_games")
                .to_string());
        }
        Ok(())
    }

    /// Resend a game's serial code using the official client payload.
    pub async fn resend_serial(
        &self,
        product_id: &str,
        game_type: &str,
        game_os: &str,
    ) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let response = self
            .http
            .post(format!("{API_BASE}/v5/serial/resend"))
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({
                "gameOs": game_os,
                "gameType": game_type,
                "productId": product_id,
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let result: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
        let code = result["result_code"].as_i64().unwrap_or_default();
        if code != 100 || result["data"]["result"].as_bool() != Some(true) {
            return Err(local_error(
                "could_not_resend_the_serial_code_rc",
                &[("code", code.to_string())],
            ));
        }
        Ok(())
    }

    async fn my_game_flag_call(
        &self,
        path: &str,
        body: serde_json::Value,
        error_text: &str,
    ) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mygame/{}", API_BASE, path);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"].as_str().unwrap_or(error_text).to_string());
        }
        Ok(())
    }

    /// Installed-vs-latest versions for every owned download game
    /// (POST /v5/mygame/updateinfos).
    pub async fn get_mygame_update_infos(&self) -> Result<Vec<UpdateInfo>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mygame/updateinfos", API_BASE);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "user_os": "win" }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_update_information")
                .to_string());
        }

        Ok(res["data"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|i| UpdateInfo {
                        product_id: i["product_id"].as_str().unwrap_or_default().to_string(),
                        game_type: i["game_type"].as_str().unwrap_or("GCL").to_string(),
                        latest_version: i["latest_version"]
                            .as_str()
                            .unwrap_or_default()
                            .to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }
}
