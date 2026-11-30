use super::*;

impl DmmClient {
    pub async fn pre_register_game(&self, product_id: &str, is_adult: bool) -> Result<(), String> {
        self.post_v5(
            "/v5/preregister",
            pre_register_request_body(product_id, is_adult),
        )
        .await
        .map(|_| ())
        .map_err(String::from)
    }

    /// `/v5/detail/{buttoninfo,links,actions,dlc}` — all four take the same body
    /// as `/v5/detail/product`.
    pub async fn get_product_extras(
        &self,
        product_id: &str,
        is_adult: bool,
    ) -> Result<ProductExtras, String> {
        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": if is_adult { "ACL" } else { "GCL" },
            "game_os": "win",
            "mac_address": self.device.mac_address,
            "hdd_serial": self.device.hdd_serial,
            "motherboard": self.device.motherboard,
            "user_os": self.device.user_os,
        });

        let button = self.post_detail_endpoint("buttoninfo", &body).await?;
        let links = self.post_detail_endpoint("links", &body).await?;
        let actions = self.post_detail_endpoint("actions", &body).await?;
        let mut dlc = self.post_detail_endpoint("dlc", &body).await?;
        let parse_error = |endpoint: &str, detail: String| {
            local_error(
                "could_not_parse_product_detail_endpoint",
                &[("endpoint", endpoint.to_string()), ("detail", detail)],
            )
        };
        match dlc.get("dlc_list") {
            Some(serde_json::Value::Null) => dlc["dlc_list"] = serde_json::json!([]),
            Some(serde_json::Value::Array(_)) => {}
            _ => {
                return Err(parse_error(
                    "dlc",
                    "dlc_list must be null or an array".to_string(),
                ));
            }
        }

        let button_info: Vec<ProductButtonInfo> = serde_json::from_value(button)
            .map_err(|error| parse_error("buttoninfo", error.to_string()))?;
        let links: ProductLinks = serde_json::from_value(links)
            .map_err(|error| parse_error("links", error.to_string()))?;
        let actions: ProductActions = serde_json::from_value(actions)
            .map_err(|error| parse_error("actions", error.to_string()))?;
        let dlc: DlcInfo =
            serde_json::from_value(dlc).map_err(|error| parse_error("dlc", error.to_string()))?;

        Ok(ProductExtras {
            button_info,
            links,
            actions,
            dlc,
        })
    }

    async fn post_detail_endpoint(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let endpoint = format!("/v5/detail/{}", path);
        let token = self
            .session
            .access_token
            .as_ref()
            .ok_or(ApiError::NotLoggedIn)?;
        let resp = self
            .http
            .post(format!("{}{}", API_BASE, endpoint))
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(body)
            .send()
            .await
            .map_err(|e| ApiError::transport(&endpoint, &e))?;
        let status = resp.status().as_u16();
        let res: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ApiError::transport(&endpoint, &e))?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(ApiError::classify(&endpoint, status, &res).into());
        }
        Ok(res["data"].clone())
    }

    /// クーポン一覧 (POST /v5/coupon/appeals).
    ///
    /// Verified body: `{product_id, banner_type:"play", is_adult,
    /// is_include_acquired_coupon}`. An empty `product_id` returns the
    /// store-wide list; a real id returns that game's appeal coupons.
    pub async fn get_appeal_coupons(
        &self,
        product_id: Option<&str>,
        is_adult: bool,
    ) -> Result<AppealCouponList, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let body = serde_json::json!({
            "product_id": product_id.unwrap_or(""),
            "banner_type": "play",
            "is_adult": is_adult,
            "is_include_acquired_coupon": true,
        });

        let resp = self
            .http
            .post(format!("{}/v5/coupon/appeals", API_BASE))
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
                .unwrap_or("could_not_get_coupons")
                .to_string());
        }
        parse_appeal_coupons(&res["data"]).map_err(|error| {
            local_error(
                "could_not_parse_coupon_list_response",
                &[("detail", error.to_string())],
            )
        })
    }

    /// クーポン獲得 (POST /v5/coupon/acquire). Body: `{coupon_id}`.
    pub async fn acquire_coupon(&self, coupon_id: &str) -> Result<bool, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let resp = self
            .http
            .post(format!("{}/v5/coupon/acquire", API_BASE))
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .json(&serde_json::json!({ "coupon_id": coupon_id }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        match res["result_code"].as_i64() {
            Some(100) => Ok(res["data"]["result"].as_bool().unwrap_or(false)),
            Some(900) => Err("this_coupon_cannot_be_acquired".to_string()),
            _ => Err(res["error"]
                .as_str()
                .unwrap_or("could_not_acquire_the_coupon")
                .to_string()),
        }
    }

    /// スペシャルクーポン (POST /v5/specialcoupon).
    pub async fn get_special_coupon(
        &self,
        is_adult: bool,
    ) -> Result<Option<SpecialCoupon>, String> {
        let body = serde_json::json!({ "is_adult": is_adult });
        let data = match self.post_v5("/v5/specialcoupon", body).await {
            Ok(data) => data,
            Err(ApiError::ResultCode { code: 900, .. }) => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let raw = &data["special_coupon"];
        if raw.is_null() {
            return Ok(None);
        }
        let mut parsed: SpecialCoupon = serde_json::from_value(raw.clone()).map_err(|error| {
            local_error(
                "could_not_parse_coupon_list_response",
                &[("detail", error.to_string())],
            )
        })?;
        if let Some(ref mut banner) = parsed.banner {
            banner.item_url = banner.item_url.take().and_then(|u| media_url(Some(&u)));
            banner.banner_background_image = banner
                .banner_background_image
                .take()
                .and_then(|u| media_url(Some(&u)));
        }
        Ok(Some(parsed))
    }

    /// スペシャルクーポン獲得 (POST /v5/specialcoupon/acquire).
    pub async fn acquire_special_coupon(&self, coupon_id: &str) -> Result<(), String> {
        let data = self
            .post_v5(
                "/v5/specialcoupon/acquire",
                serde_json::json!({ "coupon_id": coupon_id }),
            )
            .await
            .map_err(String::from)?;
        if let Some(msg) = data["error_message"].as_str().filter(|s| !s.is_empty()) {
            return Err(msg.to_string());
        }
        Ok(())
    }

    /// 別タイプ商品 — `POST /v5/detail/relate`.
    ///
    /// Same strict body as `/v5/detail/product` (the official store executor reuses the object
    /// it built for the detail call). `data.related_products[]` lists the other editions of the
    /// title — browser version, お得なセット, … — as `{title, url, price, is_free_to_play}`.
    /// A title without alternatives answers an empty array, which is a normal answer, not a
    /// failure, so the UI just omits the section.
    pub async fn get_related_products(
        &self,
        product_id: &str,
        is_adult: bool,
    ) -> Result<Vec<RelatedProduct>, String> {
        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": if is_adult { "ACL" } else { "GCL" },
            "game_os": "win",
            "mac_address": self.device.mac_address,
            "hdd_serial": self.device.hdd_serial,
            "motherboard": self.device.motherboard,
            "user_os": "win",
        });
        let data = self.post_detail_endpoint("relate", &body).await?;
        Ok(parse_related_products(&data))
    }

    /// 商品詳細 (POST /v5/detail/product).
    ///
    /// Verified body: `{product_id, game_type, game_os, mac_address, hdd_serial,
    /// motherboard, user_os}`. `game_type` is `GCL` (general) or `ACL` (R18);
    /// the device block is mandatory (dropping it yields 910). A product that
    /// is not sold through the store (external link) answers 900.
    pub async fn get_product_detail(
        &self,
        product_id: &str,
        is_adult: bool,
    ) -> Result<ProductDetail, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let body = serde_json::json!({
            "product_id": product_id,
            "game_type": if is_adult { "ACL" } else { "GCL" },
            "game_os": "win",
            "mac_address": self.device.mac_address,
            "hdd_serial": self.device.hdd_serial,
            "motherboard": self.device.motherboard,
            "user_os": "win",
        });

        let resp = self
            .http
            .post(format!("{}/v5/detail/product", API_BASE))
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
        match res["result_code"].as_i64() {
            Some(100) => parse_product_detail(&res["data"]).map_err(|error| {
                local_error(
                    "could_not_parse_product_detail_response",
                    &[("detail", error.to_string())],
                )
            }),
            Some(900) => {
                Err("this_product_is_not_in_the_store_so_its_details_cannot_be_shown".to_string())
            }
            Some(999) => Err("could_not_determine_the_product_type".to_string()),
            _ => Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_product_details")
                .to_string()),
        }
    }

    /// Current shopping basket (POST /v5/basket).
    /// Response is `{count, TotalPrice, list[]}`.
    pub async fn get_basket(&self) -> Result<BasketInfo, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let url = format!("{}/v5/basket", API_BASE);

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
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_basket")
                .to_string());
        }

        let data = &res["data"];
        let items: Vec<BasketItem> = data["list"]
            .as_array()
            .map(|list| {
                list.iter()
                    .map(|i| BasketItem {
                        product_id: i["product_id"].as_str().unwrap_or_default().to_string(),
                        title: i["title"].as_str().unwrap_or_default().to_string(),
                        image_url: media_url(
                            i["image_url"]
                                .as_str()
                                .or_else(|| i["package_image_url"].as_str()),
                        ),
                        price: i["price"].as_u64(),
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(BasketInfo {
            count: data["count"].as_u64().unwrap_or(items.len() as u64),
            total_price: data["TotalPrice"].as_u64().unwrap_or(0),
            items,
        })
    }

    /// Resolve a store title's public web page URL.
    ///
    /// `games.dmm.{com,co.jp}/detail/<product_id>` works for browser titles and some
    /// dual-hosted free games, but install-only paid titles (sold on `dlsoft.dmm.*`) use
    /// a separate content ID (`cid`) and return 404 on `games.dmm.*`. When the direct
    /// detail URL 404s and a title is given, fall back to DMM's PC software search to
    /// locate the matching `dlsoft.dmm.{com,co.jp}/detail/<cid>/` page.
    pub async fn resolve_product_web_url(
        &self,
        product_id: &str,
        title: Option<&str>,
        is_adult: bool,
    ) -> Option<String> {
        let product_id = product_id.trim();
        if product_id.is_empty() {
            return None;
        }

        let games_host = if is_adult {
            "https://games.dmm.co.jp"
        } else {
            "https://games.dmm.com"
        };
        let games_url = format!(
            "{}/detail/{}",
            games_host,
            percent_encode_path_segment(product_id)
        );
        if let Ok(resp) = self
            .http
            .head(&games_url)
            .header("Cookie", "age_check_done=1")
            .timeout(std::time::Duration::from_secs(5))
            .send()
            .await
            && resp.status().is_success()
        {
            return Some(games_url);
        }

        let title = title.map(str::trim).filter(|t| !t.is_empty())?;
        let search_host = if is_adult {
            "https://www.dmm.co.jp"
        } else {
            "https://www.dmm.com"
        };
        let sanitized_title = title.replace('/', " ");
        let search_url = format!(
            "{}/search/=/searchstr={}/n1=FgRCW19Z/",
            search_host,
            percent_encode_path_segment(&sanitized_title)
        );
        let resp = self
            .http
            .get(&search_url)
            .header("Cookie", "age_check_done=1")
            .timeout(std::time::Duration::from_secs(6))
            .send()
            .await
            .ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let html = resp.text().await.ok()?;
        extract_dlsoft_detail_url(&html, is_adult)
    }
}

fn percent_encode_path_segment(input: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                let _ = write!(out, "%{:02X}", b);
            }
        }
    }
    out
}

