
export interface MovieBannerItem {
  id: string;
  alt: string | null;
  game_title: string;
  display_title: string;
  link_url: string | null;
  video_src: string | null;
  thumbnail_image: string | null;
  list_banner_image: string | null;
  sub_banner_image: string | null;
}


export interface ImageBannerItem {
  id: string;
  title: string;
  thumbnail: string;
  link_url: string | null;
}


export interface StoreTopBanners {
  movie_banners: MovieBannerItem[];
  image_banners: ImageBannerItem[];
}

/** `POST /v5/view/banner/rotation` — 遊び放題 hero tile. First item is the large one. */


/** `POST /v5/view/banner/rotation` — 遊び放題 hero tile. First item is the large one. */
export interface RotationBanner {
  id: string;
  title: string;
  description: string | null;
  image_url: string | null;
  thumbnail_url: string | null;
  link_url: string | null;
  product_type: string | null;
}


export interface HomeGameItem {
  product_id: string;
  title: string;
  image_url: string | null;
  comment: string | null;
  price: number | null;
  discount_rate: number | null;
  is_adult: boolean;
  tags: string[];
  maker: string | null;
  /** Pre-formatted store release date such as "11.12 木" (new release shelf). */
  release_date?: string | null;
  /** "ダウンロード" or "ブラウザ" — the server-side search ignores play-type filters.
   *  Shelf payloads (new release, rankings) leave it empty, even for browser titles. */
  platform_name?: string | null;
  /** `link.page_link_type`: `store` (installable/owned) or `external` (web-only title). */
  link_type?: string | null;
  /** Target OS names (`windows`, `Mac`, …). */
  os?: string[];
  /** Absolute store URL, or the in-app `/detail/app-gameplayer.dmm.com/...` route. */
  link_url?: string | null;
  /** `free` | `paid` | `premium` (遊び放題) — the search payload carries it per item. */
  floor?: string | null;
  qr_code_url?: string | null;
}

export interface RecentlyCheckedGame {
  product_id: string;
  title: string;
  image_url: string | null;
  is_adult: boolean;
}


export interface StoreAnnounceItem {
  title: string;
  url: string | null;
  category: string | null;
}


export interface DownloadGameInfo {
  product_id: string;
  game_os: string | null;
  game_type: string | null;
  file_size: number | null;
}


export interface MainButtonInfo {
  actions: string[];
  game_state: string | null;
  user_state: string | null;
  display_name: string | null;
  price: number | null;
  is_free: boolean;
  is_display_get_for_free_label: boolean;
  is_display_game_chip_label: boolean;
}


export interface ProductButtonInfo {
  download_game_info: DownloadGameInfo | null;
  main_button_info: MainButtonInfo | null;
  is_in_mygame: boolean;
  is_display_mygame_button: boolean;
}


export interface LinkEntry {
  url: string;
  text: string;
  is_open_external_browser: boolean;
}


export interface ProductLinks {
  is_show_link_section: boolean;
  link_list: LinkEntry[];
}


export interface ProductActions {
  is_create_shortcut: boolean;
  is_file_check: boolean;
  is_module_install: boolean;
  is_uninstall: boolean;
  is_disp_installed_dir: boolean;
  is_agreement_cancelable: boolean;
  is_resend_serial: boolean;
}


export interface DlcInfo {
  is_dlc_exists: boolean;
  dlc_page_url: string | null;
  is_dlc_purchased: boolean;
  dlc_list: unknown[];
}


export interface ProductExtras {
  button_info: ProductButtonInfo[];
  links: ProductLinks;
  actions: ProductActions;
  dlc: DlcInfo;
}

/**
 * One 別タイプ商品 row from `POST /v5/detail/relate`. The API sends no product id and no
 * artwork for these, only the title, the store price and the page the official client opens.
 */


/**
 * One 別タイプ商品 row from `POST /v5/detail/relate`. The API sends no product id and no
 * artwork for these, only the title, the store price and the page the official client opens.
 */
export interface RelatedProduct {
  title: string;
  url: string | null;
  price: number | null;
  is_free_to_play: boolean;
}


export interface CouponLink {
  url: string | null;
  page_link_type: string | null;
}


export interface AppealCoupon {
  coupon_id: string;
  image_url: string | null;
  title: string;
  explanation: string | null;
  is_acquired: boolean;
  is_reached_limit: boolean;
  link: CouponLink | null;
}


export interface CouponGameInfo {
  product_id: string;
  title: string;
}


export interface AppealCouponList {
  coupons: AppealCoupon[];
  game_info: CouponGameInfo | null;
}

export interface SpecialCouponBanner {
  title: string | null;
  item_name: string | null;
  item_url: string | null;
  amount: number | null;
  discounted_amount: number | null;
  banner_background_image: string | null;
}

export interface SpecialCouponDiscount {
  discount_rate: number | null;
  discount_amount: number | null;
}

export interface SpecialCoupon {
  coupon_id: string;
  banner: SpecialCouponBanner | null;
  deadline: number | null;
  discount: SpecialCouponDiscount | null;
  is_acquired: boolean;
}


export interface GalleryImage {
  thumbnail_url: string | null;
  image_url: string | null;
}


export interface GalleryMovie {
  thumbnail_url: string | null;
  mp4_url: string | null;
  webm_url: string | null;
}


export interface ProductSpec {
  target_os: string | null;
  spec_html: string | null;
}


export interface LinkTableItem {
  disp_value: string;
  is_value_link: boolean;
  value_link_url: string | null;
  is_icon: boolean;
  icon_url: string | null;
}


export interface LinkTable {
  disp_key: string;
  disp_items: LinkTableItem[];
}


export interface ProductDetail {
  title: string;
  content_text: string | null;
  price: number | null;
  is_new: boolean;
  is_premium: boolean;
  target_os_display: string[];
  captions: string[];
  specs: ProductSpec[];
  link_tables: LinkTable[];
  gallery_images: GalleryImage[];
  gallery_movies?: GalleryMovie[];
  cero_image_url: string | null;
}


export interface FacetOption {
  label: string;
  value: string;
}


export interface StoreSearchResult {
  total_hit_count: number;
  page: number;
  items: HomeGameItem[];
  maker_facets: FacetOption[];
  /** Labels keep the API's counts, e.g. "RPG(135)". */
  genre_facets: FacetOption[];
  keyword_facets: FacetOption[];
  /** "すべての検索結果" — the official header prints this verbatim. */
  page_title: string | null;
}


export interface BannerLinkPage {
  url: string | null;
  page_link_type: string | null;
}


export interface BannerTransition {
  src: string | null;
  alt: string | null;
  link_page: BannerLinkPage | null;
}

/** `{url, text}` call to action a generic banner can carry. */


/** `{url, text}` call to action a generic banner can carry. */
export interface BannerAction {
  url: string | null;
  text: string | null;
}

/** `/v5/genericbanner` item — header / left-nav slots and the startup お知らせ popup. */


/** `/v5/genericbanner` item — header / left-nav slots and the startup お知らせ popup. */
export interface GenericBanner {
  id: string;
  transition: BannerTransition | null;
  product_id: string | null;
  background_image: string | null;
  button: BannerAction | null;
  terms: BannerAction | null;
}


export interface BasketItem {
  product_id: string;
  title: string;
  image_url: string | null;
  price: number | null;
}


export interface BasketInfo {
  count: number;
  total_price: number;
  items: BasketItem[];
}


export type StoreFloor = "home" | "free" | "paid" | "premium";
