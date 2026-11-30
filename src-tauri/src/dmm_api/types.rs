mod account;
mod device;
mod library;
mod missions;
mod notifications;
mod store;

pub use account::*;
pub use device::*;
pub use library::*;
pub use missions::*;
pub use notifications::*;
pub use store::*;

use std::path::PathBuf;

impl Default for DeviceParams {
    fn default() -> Self {
        Self {
            mac_address: "00:1A:2B:3C:4D:5E".to_string(),
            hdd_serial: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
                .to_string(),
            motherboard: "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb"
                .to_string(),
            user_os: "win".to_string(),
        }
    }
}

impl DeviceParams {
    /// The client must always look like the official Windows build.
    ///
    /// Nothing here is read from the host: no `/sys/class/net` MAC, no machine-id, no uname. The
    /// values are a fixed synthetic identity so the account keeps seeing the *same* PC across runs
    /// (which is what DMM's device authentication keys off). This method repairs a stored
    /// `device.json` that carries a non-Windows `user_os` or a malformed fingerprint, so a hand
    /// edited or older file can never make the client identify as Linux.
    pub fn sanitized(mut self) -> Self {
        let defaults = DeviceParams::default();
        self.user_os = "win".to_string();

        if !is_windows_mac(&self.mac_address) {
            self.mac_address = defaults.mac_address;
        }
        if !is_hex_serial(&self.hdd_serial) {
            self.hdd_serial = defaults.hdd_serial;
        }
        if !is_hex_serial(&self.motherboard) {
            self.motherboard = defaults.motherboard;
        }
        self
    }
}

