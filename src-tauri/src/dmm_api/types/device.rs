use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceParams {
    pub mac_address: String,
    pub hdd_serial: String,
    pub motherboard: String,
    pub user_os: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub id: String,
    pub name: String,
    pub is_authenticated: bool,
    pub registered_at: Option<String>,
    pub ip: Option<String>,
    pub place: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareList {
    pub device_auth_limit_num: u64,
    pub hardwares: Vec<HardwareInfo>,
}
