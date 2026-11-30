use super::*;

fn format_mission_expiration(ts: i64) -> Option<String> {
    let datetime = time::OffsetDateTime::from_unix_timestamp(ts).ok()?;
    let jst_offset = time::UtcOffset::from_hms(9, 0, 0).ok()?;
    let format = time::macros::format_description!("[year]/[month]/[day] [hour]:[minute]");

    datetime.to_offset(jst_offset).format(&format).ok()
}

fn parse_mission_detail(
    data: &serde_json::Value,
    reward_type: MissionRewardType,
) -> Result<MissionDetail, String> {
    let objective = data
        .get("objective")
        .or_else(|| data.get("progress"))
        .unwrap_or(&serde_json::Value::Null);
    let reward = &data["reward"];
    let reward_summary = &data["rewardSummary"];

    let (m_medal, dmm_point, gr_point) = if reward["quantity"].is_object() {
        let quantity = &reward["quantity"];
        (
            quantity["mMedal"].as_u64().unwrap_or(0) as u32,
            quantity["dmmPoint"].as_u64().unwrap_or(0) as u32,
            quantity["grPoint"].as_u64().unwrap_or(0) as u32,
        )
    } else if reward_summary["quantity"].is_object() {
        let quantity = &reward_summary["quantity"];
        (
            quantity["mMedal"].as_u64().unwrap_or(0) as u32,
            quantity["dmmPoint"].as_u64().unwrap_or(0) as u32,
            quantity["grPoint"].as_u64().unwrap_or(0) as u32,
        )
    } else if reward["type"].as_str() == Some("mMedal") {
        (reward["quantity"].as_u64().unwrap_or(0) as u32, 0, 0)
    } else {
        (0, 0, 0)
    };

    let status = data["status"].as_str().unwrap_or("progressing").to_string();
    let expire_at = data["closedAt"]
        .as_i64()
        .and_then(format_mission_expiration);
    let link = data["link"]
        .as_object()
        .and_then(|l| l["url"].as_str())
        .or_else(|| data["link"].as_str())
        .map(String::from);
    let action = parse_mission_user_action(data)?;
    let steps = data["steps"].as_array();
    let nested_missions = steps.or_else(|| data["missions"].as_array());
    let nested_reward_type = if steps.is_some() {
        MissionRewardType::Catalog
    } else {
        MissionRewardType::Mission
    };
    let missions = nested_missions
        .map(|items| {
            items
                .iter()
                .map(|item| parse_mission_detail(item, nested_reward_type))
                .collect()
        })
        .transpose()?
        .unwrap_or_default();

    Ok(MissionDetail {
        id: data["id"]
            .as_str()
            .or_else(|| data["missionId"].as_str())
            .or_else(|| data["missionStepGroupId"].as_str())
            .unwrap_or_default()
            .to_string(),
        title: data["title"]
            .as_str()
            .or_else(|| data["missionTitle"].as_str())
            .unwrap_or_default()
            .to_string(),
        category: data["category"].as_str().unwrap_or_default().to_string(),
        status: status.clone(),
        description: data["description"].as_str().map(String::from),
        notes: data["notes"].as_str().map(String::from),
        icon: media_url(
            data["icon"]
                .as_str()
                .or_else(|| data["thumbnailUrl"].as_str()),
        ),
        link,
        action,
        requested: objective["requested"].as_u64().unwrap_or(0) as u32,
        achieved: objective["achieved"].as_u64().unwrap_or(0) as u32,
        m_medal,
        dmm_point,
        gr_point,
        expire_at,
        is_button_visible: data["isButtonVisible"].as_bool().unwrap_or(false),
        is_claimable: status == "achieved",
        reward_type,
        missions,
    })
}

impl DmmClient {
    pub async fn get_mission_catalog_data(
        &self,
        is_adult: bool,
    ) -> Result<MissionCatalogData, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;

