use super::*;

impl DmmClient {
    /// Store catalogue search: GET /v5/view/search.
    /// `floor` is one of "home", "free", "paid", "premium"; `sort` 0 = 新着順,
    /// 1 = タイトル順 (`sort=title`), 2 = 人気順 (`sort=popularity`).
    /// Free text goes in `q`; `keyword`, `genre` and `maker` are exact tag filters and are
    /// reflected in `total_hit_count`. `keyword=<free text>` is *not* a search: it only
    /// matches a literal keyword facet value and answers 0 for anything else.
    /// `os` is a real filter (`win` / `mac`); play type is **not** accepted and is filtered in
    /// the UI from each item's `platform_name`.
    /// Facet values (`genre`, `maker`) are per-service: the same `genre` string can exist in
    /// both catalogues, but maker names never do, so a filter must not survive a mode switch.
    // Keep endpoint filter arguments aligned with the existing Tauri command payload.
    #[allow(clippy::too_many_arguments)]
    pub async fn search_store(
        &self,
        keyword: &str,
        floor: &str,
        sort: u32,
        page: u32,
        limit: u32,
        maker: &str,
        genre: &str,
        os: &str,
        is_adult: bool,
    ) -> Result<StoreSearchResult, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;

        // Build with Url so the keyword is percent-encoded correctly (Japanese
        // titles contain spaces and multi-byte characters).
        let mut url = reqwest::Url::parse(&format!("{}/v5/view/search", API_BASE))
            .map_err(|e| e.to_string())?;
        {
            let mut qp = url.query_pairs_mut();
            // Free text lives in `q` (`keyword` is a facet tag filter, never a search).
            qp.append_pair("q", keyword);
            qp.append_pair("floor", floor);
            let sort_param = match sort {
                1 => "title",
                2 => "popularity",
                _ => "0",
            };
            qp.append_pair("sort", sort_param);
            qp.append_pair("page", &page.to_string());
            qp.append_pair("limit", &limit.to_string());
            // The search endpoint reads `isAdult` (camelCase); `is_adult` is silently
            // ignored there, which used to return general titles in FANZA mode.
            qp.append_pair("isAdult", if is_adult { "true" } else { "false" });
            if !maker.is_empty() {
                qp.append_pair("maker", maker);
            }
            if !genre.is_empty() {
                qp.append_pair("genre", genre);
            }
            // Filtering OS here (instead of over the loaded page) is what keeps
            // `total_hit_count` and the pager honest.
            if !os.is_empty() {
                qp.append_pair("os", os);
            }
        }

        let resp = self
            .http
            .get(url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("store_search_failed")
                .to_string());
        }

        let data = &res["data"];
        let items: Vec<HomeGameItem> = data["list"]
            .as_array()
            .map(|list| {
                list.iter()
                    .map(|i| home_item_from_value(i, is_adult))
                    .collect()
            })
            .unwrap_or_default();

        Ok(StoreSearchResult {
            total_hit_count: data["total_hit_count"]
                .as_u64()
                .unwrap_or(items.len() as u64),
            page: data["current_page"].as_u64().unwrap_or(page as u64),
            items,
            maker_facets: parse_search_facets(&data["facet_maker"]),
            genre_facets: parse_search_facets(&data["facet_genre"]),
            keyword_facets: parse_search_facets(&data["facet_keyword"]),
            page_title: data["page_title"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(String::from),
        })
    }

    /// Genre picks shown on the store top (GET /v5/view/genrelist).
    /// The endpoint returns product cards, not genre names.
    ///
    /// Verified params: `isAdult` (camelCase — `is_adult` answers 910) and `floor`
    /// (`home`). `isAdult` alone is not enough: without `floor` only the adult call
    /// answers 100, while the general one still 910s.
    pub async fn get_genre_list(&self, is_adult: bool) -> Result<Vec<HomeGameItem>, String> {
        let token = self.session.access_token.as_ref().ok_or("not_logged_in")?;
        let mut url = reqwest::Url::parse(&format!("{}/v5/view/genrelist", API_BASE))
            .map_err(|e| e.to_string())?;
        url.query_pairs_mut()
            .append_pair("isAdult", if is_adult { "true" } else { "false" })
            .append_pair("floor", "home");

        let resp = self
            .http
            .get(url)
            .header("actauth", token)
            .header("Client-App", "DMMGamePlayer5")
            .header("Client-version", &self.version)
            .header("User-Agent", &self.user_agent)
            .header("Cookie", "age_check_done=1")
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let res: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if res["result_code"].as_i64() != Some(100) {
            return Err(res["error"]
                .as_str()
                .unwrap_or("could_not_get_the_genre_list")
                .to_string());
        }
        Ok(parse_home_items(&res, is_adult))
    }

    /// 新着アイテム (POST /v5/view/newitems). `floor` is `free` or `paid`
    /// (`home` answers 910). Same item shape as `/v5/view/newrelease`.
    pub async fn get_new_items(
        &self,
        floor: &str,
        is_adult: bool,
    ) -> Result<Vec<HomeGameItem>, ApiError> {
        let data = self
            .post_v5(
                "/v5/view/newitems",
                serde_json::json!({ "is_adult": is_adult, "floor": floor }),
            )
            .await?;
        Ok(parse_home_items_data(&data, is_adult))
    }
}