pub(super) fn is_windows_mac(value: &str) -> bool {
    let parts: Vec<&str> = value.split(':').collect();
    parts.len() == 6
        && parts
            .iter()
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Windows clients send hex digests as disk/board identifiers — SHA-1 (40) or SHA-256 (64).
pub(super) fn is_hex_serial(value: &str) -> bool {
    matches!(value.len(), 40 | 64) && value.chars().all(|c| c.is_ascii_hexdigit())
}

/// Depth-first lookup of the first non-empty string for one of `keys`. Used where the
/// official payload shape varies by product kind and only the label matters.
pub(super) fn find_string(value: &serde_json::Value, keys: &[&str]) -> Option<String> {
    match value {
        serde_json::Value::Object(map) => {
            for key in keys {
                if let Some(text) = map.get(*key).and_then(serde_json::Value::as_str)
                    && !text.is_empty()
                {
                    return Some(text.to_string());
                }
            }
            map.values().find_map(|inner| find_string(inner, keys))
        }
        serde_json::Value::Array(items) => items.iter().find_map(|inner| find_string(inner, keys)),
        _ => None,
    }
}

/// `maker` is a string on /v5/view/search + /v5/view/genrelist and an array of
/// `{name}` objects on /v5/view/banner/pickupgames, so both shapes are accepted.
pub(super) fn parse_maker(item: &serde_json::Value) -> Option<String> {
    if let Some(arr) = item["maker"].as_array() {
        arr.first()
            .and_then(|m| m["name"].as_str())
            .map(String::from)
    } else {
        item["maker"].as_str().map(String::from)
    }
}

/// `genre` is likewise either a single string (search / genrelist) or an array
/// of `{name}` objects (pickup / ranking).
pub(super) fn parse_genre_tags(item: &serde_json::Value) -> Vec<String> {
    if let Some(arr) = item["genre"].as_array() {
        arr.iter()
            .filter_map(|g| g["name"].as_str().or_else(|| g.as_str()))
            .map(String::from)
            .collect()
    } else {
        match item["genre"].as_str() {
            Some(s) if !s.is_empty() => vec![s.to_string()],
            _ => Vec::new(),
        }
    }
}

/// Product id carried inside a store route, for payloads that only ship a banner id.
///
/// `/detail/app-gameplayer.dmm.com/<floor>/<id>` (install titles) yields `<id>`, and
/// `https://games.dmm.co.jp/detail/<id>` (browser titles) yields the slug. Third-party
/// pre-registration pages have neither, which is why the caller keeps a fallback.
pub(super) fn product_id_from_link(url: &str) -> Option<String> {
    let (_, tail) = url.split_once("/detail/")?;
    let mut parts = tail
        .trim_end_matches('/')
        .split('/')
        .filter(|s| !s.is_empty());
    let first = parts.next()?;
    let id = if first.starts_with("app-gameplayer.") {
        parts.nth(1)?
    } else {
        first
    };
    Some(id.to_string())
}

pub(super) fn home_item_from_value(item: &serde_json::Value, is_adult: bool) -> HomeGameItem {
    HomeGameItem {
        // Free rankings list browser titles with no `product_id` at all, only their numeric
        // `app_id`; the store's own id for those is `app_<app_id>`.
        product_id: item["product_id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from)
            .or_else(|| item["app_id"].as_u64().map(|id| format!("app_{id}")))
            .unwrap_or_default(),
        title: item["title"].as_str().unwrap_or_default().to_string(),
        image_url: super::media_url(item["image_url"].as_str()),
        comment: item["comment"]
            .as_str()
            .or_else(|| item["introduction"].as_str())
            .map(String::from),
        price: item["price"].as_u64(),
        discount_rate: item["discount_campaign_info"]["discount_rate"]
            .as_u64()
            .or_else(|| item["discount_rate"].as_u64())
            .map(|v| v as u32),
        is_adult,
        tags: parse_genre_tags(item),
        maker: parse_maker(item),
        release_date: parse_release_date(item),
        platform_name: item["platform_name"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from),
        link_type: item["link"]["page_link_type"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from),
        os: parse_os_names(item),
        link_url: item["link"]["url"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from),
        floor: item["floor"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from),
        qr_code_url: super::media_url(item["qr_code_url"].as_str()),
    }
}

/// `facet_*.search_list[]` → `{label, value}`. The label keeps the server's hit count
/// (`"RPG(135)"`), which is exactly what the official filter sidebar displays.
pub(super) fn parse_search_facets(facet: &serde_json::Value) -> Vec<FacetOption> {
    facet["search_list"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|f| {
                    Some(FacetOption {
                        label: f["disp_column"].as_str()?.to_string(),
                        value: f["search_value"].as_str()?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `os` is `[{"name":"windows",...}]` on search and a plain string array elsewhere.
pub(super) fn parse_os_names(item: &serde_json::Value) -> Vec<String> {
    item["os"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|o| o["name"].as_str().or_else(|| o.as_str()))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

/// `formatted_release: {date: "11.12", week: "木"}` on /v5/view/newrelease.
pub(super) fn parse_release_date(item: &serde_json::Value) -> Option<String> {
    let formatted = &item["formatted_release"];
    if let (Some(date), Some(week)) = (formatted["date"].as_str(), formatted["week"].as_str()) {
        return Some(format!("{date} {week}"));
    }
    if let Some(date) = formatted.as_str() {
        return Some(date.to_string());
    }
    item["release_date"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(String::from)
}

pub(super) fn parse_appeal_coupons(
    v: &serde_json::Value,
) -> Result<AppealCouponList, serde_json::Error> {
    let mut coupons: AppealCouponList = serde_json::from_value(v.clone())?;
    for coupon in &mut coupons.coupons {
        coupon.title = coupon.title.trim().to_string();
        coupon.image_url = coupon
            .image_url
            .take()
            .filter(|value| !value.is_empty())
            .and_then(|value| super::media_url(Some(&value)));
        coupon.explanation = coupon.explanation.take().filter(|value| !value.is_empty());
        if let Some(link) = &mut coupon.link {
            link.url = link.url.take().filter(|value| !value.is_empty());
        }
    }
    Ok(coupons)
}

pub(super) fn parse_product_detail(
    v: &serde_json::Value,
) -> Result<ProductDetail, serde_json::Error> {
    let mut detail: ProductDetail = serde_json::from_value(v.clone())?;
    detail.content_text = detail.content_text.filter(|value| !value.is_empty());
    detail.cero_image_url = detail
        .cero_image_url
        .take()
        .filter(|value| !value.is_empty())
        .and_then(|value| super::media_url(Some(&value)));
    for image in &mut detail.gallery_images {
        image.thumbnail_url = image
            .thumbnail_url
            .take()
            .and_then(|value| super::media_url(Some(&value)));
        image.image_url = image
            .image_url
            .take()
            .and_then(|value| super::media_url(Some(&value)));
    }
    for movie in &mut detail.gallery_movies {
        movie.thumbnail_url = movie
            .thumbnail_url
            .take()
            .and_then(|value| super::media_url(Some(&value)));
        movie.mp4_url = movie
            .mp4_url
            .take()
            .and_then(|value| super::media_url(Some(&value)));
        movie.webm_url = movie
            .webm_url
            .take()
            .and_then(|value| super::media_url(Some(&value)));
    }
    for table in &mut detail.link_tables {
        for item in &mut table.disp_items {
            item.icon_url = item
                .icon_url
                .take()
                .and_then(|value| super::media_url(Some(&value)));
        }
    }
    Ok(detail)
}

/// `data.related_products[]` — the only fields the official client reads are
/// `title, url, price, is_free_to_play` (plus an optional campaign block it passes through
/// untouched). An entry without a title cannot be shown, so it is dropped instead of rendered
/// as an empty row.
pub(super) fn parse_related_products(data: &serde_json::Value) -> Vec<RelatedProduct> {
    data["related_products"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let title = item["title"].as_str()?.trim();
                    if title.is_empty() {
                        return None;
                    }
                    Some(RelatedProduct {
                        title: title.to_string(),
                        url: item["url"]
                            .as_str()
                            .filter(|s| !s.is_empty())
                            .map(String::from),
                        price: item["price"].as_u64(),
                        is_free_to_play: item["is_free_to_play"].as_bool().unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn parse_rotation_banners(data: &serde_json::Value) -> Vec<RotationBanner> {
    data.as_array()
        .map(|items| {
            items
                .iter()
                .map(|b| RotationBanner {
                    id: b["id"].as_str().unwrap_or_default().to_string(),
                    title: b["title"].as_str().unwrap_or_default().to_string(),
                    description: b["description"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(String::from),
                    image_url: b["banner"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .and_then(|value| super::media_url(Some(value))),
                    thumbnail_url: b["thumbnail"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .and_then(|value| super::media_url(Some(value))),
                    link_url: b["link"]["url"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(String::from),
                    product_type: b["product_type"].as_str().map(String::from),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn parse_home_items(res: &serde_json::Value, is_adult: bool) -> Vec<HomeGameItem> {
    parse_home_items_data(&res["data"], is_adult)
}

pub(super) fn parse_home_items_data(data: &serde_json::Value, is_adult: bool) -> Vec<HomeGameItem> {
    data.as_array()
        .map(|items| {
            items
                .iter()
                .map(|i| home_item_from_value(i, is_adult))
                .collect()
        })
        .unwrap_or_default()
}

pub struct DmmClient {
    pub(super) http: reqwest::Client,
    pub session: UserSession,
    pub device: DeviceParams,
    pub version: String,
    pub user_agent: String,
    pub(super) config_dir: PathBuf,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coupon_parser_rejects_missing_coupon_list() {
        assert!(parse_appeal_coupons(&serde_json::json!({})).is_err());
    }

    #[test]
    fn product_detail_parser_rejects_missing_required_fields() {
        assert!(parse_product_detail(&serde_json::json!({})).is_err());
    }

    #[test]
    fn product_detail_parser_preserves_movie_thumbnail() {
        let detail = parse_product_detail(&serde_json::json!({
            "title": "Game",
            "is_new": false,
            "is_premium": false,
            "target_os_display": [],
            "captions": [],
            "specs": [],
            "link_tables": [],
            "gallery_images": [{
                "thumbnail_url": "//pics.dmm.com/thumb.png",
                "image_url": "//pics.dmm.com/full.png"
            }],
            "gallery_movies": [{
                "thumbnail": "//pics.dmm.com/thumbnail.png",
                "mp4_url": "//video.dmm.com/movie.mp4",
                "webm_url": "//video.dmm.com/movie.webm"
            }],
            "cero_image_url": "//pics.dmm.com/cero.png"
        }))
        .expect("valid product detail");
        assert_eq!(
            detail.gallery_movies[0].thumbnail_url.as_deref(),
            Some("https://pics.dmm.com/thumbnail.png")
        );
        assert_eq!(
            detail.gallery_movies[0].mp4_url.as_deref(),
            Some("https://video.dmm.com/movie.mp4")
        );
        assert_eq!(
            detail.gallery_movies[0].webm_url.as_deref(),
            Some("https://video.dmm.com/movie.webm")
        );
        assert_eq!(
            detail.gallery_images[0].image_url.as_deref(),
            Some("https://pics.dmm.com/full.png")
        );
        assert_eq!(
            detail.cero_image_url.as_deref(),
            Some("https://pics.dmm.com/cero.png")
        );
    }

    #[test]
    fn rotation_banner_parser_normalizes_media_urls() {
        let banners = parse_rotation_banners(&serde_json::json!([{
            "id": "test",
            "title": "Test",
            "banner": "//pics.dmm.com/banner.png",
            "thumbnail": "//pics.dmm.com/thumb.png"
        }]));
        assert_eq!(
            banners[0].image_url.as_deref(),
            Some("https://pics.dmm.com/banner.png")
        );
        assert_eq!(
            banners[0].thumbnail_url.as_deref(),
            Some("https://pics.dmm.com/thumb.png")
        );
    }
}