        // 1. Fetch balance
        let balance_url = format!("{}/v5/mission/balance", API_BASE);
        let balance_resp = self
            .http
            .post(&balance_url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let balance_res: serde_json::Value =
            balance_resp.json().await.map_err(|e| e.to_string())?;
        let balance_data = &balance_res["data"];
        let balance_dmm_point = balance_data["dmmPoint"].as_u64().unwrap_or(0) as u32;
        let balance_gr_point = balance_data["grPoint"].as_u64().unwrap_or(0) as u32;
        let balance_m_medal = balance_data["mMedal"]["total"].as_u64().unwrap_or(0) as u32;

        // 2. Fetch catalogs
        let catalogs_url = format!("{}/v5/mission/catalogs", API_BASE);
        let catalogs_resp = self
            .http
            .post(&catalogs_url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "is_adult": is_adult }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let catalogs_res: serde_json::Value =
            catalogs_resp.json().await.map_err(|e| e.to_string())?;
        let catalogs_data = &catalogs_res["data"];

        let parse_items = |arr_val: &serde_json::Value| -> Vec<MissionItem> {
            let mut res = Vec::new();
            if let Some(arr) = arr_val.as_array() {
                for item in arr {
                    let id = item["id"].as_str().unwrap_or_default().to_string();
                    let labels = item["labels"]
                        .as_array()
                        .map(|l| {
                            l.iter()
                                .filter_map(|s| s.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default();
                    let title = item["title"].as_str().unwrap_or_default().to_string();
                    let icon = media_url(item["icon"].as_str());
                    let status = item["status"].as_str().unwrap_or("progressing").to_string();
                    let requested = item["objective"]["requested"].as_u64().unwrap_or(1) as u32;
                    let achieved = item["objective"]["achieved"].as_u64().unwrap_or(0) as u32;
                    let m_medal = item["rewardSummary"]["quantity"]["mMedal"]
                        .as_u64()
                        .unwrap_or(0) as u32;
                    let dmm_point = item["rewardSummary"]["quantity"]["dmmPoint"]
                        .as_u64()
                        .unwrap_or(0) as u32;
                    let gr_point = item["rewardSummary"]["quantity"]["grPoint"]
                        .as_u64()
                        .unwrap_or(0) as u32;
                    let expire_at = item["closedAt"]
                        .as_i64()
                        .and_then(format_mission_expiration);

                    res.push(MissionItem {
                        id,
                        labels,
                        title,
                        icon,
                        status,
                        requested,
                        achieved,
                        m_medal,
                        dmm_point,
                        gr_point,
                        expire_at,
                    });
                }
            }
            res
        };

        let limited = parse_items(&catalogs_data["limited"]);
        let daily = parse_items(&catalogs_data["daily"]);
        let weekly = parse_items(&catalogs_data["weekly"]);
        let monthly = parse_items(&catalogs_data["monthly"]);

        Ok(MissionCatalogData {
            limited,
            daily,
            weekly,
            monthly,
            balance_m_medal,
            balance_gr_point,
            balance_dmm_point,
        })
    }

    /// Standard mission detail: POST /v5/mission/mission.
    pub async fn get_mission_detail(
        &self,
        mission_id: &str,
        is_adult: bool,
    ) -> Result<MissionDetail, String> {
        self.fetch_mission_detail(
            "/v5/mission/mission",
            mission_id,
            is_adult,
            MissionRewardType::Mission,
        )
        .await
    }

    /// Step-up group detail: POST /v5/mission/catalog.
    pub async fn get_mission_catalog_detail(
        &self,
        mission_id: &str,
        is_adult: bool,
    ) -> Result<MissionDetail, String> {
        self.fetch_mission_detail(
            "/v5/mission/catalog",
            mission_id,
            is_adult,
            MissionRewardType::Catalog,
        )
        .await
    }

    async fn fetch_mission_detail(
        &self,
        path: &str,
        mission_id: &str,
        is_adult: bool,
        reward_type: MissionRewardType,
    ) -> Result<MissionDetail, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{API_BASE}{path}");

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "mission_id": mission_id, "is_adult": is_adult }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let code = res["result_code"].as_i64().unwrap_or_default();
        if code != 100 {
            return Err(local_error(
                "could_not_load_the_mission_details_rc",
                &[("code", code.to_string())],
            ));
        }

        parse_mission_detail(&res["data"], reward_type)
    }

    /// Record the explicit challenge-button action used by the official mission client.
    pub async fn send_mission_user_action(
        &self,
        action_id: &serde_json::Value,
        action_key: &str,
    ) -> Result<(), String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mission/actions", API_BASE);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "actionId": action_id, "actionKey": action_key }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let code = res["result_code"].as_i64().unwrap_or_default();
        if code != 100 {
            return Err(local_error(
                "could_not_send_the_mission_action_rc",
                &[("code", code.to_string())],
            ));
        }
        Ok(())
    }

