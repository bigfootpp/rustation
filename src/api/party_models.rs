use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberRaw {
    pub account_id: String,
    pub online_id: String,
    pub platform: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyRaw {
    pub priority: u64,
    pub session_id: String,
    pub max_members: u64,
    pub session_name: String,
    pub members: Vec<MemberRaw>,
    pub owner: MemberRaw,
}

#[derive(Debug, Deserialize)]
pub struct PartyResponseRaw {
    pub parties: Vec<PartyRaw>,
}

#[derive(Serialize)]
pub struct PartyList {
    #[serde(rename = "groupInvitedPartySessions")]
    // empty list
    pub group_invited_party_sessions: [i8; 0],
}
