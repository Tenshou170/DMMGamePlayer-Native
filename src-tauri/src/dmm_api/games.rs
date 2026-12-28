use super::*;

impl DmmClient {
    /// Game EULA (POST /v5/agreement). The official client sends only `{productId}`;
    /// install info answers rc 308 until the agreement is confirmed.
    pub async fn get_game_agreements(
        &self,
        product_id: &str,
    ) -> Result<Vec<GameAgreement>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let resp = self
            .http
            .post(format!("{}/v5/agreement", API_BASE))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "product_id": product_id }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_terms_of_service")
                .to_string());
        }

        let mut list: Vec<GameAgreement> =
            serde_json::from_value(res["data"]["agreement_list"].clone()).unwrap_or_default();
        list.sort_by_key(|a| a.sort);
        Ok(list)
    }

    /// Accept a game's EULA. Official bodies: CL → `{productId, isNotification:false}` on
    /// `/v5/agreement/confirm/client`; PKG → `{productId}` on `/v5/agreement/confirm/pkg`.
    pub async fn confirm_game_agreement(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let is_pkg = game_type == "GMAIN" || game_type == "AMAIN";
        let (path, body) = if is_pkg {
            (
                "/v5/agreement/confirm/pkg",
                serde_json::json!({ "product_id": product_id }),
            )
        } else {
            (
                "/v5/agreement/confirm/client",
                serde_json::json!({ "product_id": product_id, "is_notification": false }),
            )
        };

        let resp = self
            .http
            .post(format!("{}{}", API_BASE, path))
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
                .unwrap_or("could_not_accept_the_terms_of_service")
                .to_string());
        }
        Ok(())
    }

    /// Withdraw consent for a game's EULA (`POST /v5/agreement/cancel`).
    pub async fn cancel_game_agreement(&self, product_id: &str) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;

        let resp = self
            .http
            .post(format!("{}/v5/agreement/cancel", API_BASE))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "product_id": product_id }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_withdraw_the_terms_of_service_consent")
                .to_string());
        }
        Ok(())
    }

    /// Activation codes answer their own result_codes, so they get their own messages.
    fn activation_message(code: i64) -> Option<&'static str> {
        Some(match code {
            329 => "too_many_failed_activation_attempts_wait_a_while_then_try_again",
            330 => "that_activation_code_does_not_exist",
            331 => "that_activation_code_has_already_been_used",
            332 => "that_activation_code_cannot_be_activated_yet",
            333 => "that_activation_code_has_expired",
            334 => "you_already_own_this_product",
            335 => {
                "titles_played_through_the_game_subscription_cannot_be_authenticated_with_a_time_limited_activation_code"
            }
            _ => return None,
        })
    }

    /// Step 1 of the アクティベーションコード flow: `POST /v5/activate/confirm` with
    /// exactly `{activation_code}`.
    ///
    /// The body key is snake_case (camelCase answers rc 910); the token goes in
    /// `actauth` like every other v5 call. A bad code answers rc 330 and the code is
    /// what the server tells us about it, so nothing is stored client-side yet.
    pub async fn confirm_activation_code(&self, code: &str) -> Result<ActivationConfirm, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let resp = self
            .http
            .post(format!("{}/v5/activate/confirm", API_BASE))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "activation_code": code }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let rc = res["result_code"].as_i64().unwrap_or(0);
        if rc != 100 {
            return Err(Self::activation_message(rc)
                .map(String::from)
                .or_else(|| res["error"].as_str().map(String::from))
                .unwrap_or_else(|| "could_not_validate_the_activation_code".to_string()));
        }

        let data = &res["data"];
        let mut products = Vec::new();
        for key in ["player_product", "game_store_product"] {
            let value = &data[key];
            if value.is_null() {
                continue;
            }
            let product = ActivationProduct {
                title: find_string(value, &["title", "product_name", "name"]),
                product_id: find_string(value, &["product_id", "productId"]),
                image_url: media_url(
                    find_string(value, &["image_url", "package_image_url", "thumbnail_url"])
                        .as_deref(),
                ),
            };
            if product.title.is_some() || product.product_id.is_some() {
                products.push(product);
            }
        }
        products.dedup_by(|a, b| a.product_id == b.product_id && a.title == b.title);

        Ok(ActivationConfirm {
            activation_code: data["activation_code"].as_str().unwrap_or(code).to_string(),
            products,
        })
    }

    /// Step 2: `POST /v5/activate` registers the code confirmed in step 1.
    pub async fn activate_product(&self, code: &str) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let resp = self
            .http
            .post(format!("{}/v5/activate", API_BASE))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "activation_code": code }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let rc = res["result_code"].as_i64().unwrap_or(0);
        if rc == 100 && res["data"]["result"].as_bool().unwrap_or(false) {
            return Ok(());
        }
        Err(Self::activation_message(rc)
            .map(String::from)
            .or_else(|| res["error"].as_str().map(String::from))
            .unwrap_or_else(|| "could_not_register_the_activation_code".to_string()))
    }

    /// `/v5/detail/mygame/add` — the store CTA's `addMyGame` action (無料タイトルの取得).
    /// Body is the same one `/v5/detail/product` takes; without the device triple it 910s.
    pub async fn add_store_game_to_mygame(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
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
            .post(format!("{}/v5/detail/mygame/add", API_BASE))
            .header("actauth", token)
            .header("Cookie", "age_check_done=1")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() == Some(100)
            && res["data"]["result"].as_bool().unwrap_or(false)
        {
            Ok(())
        } else {
            Err(res["error"]
                .as_str()
                .unwrap_or("could_not_add_the_game_to_my_games")
                .to_string())
        }
    }

    /// Resolve `game_type` and `game_os` from legacy floor/domain keys (`POST /v5/gametype`).
    ///
    /// Valid `floor_type` values are `"free"`, `"paid"`, or `"premium"`; the official client sends
    /// `"app-gameplayer.dmm.com"` (general) or `"app-gameplayer.dmm.co.jp"` (adult) for `domain`.
    #[allow(dead_code)]
    pub async fn get_game_type_from_old_keys(
        &self,
        product_id: &str,
        floor_type: &str,
        domain: &str,
    ) -> Result<serde_json::Value, String> {
        let body = serde_json::json!({
            "product_id": product_id,
            "floor_type": floor_type,
            "domain": domain,
            "mac_address": self.device.mac_address,
            "hdd_serial": self.device.hdd_serial,
            "motherboard": self.device.motherboard,
            "user_os": self.device.user_os,
        });
        self.post_v5("/v5/gametype", body)
            .await
            .map_err(String::from)
    }

    /// `/v5/uninstall` — fetch official uninstall metadata (`install_dir`,
    /// `is_exec_uninstall_file`, `uninstall_file_name`, etc.).
    pub async fn get_uninstall_info(
        &self,
        product_id: &str,
        game_type: &str,
    ) -> Result<serde_json::Value, String> {
        self.post_v5(
            "/v5/uninstall",
            serde_json::json!({
                "product_id": product_id,
                "game_type": game_type,
            }),
        )
        .await
        .map_err(String::from)
    }
}
