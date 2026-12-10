use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MissionTermItem {
    pub title: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionItem {
    pub id: String,
    pub labels: Vec<String>,
    pub title: String,
    pub icon: Option<String>,
    pub status: String,
    pub requested: u32,
    pub achieved: u32,
    pub m_medal: u32,
    pub dmm_point: u32,
    pub gr_point: u32,
    pub expire_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionUserAction {
    pub id: serde_json::Value,
    pub action_key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionRewardType {
    Mission,
    Catalog,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionRelatedApp {
    pub title: String,
    pub icon: Option<String>,
    pub link: Option<String>,
    pub product_id: Option<String>,
}

/// Standard mission or step-up catalog detail; `reward_type` selects its award route.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionDetail {
    pub id: String,
    pub title: String,
    pub category: String,
    pub status: String,
    /// Rendered by the official client as rich text, so these stay HTML.
    pub description: Option<String>,
    pub notes: Option<String>,
    pub icon: Option<String>,
    pub link: Option<String>,
    pub action: Option<MissionUserAction>,
    pub related_apps: Vec<MissionRelatedApp>,
    pub requested: u32,
    pub achieved: u32,
    pub m_medal: u32,
    pub dmm_point: u32,
    pub gr_point: u32,
    pub expire_at: Option<String>,
    pub is_button_visible: bool,
    pub is_locked: bool,
    pub show_reward_bulk_claim_banner: bool,
    /// `status == "achieved"`; the sheet only offers 受取 then.
    pub is_claimable: bool,
    pub reward_type: MissionRewardType,
    /// Nested step groups and mission cards returned by the detail endpoints.
    pub missions: Vec<MissionDetail>,
}

/// What a mission award endpoint granted (distinct from the mission's reward summary above).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionClaimReward {
    pub reward_type: String,
    pub m_medal: u32,
    pub dmm_point: u32,
    pub gr_point: u32,
    pub partially_failed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionCatalogData {
    pub limited: Vec<MissionItem>,
    pub daily: Vec<MissionItem>,
    pub weekly: Vec<MissionItem>,
    pub monthly: Vec<MissionItem>,
    pub balance_m_medal: u32,
    pub balance_gr_point: u32,
    pub balance_dmm_point: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionObjective {
    pub requested: u64,
    pub achieved: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionReward {
    #[serde(rename(deserialize = "type"), default)]
    pub reward_type: String,
    #[serde(default)]
    pub quantity: u64,
    #[serde(default)]
    pub distribution: Option<String>,
    #[serde(default)]
    pub winners: Option<u64>,
}

/// Headline mission banner (POST /v5/mission/headline).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionHeadline {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub title: String,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub icon: Option<String>,
    pub status: Option<String>,
    pub objective: Option<MissionObjective>,
    pub reward: Option<MissionReward>,
    #[serde(rename(deserialize = "isButtonVisible"), default)]
    pub is_button_visible: bool,
    #[serde(rename(deserialize = "openedAt"), default)]
    pub opened_at: Option<i64>,
    #[serde(rename(deserialize = "closedAt"), default)]
    pub closed_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionProgress {
    pub all: u64,
    pub completed: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionProgressions {
    pub all: MissionProgress,
    pub limited: MissionProgress,
    pub daily: MissionProgress,
    pub weekly: MissionProgress,
    pub monthly: MissionProgress,
}
