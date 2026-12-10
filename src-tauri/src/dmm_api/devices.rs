use super::*;

impl DmmClient {
    /// Authorised devices for this account (POST /v5/hardwarelist).
    pub async fn get_hardware_list(&self) -> Result<HardwareList, String> {
        let data = self
            .post_v5("/v5/hardwarelist", serde_json::json!({}))
            .await
            .map_err(|error| error.to_string())?;
        let hardwares = match data.get("hardwares") {
            Some(serde_json::Value::Null) => Vec::new(),
            Some(serde_json::Value::Array(items)) => items
                .iter()
                .filter(|item| {
                    item["is_device_authenticated"]
                        .as_bool()
                        .or_else(|| item["isDeviceAuthenticated"].as_bool())
                        .or_else(|| {
                            item["is_device_authenticated"]
                                .as_i64()
                                .map(|value| value != 0)
                        })
                        .or_else(|| {
                            item["isDeviceAuthenticated"]
                                .as_i64()
                                .map(|value| value != 0)
                        })
                        == Some(true)
                })
                .map(|item| {
                    let parse_error = || local_error("could_not_get_the_device_list", &[]);
                    let id = item["hardware_manage_id"]
                        .as_str()
                        .or_else(|| item["hardwareManageId"].as_str())
                        .map(str::to_string)
                        .or_else(|| {
                            item["hardware_manage_id"]
                                .as_u64()
                                .or_else(|| item["hardwareManageId"].as_u64())
                                .map(|value| value.to_string())
                        })
                        .ok_or_else(parse_error)?;
                    Ok(HardwareInfo {
                        id,
                        name: item["hardware_name"]
                            .as_str()
                            .or_else(|| item["hardwareName"].as_str())
                            .unwrap_or_default()
                            .to_string(),
                        is_authenticated: true,
                        registered_at: item["login_date"]
                            .as_str()
                            .or_else(|| item["loginDate"].as_str())
                            .map(String::from),
                        ip: item["ip"].as_str().map(String::from),
                        place: item["place"].as_str().map(String::from),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?,
            _ => return Err(local_error("could_not_get_the_device_list", &[])),
        };
        let device_auth_limit_num = data["device_auth_limit_num"]
            .as_u64()
            .ok_or_else(|| local_error("could_not_get_the_device_list", &[]))?;
        Ok(HardwareList {
            device_auth_limit_num,
            hardwares,
        })
    }

    pub async fn send_hardware_auth_code(&self) -> Result<(), String> {
        if self.session.email.as_deref().is_none_or(str::is_empty) {
            return Err(local_error("could_not_read_the_account_email_address", &[]));
        }
        self.post_v5(
            "/v5/hardwarecode",
            serde_json::Value::Object(self.device_fingerprint_body()),
        )
        .await
        .map_err(|error| error.to_string())?;
        Ok(())
    }

    pub async fn register_hardware(
        &self,
        hardware_name: &str,
        auth_code: &str,
    ) -> Result<(), String> {
        let hardware_name = hardware_name.trim();
        let auth_code = auth_code.trim();
        if hardware_name.is_empty() || auth_code.is_empty() {
            return Err(local_error(
                "enter_a_device_name_and_authorization_code",
                &[],
            ));
        }
        let mut body = self.device_fingerprint_body();
        body.insert(
            "hardwareName".to_string(),
            serde_json::Value::String(hardware_name.to_string()),
        );
        body.insert(
            "authCode".to_string(),
            serde_json::Value::String(auth_code.to_string()),
        );
        self.post_v5("/v5/hardwareconf", serde_json::Value::Object(body))
            .await
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    pub async fn reject_hardware(&self, hardware_manage_id: &str) -> Result<(), String> {
        if hardware_manage_id.trim().is_empty() {
            return Err(local_error("could_not_read_the_device_information", &[]));
        }
        self.post_v5(
            "/v5/hardwarereject",
            serde_json::json!({ "hardwareManageId": hardware_manage_id }),
        )
        .await
        .map_err(|error| error.to_string())?;
        Ok(())
    }

    pub async fn update_device_authentication_setting(
        &mut self,
        enabled: bool,
    ) -> Result<(), String> {
        let is_store_start_to_adult = self.session.is_store_start_to_adult;
        let is_allow_minimize_on_launch = self.session.is_allow_minimize_on_launch;
        let is_allow_background_process = self.session.is_allow_background_process;
        self.update_user_settings(
            enabled,
            is_store_start_to_adult,
            is_allow_minimize_on_launch,
            is_allow_background_process,
        )
        .await?;
        self.session.is_device_authentication_all = enabled;
        self.save_session()?;
        Ok(())
    }

    pub async fn update_store_start_to_adult(&mut self, enabled: bool) -> Result<(), String> {
        let is_device_authentication_all = self.session.is_device_authentication_all;
        let is_allow_minimize_on_launch = self.session.is_allow_minimize_on_launch;
        let is_allow_background_process = self.session.is_allow_background_process;
        self.update_user_settings(
            is_device_authentication_all,
            enabled,
            is_allow_minimize_on_launch,
            is_allow_background_process,
        )
        .await?;
        self.session.is_store_start_to_adult = enabled;
        self.save_session()?;
        Ok(())
    }

    pub async fn update_allow_minimize_on_launch(&mut self, enabled: bool) -> Result<(), String> {
        let is_device_authentication_all = self.session.is_device_authentication_all;
        let is_store_start_to_adult = self.session.is_store_start_to_adult;
        let is_allow_background_process = self.session.is_allow_background_process;
        self.update_user_settings(
            is_device_authentication_all,
            is_store_start_to_adult,
            enabled,
            is_allow_background_process,
        )
        .await?;
        self.session.is_allow_minimize_on_launch = enabled;
        self.save_session()?;
        Ok(())
    }

    pub async fn update_allow_background_process(&mut self, enabled: bool) -> Result<(), String> {
        let is_device_authentication_all = self.session.is_device_authentication_all;
        let is_store_start_to_adult = self.session.is_store_start_to_adult;
        let is_allow_minimize_on_launch = self.session.is_allow_minimize_on_launch;
        self.update_user_settings(
            is_device_authentication_all,
            is_store_start_to_adult,
            is_allow_minimize_on_launch,
            enabled,
        )
        .await?;
        self.session.is_allow_background_process = enabled;
        self.save_session()?;
        Ok(())
    }

    async fn update_user_settings(
        &self,
        is_device_authentication_all: bool,
        is_store_start_to_adult: bool,
        is_allow_minimize_on_launch: bool,
        is_allow_background_process: bool,
    ) -> Result<(), String> {
        let mut body = self.device_fingerprint_body();
        body.insert(
            "isAllowMinimizeOnLaunch".to_string(),
            serde_json::json!(is_allow_minimize_on_launch),
        );
        body.insert(
            "isAllowBackgroundProcess".to_string(),
            serde_json::json!(is_allow_background_process),
        );
        body.insert(
            "isDeviceAuthenticationAll".to_string(),
            serde_json::json!(is_device_authentication_all),
        );
        body.insert(
            "isStoreStartToAdult".to_string(),
            serde_json::json!(is_store_start_to_adult),
        );
        self.post_v5("/v5/usersetting", serde_json::Value::Object(body))
            .await
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    fn device_fingerprint_body(&self) -> serde_json::Map<String, serde_json::Value> {
        serde_json::Map::from_iter([
            (
                "macAddress".to_string(),
                serde_json::json!(self.device.mac_address),
            ),
            (
                "hddSerial".to_string(),
                serde_json::json!(self.device.hdd_serial),
            ),
            (
                "motherboard".to_string(),
                serde_json::json!(self.device.motherboard),
            ),
            ("userOs".to_string(), serde_json::json!(self.device.user_os)),
        ])
    }
}
