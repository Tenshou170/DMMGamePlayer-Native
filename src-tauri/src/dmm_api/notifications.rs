use super::*;

impl DmmClient {
    /// Notifications from the WebSocket-service host (HTTP fallback).
    /// Requires `service_token`; fetches userinfo first when it is missing.
    pub async fn get_notifications(&mut self) -> Result<Vec<NotificationItem>, String> {
        if self.session.service_token.is_none() {
            let _ = self.fetch_user_info().await;
        }
        let token = self
            .session
            .service_token
            .clone()
            .ok_or("no_service_token")?;

        let url = format!("{}/getLogNotification", WS_API_BASE);
        let resp = self
            .http
            .post(&url)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "token": token }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            return Err(local_error(
                "could_not_get_notifications_http",
                &[("status", resp.status().as_u16().to_string())],
            ));
        }

        // The service returns a bare array in camelCase.
        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let items = res
            .as_array()
            .ok_or_else(|| local_error("could_not_parse_notification_list_response", &[]))?;

        items
            .iter()
            .map(|n| {
                let parse_error = || local_error("could_not_parse_notification_list_response", &[]);
                let id = n["notificationId"].as_u64().ok_or_else(parse_error)?;
                let title = n["msgTitle"].as_str().ok_or_else(parse_error)?.to_string();
                let body = n["messageBody"]
                    .as_str()
                    .ok_or_else(parse_error)?
                    .to_string();
                let is_read = n["isViewed"]
                    .as_bool()
                    .or_else(|| n["isViewed"].as_i64().map(|value| value != 0))
                    .or_else(|| n["isRead"].as_bool())
                    .ok_or_else(parse_error)?;
                Ok(NotificationItem {
                    id,
                    title,
                    body,
                    link: n["htmlLink"].as_str().map(String::from),
                    created_at: n["createdAt"]
                        .as_str()
                        .map(String::from)
                        .or_else(|| n["createdAt"].as_i64().map(|v| v.to_string())),
                    image_url: media_url(n["imageUrl"].as_str()),
                    genre: n["genre"].as_str().map(String::from),
                    is_read,
                })
            })
            .collect()
    }

    /// Read the official notification-genre matrix, including the setting types
    /// used by the official client's per-genre update controls.
    pub async fn get_notification_config(&mut self) -> Result<NotificationConfig, String> {
        if self.session.service_token.is_none() {
            let _ = self.fetch_user_info().await;
        }
        let token = self
            .session
            .service_token
            .clone()
            .ok_or("no_service_token")?;

        let url = format!("{}/getUserWSGenreConfig", WS_API_BASE);
        let resp = self
            .http
            .post(&url)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "token": token }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            return Err(local_error(
                "couldn_t_load_notification_settings_http",
                &[("status", resp.status().as_u16().to_string())],
            ));
        }

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let rows = res["userWSConfigList"]
            .as_array()
            .ok_or_else(|| "could_not_parse_notification_settings_response".to_string())?;
        let items = rows
            .iter()
            .map(|row| {
                let parse_error = || "could_not_parse_notification_settings_response".to_string();
                Ok(NotificationConfigItem {
                    genre: row["genre"].as_str().ok_or_else(parse_error)?.to_string(),
                    label: row["explaintext"]
                        .as_str()
                        .ok_or_else(parse_error)?
                        .to_string(),
                    filter_type: row["filtertype"]
                        .as_str()
                        .ok_or_else(parse_error)?
                        .to_string(),
                    allow_type: row["allowtype"]
                        .as_str()
                        .ok_or_else(parse_error)?
                        .to_string(),
                    message_condition: row["messageCondition"].as_str().map(str::to_string),
                    allowed: row["allowed"].as_i64().ok_or_else(parse_error)?,
                    all_setting: row["allSetting"].as_i64().ok_or_else(parse_error)?,
                    general_setting: row["generalSetting"].as_i64().ok_or_else(parse_error)?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;

        Ok(NotificationConfig { items })
    }

    /// Update one notification genre using the official
    /// `POST /updateUserWSConfig` request shape.
    pub async fn update_notification_config(
        &mut self,
        genre: &str,
        allowed: i64,
    ) -> Result<(), String> {
        let max_allowed = match genre {
            "history" | "preopen" | "release" | "reservedgame" | "news" => 3,
            "monthlypayment" => 1,
            _ => {
                return Err(local_error(
                    "the_notification_setting_or_value_is_invalid",
                    &[],
                ));
            }
        };
        if !(0..=max_allowed).contains(&allowed) {
            return Err(local_error(
                "the_notification_setting_or_value_is_invalid",
                &[],
            ));
        }

        if self.session.service_token.is_none() {
            let _ = self.fetch_user_info().await;
        }
        let token = self
            .session
            .service_token
            .clone()
            .ok_or("no_service_token")?;
        let resp = self
            .http
            .post(format!("{}/updateUserWSConfig", WS_API_BASE))
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({
                "token": token,
                "configList": [{ "genre": genre, "allow": allowed }],
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(local_error(
                "couldn_t_update_notification_settings_http",
                &[("status", resp.status().as_u16().to_string())],
            ));
        }
        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let message = res["message"].as_str().unwrap_or_default();
        if message.is_empty() || message.eq_ignore_ascii_case("System Error") {
            return Err(local_error(
                "could_not_update_notification_settings",
                &[(
                    "detail",
                    if message.is_empty() {
                        "response did not include a message".to_string()
                    } else {
                        message.to_string()
                    },
                )],
            ));
        }
        Ok(())
    }

    /// Opt every notification genre back into its allowed state. This is the
    /// official `/updateUserWSConfig/allowAll` operation and is exposed only
    /// from an explicit settings button.
    pub async fn allow_all_notifications(&mut self) -> Result<(), String> {
        if self.session.service_token.is_none() {
            let _ = self.fetch_user_info().await;
        }
        let token = self
            .session
            .service_token
            .clone()
            .ok_or("no_service_token")?;
        let url = format!("{}/updateUserWSConfig/allowAll", WS_API_BASE);
        let resp = self
            .http
            .post(&url)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "token": token, "allowed": 1 }))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(local_error(
                "couldn_t_update_notification_settings_http",
                &[("status", resp.status().as_u16().to_string())],
            ));
        }
        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["message"].as_str() != Some("All genres were allowed.") {
            return Err(local_error(
                "could_not_update_notification_settings",
                &[(
                    "detail",
                    res["message"]
                        .as_str()
                        .unwrap_or("response did not include a success message")
                        .to_string(),
                )],
            ));
        }
        Ok(())
    }

    /// Mark notifications as read (`POST /updateUserNotification`).
    ///
    /// The official client also has a mass call (`/updateUserNotificationMass`), but over
    /// plain HTTP it answers `{"message":"System Error"}` for every body, while the single
    /// call answers `Updated N records`. One request per id is therefore the working path.
    pub async fn mark_notifications_read(&mut self, ids: &[u64]) -> Result<u32, String> {
        if ids.is_empty() {
            return Ok(0);
        }
        if self.session.service_token.is_none() {
            let _ = self.fetch_user_info().await;
        }
        let token = self
            .session
            .service_token
            .clone()
            .ok_or("no_service_token")?;

        let mut marked = 0;
        for id in ids {
            let resp = self
                .http
                .post(format!("{}/updateUserNotification", WS_API_BASE))
                .header("Client-App", "DMMGamePlayer5")
                .header("Client-version", &self.version)
                .header("User-Agent", &self.user_agent)
                .header("Cookie", "age_check_done=1")
                .json(&serde_json::json!({
                    "action": "VIEWED",
                    "notificationId": id,
                    "token": token,
                }))
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if !resp.status().is_success() {
                return Err(local_error(
                    "couldn_t_mark_notification_as_read_http",
                    &[("status", resp.status().as_u16().to_string())],
                ));
            }
            let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
            let message = res["message"].as_str().unwrap_or_default();
            let updated = message
                .strip_prefix("Updated ")
                .and_then(|rest| rest.split_whitespace().next())
                .filter(|_| message.ends_with(" records"))
                .and_then(|count| count.parse::<u32>().ok())
                .ok_or_else(|| {
                    local_error(
                        "couldn_t_mark_notification_as_read",
                        &[("detail", message.to_string())],
                    )
                })?;
            marked += updated;
        }
        Ok(marked)
    }
}
