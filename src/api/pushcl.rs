use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushClResponse {
    pub fqdn: String,
    pub keep_alive_status: KeepAliveStatus,
    pub retry_interval_min: i64,
    pub retry_interval_max: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeepAliveStatus {
    pub client_keep_alive_interval: i64,
    pub client_keep_alive_timeout: i64,
    pub server_keep_alive_timeout: i64,
    pub server_presence_timeout: i64,
}
