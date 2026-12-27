use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeepAliveMessage {
    pub version: String,
    pub method: i64,
    pub tran_id: String,
    pub keep_alive_status_type: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HelloResponse {
    pub version: String,
    pub method: i64,
    pub tran_id: String,
    pub return_code: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelloMessage {
    pub version: String,
    pub method: i64,
    pub tran_id: String,
    pub account_id: u64,
    pub status: String,
    pub auth: Auth,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Auth {
    pub access_token: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushClResponse {
    pub fqdn: String,
    pub keep_alive_status: KeepAliveStatus,
    // pub retry_interval_min: u64,
    // pub retry_interval_max: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeepAliveUpdate {
    // pub version: String,
    // pub method: i64,
    // pub tran_id: String,
    // pub return_code: i64,
    pub keep_alive_status: KeepAliveStatus,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeepAliveStatus {
    pub client_keep_alive_interval: u64,
    // pub client_keep_alive_timeout: u64,
    // pub server_keep_alive_timeout: u64,
    // pub server_presence_timeout: u64,
}
