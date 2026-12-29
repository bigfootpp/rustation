use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberRaw {
    pub account_id: String,
    pub device_unique_id: String,
    pub online_id: String,
    pub platform: String,
}