    /// Mission awards are account-changing and only run from an explicit mission-sheet button.
    pub async fn claim_mission_reward(
        &self,
        mission_id: &str,
        is_adult: bool,
        reward_type: MissionRewardType,
    ) -> Result<MissionClaimReward, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let path = match reward_type {
            MissionRewardType::Mission => "/v5/mission/mission/award",
            MissionRewardType::Catalog => "/v5/mission/catalog/award",
        };
        let url = format!("{API_BASE}{path}");

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "mission_id": mission_id, "is_adult": is_adult }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let code = res["result_code"].as_i64().unwrap_or_default();
        if code != 100 {
            return Err(local_error(
                "could_not_claim_the_mission_reward_rc",
                &[("code", code.to_string())],
            ));
        }

        let data = &res["data"];
        let reward = &data["reward"];
        let quantity = if reward["quantity"].is_object() {
            &reward["quantity"]
        } else {
            data
        };
        let (m_medal, dmm_point, gr_point) = if reward["type"].as_str() == Some("mMedal") {
            (reward["quantity"].as_u64().unwrap_or(0) as u32, 0, 0)
        } else {
            (
                quantity["mMedal"].as_u64().unwrap_or(0) as u32,
                quantity["dmmPoint"].as_u64().unwrap_or(0) as u32,
                quantity["grPoint"].as_u64().unwrap_or(0) as u32,
            )
        };
        Ok(MissionClaimReward {
            reward_type: match reward_type {
                MissionRewardType::Mission => "mission",
                MissionRewardType::Catalog => "catalog",
            }
            .to_string(),
            m_medal,
            dmm_point,
            gr_point,
            partially_failed: mission_reward_partially_failed(&res),
        })
    }

    /// まとめて受け取る: POST /v5/mission/catalogs/award.
    pub async fn claim_mission_catalog_rewards(
        &self,
        is_adult: bool,
    ) -> Result<MissionClaimReward, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mission/catalogs/award", API_BASE);
        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "is_adult": is_adult }))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(local_error(
                "could_not_claim_all_mission_rewards_rc",
                &[(
                    "code",
                    res["result_code"].as_i64().unwrap_or_default().to_string(),
                )],
            ));
        }
        let data = &res["data"];
        Ok(MissionClaimReward {
            reward_type: "catalog".to_string(),
            m_medal: data["mMedal"].as_u64().unwrap_or(0) as u32,
            dmm_point: data["dmmPoint"].as_u64().unwrap_or(0) as u32,
            gr_point: data["grPoint"].as_u64().unwrap_or(0) as u32,
            partially_failed: mission_reward_partially_failed(&res),
        })
    }

    /// `/v5/mission/terms` — Mission terms /注意事項 items.
    pub async fn get_mission_terms(
        &self,
        is_adult: bool,
    ) -> Result<Vec<MissionTermItem>, ApiError> {
        let body = serde_json::json!({ "is_adult": is_adult });
        let data = self.post_v5("/v5/mission/terms", body).await?;
        let mut out = Vec::new();
        if let Some(items) = data["items"].as_array() {
            for item in items {
                let title = item["title"]
                    .as_str()
                    .or_else(|| item["subject"].as_str())
                    .map(String::from);
                let body = item["body"]
                    .as_str()
                    .or_else(|| item["text"].as_str())
                    .or_else(|| item["content"].as_str())
                    .map(String::from);
                if title.is_some() || body.is_some() {
                    out.push(MissionTermItem { title, body });
                }
            }
        }
        Ok(out)
    }

    /// GAMESランク (POST /v5/userrank/info) — takes an empty body.
    pub async fn get_user_rank(&self) -> Result<UserRankInfo, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let resp = self
            .http
            .post(format!("{}/v5/userrank/info", API_BASE))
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
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_rank_information")
                .to_string());
        }
        let mut rank: UserRankInfo = serde_json::from_value(res["data"].clone()).map_err(|e| {
            local_error(
                "could_not_parse_the_rank_information",
                &[("detail", e.to_string())],
            )
        })?;
        rank.current_rank.image_url = rank
            .current_rank
            .image_url
            .take()
            .and_then(|value| media_url(Some(&value)));
        rank.next_rank.image_url = rank
            .next_rank
            .image_url
            .take()
            .and_then(|value| media_url(Some(&value)));
        Ok(rank)
    }

    /// ミッションヘッドライン (POST /v5/mission/headline) — requires is_adult.
    pub async fn get_mission_headline(
        &self,
        is_adult: bool,
    ) -> Result<Option<MissionHeadline>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let resp = self
            .http
            .post(format!("{}/v5/mission/headline", API_BASE))
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "is_adult": is_adult }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_mission_information")
                .to_string());
        }
        if res["data"].is_null() {
            return Ok(None);
        }
        let mut headline: MissionHeadline =
            serde_json::from_value(res["data"].clone()).map_err(|e| {
                local_error(
                    "could_not_parse_mission_information",
                    &[("detail", e.to_string())],
                )
            })?;
        headline.icon = headline
            .icon
            .take()
            .and_then(|value| media_url(Some(&value)));
        Ok(Some(headline))
    }

    /// Per-period mission progress counts (POST /v5/mission/progressions).
    ///
    /// `is_adult` is part of the body: an empty body answers 910, and the counts differ
    /// per service (FANZA's catalogs are their own set of missions).
    pub async fn get_mission_progressions(
        &self,
        is_adult: bool,
    ) -> Result<MissionProgressions, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/mission/progressions", API_BASE);

        let resp = self
            .http
            .post(&url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "is_adult": is_adult }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_mission_progress")
                .to_string());
        }

        let parse = |v: &serde_json::Value| MissionProgress {
            all: v["all"].as_u64().unwrap_or(0),
            completed: v["completed"].as_u64().unwrap_or(0),
        };
        let d = &res["data"];
        Ok(MissionProgressions {
            all: parse(&d["all"]),
            limited: parse(&d["limited"]),
            daily: parse(&d["daily"]),
            weekly: parse(&d["weekly"]),
            monthly: parse(&d["monthly"]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mission_expiration_formats_timestamp_in_jst() {
        assert_eq!(
            format_mission_expiration(1_704_153_600).as_deref(),
            Some("2024/01/02 09:00")
        );
        assert_eq!(format_mission_expiration(i64::MAX), None);
    }

    #[test]
    fn standard_detail_parses_step_groups_and_missions() {
        let detail = parse_mission_detail(
            &serde_json::json!({
                "id": "root",
                "title": "Root",
                "status": "progressing",
                "steps": [{
                    "missionStepGroupId": "step-group",
                    "title": "Step group",
                    "status": "achieved",
                    "progress": { "requested": 2, "achieved": 2 },
                    "missions": [{
                        "missionId": "mission-card",
                        "missionTitle": "Mission card",
                        "status": "achieved",
                        "progress": { "requested": 1, "achieved": 1 }
                    }]
                }]
            }),
            MissionRewardType::Mission,
        )
        .unwrap();

        assert_eq!(detail.missions[0].id, "step-group");
        assert_eq!(detail.missions[0].reward_type, MissionRewardType::Catalog);
        assert_eq!(detail.missions[0].achieved, 2);
        assert_eq!(detail.missions[0].missions[0].id, "mission-card");
        assert_eq!(
            detail.missions[0].missions[0].reward_type,
            MissionRewardType::Mission
        );
    }
}
