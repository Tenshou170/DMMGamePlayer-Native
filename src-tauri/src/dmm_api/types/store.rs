use super::HomeGameItem;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreAnnounceItem {
    pub title: String,
    pub url: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovieBannerItem {
    pub id: String,
    pub alt: Option<String>,
    pub game_title: String,
    pub display_title: String,
    pub link_url: Option<String>,
    pub video_src: Option<String>,
    pub thumbnail_image: Option<String>,
    pub list_banner_image: Option<String>,
    pub sub_banner_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageBannerItem {
    pub id: String,
    pub title: String,
    pub thumbnail: String,
    pub link_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreTopBanners {
    pub movie_banners: Vec<MovieBannerItem>,
    pub image_banners: Vec<ImageBannerItem>,
}

/// `POST /v5/view/banner/rotation` item — the 遊び放題 hero collage.
/// `DisplayOrder` is descending in the payload and is already the visual order,
/// so the server order is preserved as-is.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationBanner {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub link_url: Option<String>,
    pub product_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadGameInfo {
    pub product_id: String,
    pub game_os: Option<String>,
    pub game_type: Option<String>,
    pub file_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MainButtonInfo {
    pub actions: Vec<String>,
    pub game_state: Option<String>,
    pub user_state: Option<String>,
    pub display_name: Option<String>,
    pub price: Option<u64>,
    pub is_free: bool,
    pub is_display_get_for_free_label: bool,
    pub is_display_game_chip_label: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductButtonInfo {
    pub download_game_info: Option<DownloadGameInfo>,
    pub main_button_info: Option<MainButtonInfo>,
    pub is_in_mygame: bool,
    pub is_display_mygame_button: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerLinkPage {
    pub url: Option<String>,
    pub page_link_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerTransition {
    pub src: Option<String>,
    pub alt: Option<String>,
    pub link_page: Option<BannerLinkPage>,
}

/// `{url, text}` call to action a generic banner can carry (popup button / terms link).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BannerAction {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
}

/// `/v5/genericbanner` item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenericBanner {
    pub id: String,
    pub transition: Option<BannerTransition>,
    pub product_id: Option<String>,
    pub background_image: Option<String>,
    pub button: Option<BannerAction>,
    pub terms: Option<BannerAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkEntry {
    pub url: String,
    pub text: String,
    pub is_open_external_browser: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductLinks {
    pub is_show_link_section: bool,
    pub link_list: Vec<LinkEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductActions {
    pub is_create_shortcut: bool,
    pub is_file_check: bool,
    pub is_module_install: bool,
    pub is_uninstall: bool,
    pub is_disp_installed_dir: bool,
    pub is_agreement_cancelable: bool,
    pub is_resend_serial: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DlcInfo {
    pub is_dlc_exists: bool,
    pub dlc_page_url: Option<String>,
    pub is_dlc_purchased: bool,
    pub dlc_list: Vec<serde_json::Value>,
}

/// Everything the product page needs beyond `/v5/detail/product`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductExtras {
    pub button_info: Vec<ProductButtonInfo>,
    pub links: ProductLinks,
    pub actions: ProductActions,
    pub dlc: DlcInfo,
}

/// One 別タイプ商品 row from `POST /v5/detail/relate`.
///
/// The payload carries a title, a store price, a free-to-play flag and the page the official
/// client opens — and nothing else. There is no product id and no artwork, so the UI may only
/// render what is here.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedProduct {
    pub title: String,
    pub url: Option<String>,
    pub price: Option<u64>,
    pub is_free_to_play: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CouponLink {
    pub url: Option<String>,
    pub page_link_type: Option<String>,
}

/// ストアクーポン (POST /v5/coupon/appeals).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppealCoupon {
    pub coupon_id: String,
    pub image_url: Option<String>,
    pub title: String,
    pub explanation: Option<String>,
    pub is_acquired: bool,
    pub is_reached_limit: bool,
    pub link: Option<CouponLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CouponGameInfo {
    pub product_id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppealCouponList {
    pub coupons: Vec<AppealCoupon>,
    pub game_info: Option<CouponGameInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialCouponBanner {
    pub title: Option<String>,
    pub item_name: Option<String>,
    pub item_url: Option<String>,
    pub amount: Option<u64>,
    pub discounted_amount: Option<u64>,
    pub banner_background_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialCouponDiscount {
    pub discount_rate: Option<u64>,
    pub discount_amount: Option<u64>,
}

/// カートイン / スペシャルクーポン (`POST /v5/specialcoupon`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialCoupon {
    pub coupon_id: String,
    pub banner: Option<SpecialCouponBanner>,
    pub deadline: Option<u64>,
    pub discount: Option<SpecialCouponDiscount>,
    pub is_acquired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalleryImage {
    pub thumbnail_url: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalleryMovie {
    #[serde(rename(deserialize = "thumbnail"))]
    pub thumbnail_url: Option<String>,
    pub mp4_url: Option<String>,
    pub webm_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductSpec {
    pub target_os: Option<String>,
    pub spec_html: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkTableItem {
    pub disp_value: String,
    pub is_value_link: bool,
    pub value_link_url: Option<String>,
    pub is_icon: bool,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkTable {
    pub disp_key: String,
    pub disp_items: Vec<LinkTableItem>,
}

/// 商品詳細 (POST /v5/detail/product).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductDetail {
    pub title: String,
    pub content_text: Option<String>,
    pub price: Option<u64>,
    pub is_new: bool,
    pub is_premium: bool,
    pub target_os_display: Vec<String>,
    pub captions: Vec<String>,
    pub specs: Vec<ProductSpec>,
    pub link_tables: Vec<LinkTable>,
    pub gallery_images: Vec<GalleryImage>,
    #[serde(default)]
    pub gallery_movies: Vec<GalleryMovie>,
    pub cero_image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacetOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreSearchResult {
    pub total_hit_count: u64,
    pub page: u64,
    pub items: Vec<HomeGameItem>,
    pub maker_facets: Vec<FacetOption>,
    /// `facet_genre.search_list` — labels already carry counts, e.g. "RPG(135)".
    pub genre_facets: Vec<FacetOption>,
    /// `facet_keyword.search_list` (tags such as ファンタジー / ボイスあり).
    pub keyword_facets: Vec<FacetOption>,
    /// Server-side title for the result set, e.g. "すべての検索結果".
    pub page_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasketItem {
    pub product_id: String,
    pub title: String,
    pub image_url: Option<String>,
    pub price: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasketInfo {
    pub count: u64,
    pub total_price: u64,
    pub items: Vec<BasketItem>,
}
