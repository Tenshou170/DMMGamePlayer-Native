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
    parse_mission_detail_at(data, reward_type, 0)
}

fn parse_mission_detail_at(
    data: &serde_json::Value,
    reward_type: MissionRewardType,
    depth: usize,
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
    } else if let Some(reward_type) = reward["type"].as_str() {
        let quantity = reward["quantity"].as_u64().unwrap_or(0) as u32;
        match reward_type {
            "mMedal" => (quantity, 0, 0),
            "dmmPoint" => (0, quantity, 0),
            "grPoint" => (0, 0, quantity),
            _ => (0, 0, 0),
        }
    } else {
        (0, 0, 0)
    };

    let status = data["status"].as_str().unwrap_or("progressing").to_string();
    let is_locked =
        status.eq_ignore_ascii_case("preparation") || status.eq_ignore_ascii_case("locked");
    let expire_at = data["closedAt"]
        .as_i64()
        .and_then(format_mission_expiration);
    let action_button = data.get("actionButton").filter(|value| !value.is_null());
    let button_link = action_button
        .and_then(|button| button.get("link"))
        .filter(|value| !value.is_null());
    let link = data
        .get("link")
        .filter(|value| !value.is_null())
        .or(button_link)
        .and_then(|value| {
            value
                .as_object()
                .and_then(|link| link.get("url"))
                .and_then(serde_json::Value::as_str)
                .or_else(|| value.as_str())
        })
        .map(String::from);
    let action = parse_mission_user_action(data)?;
    let related_apps = data["applications"]
        .as_array()
        .map(|applications| {
            applications
                .iter()
                .map(|application| {
                    let link = application
                        .get("link")
                        .and_then(|value| {
                            value
                                .get("url")
                                .and_then(serde_json::Value::as_str)
                                .or_else(|| value.as_str())
                        })
                        .map(String::from);
                    let product_id =
                        application["productId"]
                            .as_str()
                            .map(String::from)
                            .or_else(|| {
                                link.as_deref()
                                    .and_then(|url| url.rsplit('/').find(|part| !part.is_empty()))
                                    .map(String::from)
                            });
                    MissionRelatedApp {
                        title: application["title"]
                            .as_str()
                            .unwrap_or_default()
                            .to_string(),
                        icon: media_url(
                            application["icon"]
                                .as_str()
                                .or_else(|| application["thumbnailUrl"].as_str()),
                        ),
                        link,
                        product_id,
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let steps = data["steps"].as_array();
    let nested_missions = steps.or_else(|| data["missions"].as_array());
    let nested_reward_type =
        if steps.is_some() || (depth == 0 && reward_type == MissionRewardType::Catalog) {
            MissionRewardType::Catalog
        } else {
            MissionRewardType::Mission
        };
    let missions = nested_missions
        .map(|items| {
            items
                .iter()
                .map(|item| parse_mission_detail_at(item, nested_reward_type, depth + 1))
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
        related_apps,
        requested: objective["requested"].as_u64().unwrap_or(0) as u32,
        achieved: objective["achieved"].as_u64().unwrap_or(0) as u32,
        m_medal,
        dmm_point,
        gr_point,
        expire_at,
        is_button_visible: data["isButtonVisible"].as_bool().unwrap_or(false),
        is_locked,
        show_reward_bulk_claim_banner: reward_summary["isAchieved"].as_bool().unwrap_or(false),
        is_claimable: status.eq_ignore_ascii_case("achieved") && !is_locked,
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
            .json(&serde_json::json!({ "mission_id": mission_id }))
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
        let (m_medal, dmm_point, gr_point) = if reward["quantity"].is_object() {
            let quantity = &reward["quantity"];
            (
                quantity["mMedal"].as_u64().unwrap_or(0) as u32,
                quantity["dmmPoint"].as_u64().unwrap_or(0) as u32,
                quantity["grPoint"].as_u64().unwrap_or(0) as u32,
            )
        } else if let Some(reward_type) = reward["type"].as_str() {
            let quantity = reward["quantity"].as_u64().unwrap_or(0) as u32;
            match reward_type {
                "mMedal" => (quantity, 0, 0),
                "dmmPoint" => (0, quantity, 0),
                "grPoint" => (0, 0, quantity),
                _ => (
                    data["mMedal"].as_u64().unwrap_or(0) as u32,
                    data["dmmPoint"].as_u64().unwrap_or(0) as u32,
                    data["grPoint"].as_u64().unwrap_or(0) as u32,
                ),
            }
        } else {
            (
                data["mMedal"].as_u64().unwrap_or(0) as u32,
                data["dmmPoint"].as_u64().unwrap_or(0) as u32,
                data["grPoint"].as_u64().unwrap_or(0) as u32,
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
    pub async fn get_mission_terms(&self) -> Result<Vec<MissionTermItem>, ApiError> {
        let data = self
            .post_v5("/v5/mission/terms", serde_json::json!({}))
            .await?;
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
                        "status": "preparation",
                        "link": { "url": "https://example.test/mission" },
                        "action": { "id": 42, "key": "challenge" },
                        "progress": { "requested": 1, "achieved": 1 }
                    }]
                }]
            }),
            MissionRewardType::Mission,
        )
        .unwrap();

        assert!(!detail.is_locked);
        assert_eq!(detail.missions[0].id, "step-group");
        assert_eq!(detail.missions[0].reward_type, MissionRewardType::Catalog);
        assert_eq!(detail.missions[0].achieved, 2);
        assert_eq!(detail.missions[0].missions[0].id, "mission-card");
        assert_eq!(
            detail.missions[0].missions[0].reward_type,
            MissionRewardType::Mission
        );
        assert!(detail.missions[0].missions[0].is_locked);
        assert!(!detail.missions[0].missions[0].is_claimable);
        assert_eq!(
            detail.missions[0].missions[0].link.as_deref(),
            Some("https://example.test/mission")
        );
        assert_eq!(
            detail.missions[0].missions[0].action.as_ref(),
            Some(&MissionUserAction {
                id: serde_json::json!(42),
                action_key: "challenge".to_string(),
            })
        );
    }

    #[test]
    fn catalog_detail_parses_official_step_and_application_shape() {
        let detail = parse_mission_detail(
            &serde_json::json!({
                "id": "catalog-root",
                "title": "Catalog mission",
                "status": "progressing",
                "rewardSummary": {
                    "isAchieved": true,
                    "quantity": { "mMedal": 20 }
                },
                "applications": [{
                    "title": "Related game",
                    "icon": "//cdn.example.test/game.png",
                    "link": { "url": "https://games.example.test/app/product-id" }
                }],
                "missions": [{
                    "id": "step-group",
                    "title": "First step",
                    "status": "progressing",
                    "objective": { "requested": 1, "achieved": 0 },
                    "reward": { "type": "mMedal", "quantity": 20 },
                    "missions": [{
                        "missionId": "step-mission",
                        "missionTitle": "Play the related game",
                        "status": "progressing",
                        "objective": { "requested": 1, "achieved": 0 },
                        "reward": { "type": "dmmPoint", "quantity": 5 }
                    }]
                }]
            }),
            MissionRewardType::Catalog,
        )
        .unwrap();

        assert_eq!(detail.related_apps.len(), 1);
        assert!(detail.show_reward_bulk_claim_banner);
        assert_eq!(detail.related_apps[0].title, "Related game");
        assert_eq!(
            detail.related_apps[0].icon.as_deref(),
            Some("https://cdn.example.test/game.png")
        );
        assert_eq!(
            detail.related_apps[0].product_id.as_deref(),
            Some("product-id")
        );
        assert_eq!(detail.missions[0].reward_type, MissionRewardType::Catalog);
        assert_eq!(detail.missions[0].m_medal, 20);
        assert_eq!(
            detail.missions[0].missions[0].reward_type,
            MissionRewardType::Mission
        );
        assert_eq!(detail.missions[0].missions[0].dmm_point, 5);
    }
}
