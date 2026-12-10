use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub image_url: Option<String>,
    pub genre: Option<String>,
    pub created_at: Option<String>,
    pub is_read: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfigItem {
    pub genre: String,
    pub label: String,
    pub filter_type: String,
    pub allow_type: String,
    pub message_condition: Option<String>,
    pub allowed: i64,
    pub all_setting: i64,
    pub general_setting: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    pub items: Vec<NotificationConfigItem>,
    pub has_user_settings: bool,
}
