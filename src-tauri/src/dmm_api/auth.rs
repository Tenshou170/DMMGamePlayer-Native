use super::*;

impl DmmClient {
    pub async fn get_login_url(&self) -> Result<String, String> {
        let url = format!("{}/v5/auth/login/url", API_BASE);
        let body = serde_json::json!({ "prompt": "" });

        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() == Some(100)
            && let Some(target_url) = res["data"]["url"].as_str()
        {
            return Ok(target_url.to_string());
        }
        Err(res["error"]
            .as_str()
            .unwrap_or("Failed to get login URL")
            .to_string())
    }

    pub async fn issue_token(&mut self, code: &str) -> Result<String, String> {
        let url = format!("{}/v5/auth/accesstoken/issue", API_BASE);
        let body = serde_json::json!({ "code": code });

        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() == Some(100)
            && let Some(token) = res["data"]["access_token"].as_str()
        {
            self.session.access_token = Some(token.to_string());
            self.save_session()?;
            let _ = self.fetch_user_info().await;
            let _ = self.record_login().await;
            return Ok(token.to_string());
        }
        Err(res["error"]
            .as_str()
            .unwrap_or("Failed to issue access token")
            .to_string())
    }

    pub async fn check_token(&mut self) -> bool {
        let Some(token) = self.session.access_token.clone() else {
            return false;
        };
        let url = format!("{}/v5/auth/accesstoken/check", API_BASE);
        let resp = self
            .http
            .post(&url)
            .header("actauth", &token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "access_token": token }))
            .send()
            .await;
        if let Ok(r) = resp
            && let Ok(res) = r.json::<serde_json::Value>().await
        {
            if res["result_code"].as_i64() == Some(100) {
                let valid = res["data"]["result"].as_bool().unwrap_or(false);
                if valid {
                    let _ = self.fetch_user_info().await;
                }
                return valid;
            }
            return false;
        }
        self.fetch_user_info().await.is_ok()
    }

    pub async fn fetch_user_info(&mut self) -> Result<UserSession, String> {
        let token = self.session.access_token.as_ref().ok_or("Not logged in")?;
        let url = format!("{}/v5/userinfo", API_BASE);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() == Some(100) {
            let data = &res["data"];
            self.session.user_id = data["open_id"].as_str().map(String::from);
            self.session.email = data["email"].as_str().map(String::from);
            self.session.point = data["point"].as_u64();
            self.session.chip = data["chip"].as_u64();

            if let Some(profile) = data.get("profile") {
                self.session.nickname = profile["nickname"].as_str().map(String::from);
                self.session.games_id = profile["dmm_games_id"].as_str().map(String::from);
                self.session.avatar_image_url = media_url(profile["avatar_image"].as_str());
            }
            if self.session.nickname.is_none() {
                self.session.nickname = data["nickname"].as_str().map(String::from);
            }

            self.session.service_token = data["service_token"].as_str().map(String::from);
            self.session.is_store_start_to_adult =
                data["is_store_start_to_adult"].as_bool().unwrap_or(false);
            self.session.is_profile_registered =
                data["is_profile_registered"].as_bool().unwrap_or(false);
            self.session.is_allow_banner_popup =
                data["is_allow_banner_popup"].as_bool().unwrap_or(false);
            self.session.is_allow_background_process = data["is_allow_background_process"]
                .as_bool()
                .unwrap_or(false);
            self.session.is_allow_minimize_on_launch = data["is_allow_minimize_on_launch"]
                .as_bool()
                .unwrap_or(false);
            self.session.is_device_authentication_all = data["is_device_authentication_all"]
                .as_bool()
                .unwrap_or(false);
            self.save_session()?;
            return Ok(self.session.clone());
        }
        Err(res["error"]
            .as_str()
            .unwrap_or("Failed to get user info")
            .to_string())
    }

    /// Report a completed sign-in (`POST /v5/loginrecord`), matching the official client.
    pub async fn record_login(&self) -> Result<(), String> {
        let body = serde_json::json!({
            "mac_address": self.device.mac_address,
            "hdd_serial": self.device.hdd_serial,
            "motherboard": self.device.motherboard,
            "user_os": self.device.user_os,
        });
        self.post_v5("/v5/loginrecord", body)
            .await
            .map(|_| ())
            .map_err(String::from)
    }

    pub async fn logout(&mut self) -> Result<(), String> {
        if let Some(token) = &self.session.access_token {
            let url = format!("{}/v5/auth/logout", API_BASE);
            let _ = self.http.post(&url).header("actauth", token).send().await;
        }
        self.session = UserSession::default();
        self.save_session()
    }
}
