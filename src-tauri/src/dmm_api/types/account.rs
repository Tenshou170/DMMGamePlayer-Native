#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserSession {
    pub access_token: Option<String>,
    pub user_id: Option<String>,
    pub nickname: Option<String>,
    pub email: Option<String>,
    pub games_id: Option<String>,
    pub avatar_image_url: Option<String>,
    pub point: Option<u64>,
    pub chip: Option<u64>,
    // Present in /v5/userinfo; the webview needs none of these except the
    // store-start floor, but they drive client behaviour in the original.
    pub service_token: Option<String>,
    pub is_store_start_to_adult: bool,
    pub is_profile_registered: bool,
    pub is_allow_banner_popup: bool,
    pub is_allow_background_process: bool,
    pub is_allow_minimize_on_launch: bool,
    pub is_device_authentication_all: bool,
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankTier {
    pub rank_id: String,
    pub name: String,
    pub image_url: Option<String>,
    pub required_points: u64,
    pub games_rank_pay_back_points_rate: f64,
}

/// GAMESランク card data (POST /v5/userrank/info).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRankInfo {
    pub current_rank: RankTier,
    pub next_rank: RankTier,
    pub available_games_rank_point: u64,
    pub season_games_rank_point: u64,
    pub gauge_rank_rate: f64,
    pub current_rank_max_point: u64,
    pub remaining_rank_up_games_rank_point: u64,
    /// Server-written line, e.g. "あと20GRポイントでベテラン".
    pub text_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupInfo {
    pub top_url: Option<String>,
    pub support_url: Option<String>,
    pub license_url: Option<String>,
    pub point_url: Option<String>,
    pub chip_url: Option<String>,
    pub password_forget_url: Option<String>,
    pub agreement_revision_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentAgreementPrompt {
    pub profile_registration_required: bool,
    pub terms_of_use_html: Option<String>,
    pub documents: Vec<DocumentAgreementDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentAgreementDocument {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub terms_html: String,
    pub sort: i64,
}
