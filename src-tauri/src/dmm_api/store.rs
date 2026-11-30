use super::*;

impl DmmClient {
    pub async fn get_home_new_releases(&self, is_adult: bool) -> Result<Vec<HomeGameItem>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/view/newrelease", API_BASE);
        let body = serde_json::json!({
            "is_adult": is_adult,
            "floor": "home"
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
        let mut list = Vec::new();
        if let Some(items) = res["data"].as_array() {
            for item in items {
                let p_id = item["product_id"].as_str().unwrap_or_default().to_string();
                let title = item["title"].as_str().unwrap_or_default().to_string();
                let image_url = media_url(item["image_url"].as_str());
                let comment = item["introduction"]
                    .as_str()
                    .or(item["comment"].as_str())
                    .map(String::from);
                let tags = item["tags"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|t| t.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let maker = item["maker"]
                    .as_array()
                    .and_then(|arr| arr.first())
                    .and_then(|m| m["name"].as_str())
                    .map(String::from);

                list.push(HomeGameItem {
                    product_id: p_id,
                    title,
                    image_url,
                    comment,
                    price: None,
                    discount_rate: None,
                    is_adult,
                    tags,
                    maker,
                    release_date: parse_release_date(item),
                    platform_name: item["platform_name"].as_str().map(String::from),
                    link_type: item["link"]["page_link_type"].as_str().map(String::from),
                    os: parse_os_names(item),
                    link_url: item["link"]["url"].as_str().map(String::from),
                    floor: item["floor"].as_str().map(String::from),
                    qr_code_url: media_url(item["qr_code_url"].as_str()),
                });
            }
        }
        Ok(list)
    }

    pub async fn get_home_paid_ranking(&self, is_adult: bool) -> Result<Vec<HomeGameItem>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/view/ranking/popular/paid", API_BASE);
        let body = serde_json::json!({
            "is_adult": is_adult,
            "floor": "home"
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
        let mut list = Vec::new();
        if let Some(items) = res["data"].as_array() {
            for item in items {
                let p_id = item["product_id"].as_str().unwrap_or_default().to_string();
                let title = item["title"].as_str().unwrap_or_default().to_string();
                let image_url = media_url(item["image_url"].as_str());
                let comment = item["comment"].as_str().map(String::from);
                let price = item["price"].as_u64();
                let discount_rate = item["discount_campaign_info"]["discount_rate"]
                    .as_u64()
                    .map(|v| v as u32);
                let tags = item["tags"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|t| t.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let maker = item["maker"]
                    .as_array()
                    .and_then(|arr| arr.first())
                    .and_then(|m| m["name"].as_str())
                    .map(String::from);

                list.push(HomeGameItem {
                    product_id: p_id,
                    title,
                    image_url,
                    comment,
                    price,
                    discount_rate,
                    is_adult,
                    tags,
                    maker,
                    release_date: parse_release_date(item),
                    platform_name: item["platform_name"].as_str().map(String::from),
                    link_type: item["link"]["page_link_type"].as_str().map(String::from),
                    os: parse_os_names(item),
                    link_url: item["link"]["url"].as_str().map(String::from),
                    floor: item["floor"].as_str().map(String::from),
                    qr_code_url: media_url(item["qr_code_url"].as_str()),
                });
            }
        }
        Ok(list)
    }

    /// 基本無料おすすめ (POST /v5/view/ranking/popular/free).
    pub async fn get_free_popular_ranking(
        &self,
        is_adult: bool,
    ) -> Result<Vec<HomeGameItem>, ApiError> {
        self.get_free_ranking("/v5/view/ranking/popular/free", is_adult)
            .await
    }

    /// ゲームプレイ開始ランキング (POST /v5/view/ranking/start/free).
    pub async fn get_free_start_ranking(
        &self,
        is_adult: bool,
    ) -> Result<Vec<HomeGameItem>, ApiError> {
        self.get_free_ranking("/v5/view/ranking/start/free", is_adult)
            .await
    }

    /// The two 無料ランキング handlers require `floor` and `game_type` together;
    /// dropping either answers 910. `max_display_count` is optional (default 10),
    /// and 24 is what the official 5.5.27 store sends.
    async fn get_free_ranking(
        &self,
        path: &str,
        is_adult: bool,
    ) -> Result<Vec<HomeGameItem>, ApiError> {
        let data = self
            .post_v5(
                path,
                serde_json::json!({
                    "is_adult": is_adult,
                    "floor": "home",
                    "game_type": "all",
                    "max_display_count": 24,
                }),
            )
            .await?;
        Ok(parse_home_items_data(&data, is_adult))
    }

    pub async fn get_store_top_banners(&self, is_adult: bool) -> Result<StoreTopBanners, String> {
        let url = format!("{}/v5/view/banner/pickupmultimediabanners", API_BASE);
        let mut req = self
            .http
            .post(&url)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .header("Content-Type", "application/json");

        if let Some(token) = &self.session.access_token {
            req = req.header("actauth", token);
        }

        let resp = req
            .json(&serde_json::json!({
                "floor": "home",
                "is_adult": is_adult
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        let mut movie_banners = Vec::new();
        let mut image_banners = Vec::new();

        if res["result_code"].as_i64() == Some(100) {
            let container = &res["data"]["pickup_multi_media_banners"];
            if let Some(movies) = container["movie_banners"].as_array() {
                for m in movies {
                    movie_banners.push(MovieBannerItem {
                        id: m["id"].as_str().unwrap_or_default().to_string(),
                        alt: m["alt"].as_str().map(String::from),
                        game_title: m["game_title"].as_str().unwrap_or_default().to_string(),
                        display_title: m["display_title"].as_str().unwrap_or_default().to_string(),
                        link_url: m["link"]["url"].as_str().map(String::from),
                        video_src: media_url(m["main"]["src"].as_str()),
                        thumbnail_image: media_url(m["thumbnail_image"].as_str()),
                        list_banner_image: media_url(m["list_banner_image"].as_str()),
                        sub_banner_image: media_url(m["sub_banner_image"].as_str()),
                    });
                }
            }
            if let Some(imgs) = container["image_banners"].as_array() {
                for img in imgs {
                    image_banners.push(ImageBannerItem {
                        id: img["id"].as_str().unwrap_or_default().to_string(),
                        title: img["title"].as_str().unwrap_or_default().to_string(),
                        thumbnail: media_url(img["thumbnail"].as_str()).unwrap_or_default(),
                        link_url: img["link"]["url"].as_str().map(String::from),
                    });
                }
            }
        }

        Ok(StoreTopBanners {
            movie_banners,
            image_banners,
        })
    }

    /// 遊び放題 top hero (POST /v5/view/banner/rotation, `floor:"premium"`).
    /// Returns five image banners; the first one is the large tile.
    pub async fn get_rotation_banners(
        &self,
        floor: &str,
        is_adult: bool,
    ) -> Result<Vec<RotationBanner>, ApiError> {
        let data = self
            .post_v5(
                "/v5/view/banner/rotation",
                serde_json::json!({ "is_adult": is_adult, "floor": floor }),
            )
            .await?;
        Ok(parse_rotation_banners(&data))
    }

    pub async fn get_subscription_pickup_games(
        &self,
        is_adult: bool,
    ) -> Result<Vec<HomeGameItem>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/view/banner/pickupgames/subscription", API_BASE);
        let body = serde_json::json!({
            "is_adult": is_adult,
            "floor": "subscription"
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
        let mut list = Vec::new();
        if let Some(items) = res["data"].as_array() {
            for item in items {
                let p_id = item["product_id"].as_str().unwrap_or_default().to_string();
                let title = item["title"].as_str().unwrap_or_default().to_string();
                let image_url = media_url(item["image_url"].as_str());
                let comment = item["comment"].as_str().map(String::from);
                let price = item["price"].as_u64();
                let tags = item["tags"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|t| t.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let maker = item["maker"]
                    .as_array()
                    .and_then(|arr| arr.first())
                    .and_then(|m| m["name"].as_str())
                    .map(String::from);

                list.push(HomeGameItem {
                    product_id: p_id,
                    title,
                    image_url,
                    comment,
                    price,
                    discount_rate: None,
                    is_adult,
                    tags,
                    maker,
                    release_date: parse_release_date(item),
                    platform_name: item["platform_name"].as_str().map(String::from),
                    link_type: item["link"]["page_link_type"].as_str().map(String::from),
                    os: parse_os_names(item),
                    link_url: item["link"]["url"].as_str().map(String::from),
                    floor: item["floor"].as_str().map(String::from),
                    qr_code_url: media_url(item["qr_code_url"].as_str()),
                });
            }
        }
        Ok(list)
    }

    /// 汎用バナー (POST /v5/genericbanner). `placement` is a camelCase enum:
    /// `storeTopMiddle`, `storeTopLower`, `storeTopLeft`, `mygameUpper`,
    /// `mygameLeft`, `missionRightNav`, `allHeader`. Bodies use snake_case keys
    /// because main snake_cases the renderer's `maxDisplayCount` / `isAdult`.
    pub async fn get_generic_banners(
        &self,
        placement: &str,
        max_display_count: u32,
        is_adult: bool,
    ) -> Result<Vec<GenericBanner>, ApiError> {
        let data = self
            .post_v5(
                "/v5/genericbanner",
                serde_json::json!({
                    "placement": placement,
                    "max_display_count": max_display_count,
                    "is_adult": is_adult,
                }),
            )
            .await?;
        let mut banners: Vec<GenericBanner> = serde_json::from_value(if data.is_array() {
            data
        } else {
            serde_json::json!([])
        })
        .unwrap_or_default();
        for banner in &mut banners {
            banner.background_image = banner
                .background_image
                .take()
                .and_then(|value| media_url(Some(&value)));
            if let Some(transition) = &mut banner.transition {
                transition.src = transition
                    .src
                    .take()
                    .and_then(|value| media_url(Some(&value)));
            }
        }
        Ok(banners)
    }

    /// Opt out of one launch-popup banner after it is closed, matching the official client.
    pub async fn opt_out_generic_banner(&self, item_id: &str) -> Result<(), ApiError> {
        self.post_v5(
            "/v5/genericbanner/optout",
            generic_banner_opt_out_body(item_id),
        )
        .await?;
        Ok(())
    }

    /// おすすめ (POST /v5/view/recommend). `recommend_type` is one of the camelCase
    /// enum values the official store sends: `storeTopGeneral` (store top, live),
    /// `storeTopAdult`, `storeDetailGeneral` / `storeDetailAdult` (need product
    /// context, answer 803 alone) and `myGameGeneral` / `myGameAdult`.
    pub async fn get_recommend_games(
        &self,
        recommend_type: &str,
        limit: u32,
        is_adult: bool,
        product_id: Option<&str>,
    ) -> Result<Vec<HomeGameItem>, ApiError> {
        let mut body = serde_json::json!({
            "recommend_type": recommend_type,
            "limit": limit,
            "is_adult": is_adult,
        });
        // `storeDetail*` needs the product it is contextual to; absent → 803.
        if let Some(id) = product_id {
            body["product_id"] = serde_json::Value::String(id.to_string());
        }
        let data = self.post_v5("/v5/view/recommend", body).await?;
        Ok(parse_home_items_data(&data, is_adult))
    }

    /// `/v5/view/announce` — Store announcements (運営からのお知らせ).
    pub async fn get_store_announcements(
        &self,
        is_adult: bool,
        floor: &str,
    ) -> Result<Vec<StoreAnnounceItem>, ApiError> {
        let body = serde_json::json!({
            "is_adult": is_adult,
            "floor": floor,
        });
        let data = self.post_v5("/v5/view/announce", body).await?;
        let mut out = Vec::new();
        if let Some(arr) = data.as_array() {
            for item in arr {
                let title = item["title"]
                    .as_str()
                    .or_else(|| item["body"].as_str())
                    .unwrap_or_default()
                    .to_string();
                if title.is_empty() {
                    continue;
                }
                let url = item["link"]["url"]
                    .as_str()
                    .or_else(|| item["url"].as_str())
                    .map(String::from);
                let category = item["category"].as_str().map(String::from);
                out.push(StoreAnnounceItem {
                    title,
                    url,
                    category,
                });
            }
        }

        Ok(out)
    }

    /// 発売前 / 予約作品 (POST /v5/view/r2/prerelease).
    pub async fn get_prerelease_games(&self, is_adult: bool) -> Result<Vec<HomeGameItem>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/view/r2/prerelease", API_BASE);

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
                .unwrap_or("could_not_get_the_prerelease_titles")
                .to_string());
        }

        // This shelf nests its payload by banner size: `{large: [...], small: [...]}`.
        // Entries are banners, not search items (no `image_url`/`price`).
        let mut items = Vec::new();
        for bucket in ["large", "small"] {
            if let Some(list) = res["data"][bucket].as_array() {
                for entry in list {
                    items.push(HomeGameItem {
                        // Prerelease entries are banners: `id` is a banner UUID, not a
                        // product. The real id lives in the store link, so it is read from
                        // there before falling back to the UUID (needed only as a list key
                        // for third-party pre-registration pages).
                        product_id: entry["product_id"]
                            .as_str()
                            .filter(|s| !s.is_empty())
                            .map(String::from)
                            .or_else(|| {
                                entry["link"]["url"].as_str().and_then(product_id_from_link)
                            })
                            .or_else(|| entry["id"].as_str().map(String::from))
                            .unwrap_or_default(),
                        title: entry["title"].as_str().unwrap_or_default().to_string(),
                        image_url: media_url(entry["thumbnail"].as_str()),
                        comment: None,
                        price: None,
                        discount_rate: None,
                        is_adult,
                        tags: entry["tag"]
                            .as_str()
                            .map(|t| vec![t.to_string()])
                            .unwrap_or_default(),
                        maker: None,
                        release_date: entry["heading"].as_str().map(String::from),
                        platform_name: None,
                        link_type: entry["link"]["page_link_type"].as_str().map(String::from),
                        os: Vec::new(),
                        link_url: entry["link"]["url"].as_str().map(String::from),
                        floor: None,
                        qr_code_url: media_url(entry["qr_code_url"].as_str()),
                    });
                }
            }
        }
        Ok(items)
    }

    /// 遊び放題の人気ランキング (POST /v5/view/ranking/popular/subscription).
    pub async fn get_subscription_ranking(
        &self,
        is_adult: bool,
    ) -> Result<Vec<HomeGameItem>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/view/ranking/popular/subscription", API_BASE);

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
                .unwrap_or("could_not_get_the_ranking")
                .to_string());
        }
        Ok(parse_home_items(&res, is_adult))
    }

    /// Startup URLs and agreement revision (POST /v5/startup).
    pub async fn get_startup_info(&self) -> Result<StartupInfo, String> {
        let url = format!("{}/v5/startup", API_BASE);
        let resp = self
            .http
            .post(&url)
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
                .unwrap_or("could_not_get_the_startup_information")
                .to_string());
        }

        let d = &res["data"];
        let s = |k: &str| d[k].as_str().map(String::from);
        Ok(StartupInfo {
            top_url: s("top_url"),
            support_url: s("support_url"),
            license_url: s("license_url"),
            point_url: s("point_url"),
            chip_url: s("chip_url"),
            password_forget_url: s("password_forget_url"),
            agreement_revision_date: s("agreement_revision_date"),
        })
    }
}

fn generic_banner_opt_out_body(item_id: &str) -> serde_json::Value {
    serde_json::json!({ "item_id": item_id })
}

#[cfg(test)]
mod tests {
    use super::generic_banner_opt_out_body;
    use serde_json::json;

    #[test]
    fn generic_banner_opt_out_uses_the_item_id() {
        assert_eq!(
            generic_banner_opt_out_body("notice-1"),
            json!({ "item_id": "notice-1" })
        );
    }
}
