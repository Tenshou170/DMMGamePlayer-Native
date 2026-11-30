use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeGameItem {
    pub product_id: String,
    pub title: String,
    pub image_url: Option<String>,
    pub comment: Option<String>,
    pub price: Option<u64>,
    pub discount_rate: Option<u32>,
    pub is_adult: bool,
    pub tags: Vec<String>,
    pub maker: Option<String>,
    /// Store release date pre-formatted by the API, e.g. "11.12 木".
    pub release_date: Option<String>,
    /// "ダウンロード" for install games, "ブラウザ" for browser titles. Drives the
    /// play-type filter in the catalogue, which the search API does not accept.
    /// Shelf payloads (new release, rankings) leave this empty even for browser
    /// titles, so `link_type` is the signal to branch on there.
    pub platform_name: Option<String>,
    /// `link.page_link_type`: `store` for titles the player can install or owns,
    /// `external` for web-only (browser) titles. Those answer `/v5/detail/*` with
    /// rc 900 and have no download at all.
    pub link_type: Option<String>,
    /// Target OS names as returned by search (`{"name":"windows"}` or a bare string).
    pub os: Vec<String>,
    /// Canonical store link. Browser titles carry an absolute `https://games.dmm.com/detail/<id>`;
    /// install-only titles carry the in-app route `/detail/app-gameplayer.dmm.com/<floor>/<id>`,
    /// which has no public web page and must never be opened in a browser.
    pub link_url: Option<String>,
    /// Store floor the item came from: `free`, `paid` or `premium` (遊び放題).
    /// Absent on some shelves, so the UI falls back to price + platform.
    pub floor: Option<String>,
    #[serde(default)]
    pub qr_code_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameItem {
    pub product_id: String,
    pub title: String,
    pub title_ruby: Option<String>,
    pub game_type: String,
    pub package_image_url: Option<String>,
    pub is_adult: bool,
    pub is_favorite: Option<bool>,
    pub is_download_game: bool,
    pub target_os_display: Option<String>,
    /// ISO8601 of the last launch, used for "最近プレイした順".
    pub last_played: Option<String>,
    /// Pre-localised relative string from the API ("55分前にプレイ").
    pub last_played_text: Option<String>,
    pub is_new_release: bool,
    /// `/v5/mygames` `is_pre_registered`: registered for release, no game files yet.
    pub is_pre_registered: bool,
    pub is_subscription: bool,
    pub total_play_time: u64,
    #[serde(default)]
    pub expiration_at: Option<String>,
    #[serde(default)]
    pub is_expiration_for_play: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub product_id: String,
    pub game_type: String,
    pub latest_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserGame {
    pub product_id: String,
    pub title: String,
    pub image_url: Option<String>,
    pub game_type: Option<String>,
    pub is_adult: bool,
    pub last_played: Option<String>,
    pub last_played_text: Option<String>,
    pub is_favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeletedGame {
    pub product_id: String,
    pub title: String,
    pub image_url: Option<String>,
}

/// One entry of `/v5/agreement`'s `agreement_list` (the game's EULA shown before installing).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameAgreement {
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub agreement: String,
    #[serde(default)]
    pub sort: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchResult {
    pub product_id: String,
    pub title: Option<String>,
    pub exec_file_name: String,
    pub execute_args: String,
    pub drm_auth_token: Option<String>,
    pub latest_version: Option<String>,
}

/// One product shown on the activation-code confirmation screen.
///
/// The official payloads (`playerProduct` / `gameStoreProduct`) have different
/// shapes depending on the product kind, so the fields that matter are pulled out
/// by name instead of by guessing a schema.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActivationProduct {
    pub title: Option<String>,
    pub product_id: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActivationConfirm {
    pub activation_code: String,
    pub products: Vec<ActivationProduct>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallInfo {
    pub product_id: String,
    pub title: String,
    pub install_dir: String,
    pub latest_version: String,
    pub file_list_url: String,
    pub sign: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileListInfo {
    pub file_list_url: String,
    pub sign: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestFile {
    pub path: String,
    pub local_path: String,
    pub size: u64,
    pub hash: String,
    pub check_hash_flg: bool,
    pub force_delete_flg: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestData {
    pub domain: String,
    pub file_list: Vec<ManifestFile>,
}