fn extract_dlsoft_detail_url(html: &str, is_adult: bool) -> Option<String> {
    let prefix = if is_adult {
        "https://dlsoft.dmm.co.jp/detail/"
    } else {
        "https://dlsoft.dmm.com/detail/"
    };
    let mut rest = html;
    while let Some(idx) = rest.find(prefix) {
        let after_prefix = &rest[idx + prefix.len()..];
        let slug_len = after_prefix
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
            .count();
        if slug_len > 0 && after_prefix.as_bytes().get(slug_len) == Some(&b'/') {
            return Some(format!("{}{}/", prefix, &after_prefix[..slug_len]));
        }
        rest = after_prefix;
    }
    None
}

fn pre_register_request_body(product_id: &str, is_adult: bool) -> serde_json::Value {
    serde_json::json!({
        "product_id": product_id,
        "is_adult": is_adult,
        "is_notification": false
    })
}

#[cfg(test)]
mod tests {
    use super::{
        extract_dlsoft_detail_url, percent_encode_path_segment, pre_register_request_body,
    };
    use serde_json::json;

    #[test]
    fn preregistration_matches_official_request_fields() {
        assert_eq!(
            pre_register_request_body("game-1", true),
            json!({
                "product_id": "game-1",
                "is_adult": true,
                "is_notification": false
            })
        );
    }

    #[test]
    fn extract_dlsoft_detail_url_finds_matching_domain_slug() {
        let html =
            r#"<a href="https://dlsoft.dmm.com/detail/fwing_0054/?i3_ref=search">COCORO</a>"#;
        assert_eq!(
            extract_dlsoft_detail_url(html, false).as_deref(),
            Some("https://dlsoft.dmm.com/detail/fwing_0054/")
        );
        assert_eq!(extract_dlsoft_detail_url(html, true), None);

        let adult_html = r#"<a href="https://dlsoft.dmm.co.jp/detail/hobe_0499/">R18</a>"#;
        assert_eq!(
            extract_dlsoft_detail_url(adult_html, true).as_deref(),
            Some("https://dlsoft.dmm.co.jp/detail/hobe_0499/")
        );
    }

    #[test]
    fn percent_encode_path_segment_encodes_unicode_and_spaces() {
        assert_eq!(
            percent_encode_path_segment(
                "COCORO\u{3010}\u{5168}\u{5e74}\u{9f62}\u{5411}\u{3051}\u{3011}"
            ),
            "COCORO%E3%80%90%E5%85%A8%E5%B9%B4%E9%BD%A2%E5%90%91%E3%81%91%E3%80%91"
        );
    }
}
