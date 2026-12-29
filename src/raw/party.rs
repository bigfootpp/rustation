use serde::{Deserialize, Serialize};

use crate::raw::member::MemberRaw;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyRaw {
    pub session_id: String,
    pub max_members: u64,
    pub session_name: String,
    pub members: Vec<MemberRaw>,
    pub owner: MemberRaw,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PartyResponseRaw {
    #[serde(alias = "v2PartySessions")]
    pub parties: Vec<PartyRaw>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyList {
    // empty list
    pub group_invited_party_sessions: [i8; 0],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomData3Request {
    pub custom_data_3: String,
}
