use std::collections::HashMap;

use crate::raw::member::MemberRaw;
use crate::raw::party::{PartyRaw, PartyResponseRaw};

#[derive(Debug)]
pub enum Platform {
    PSAPP,
    Unknown,
}

#[derive(Debug)]
pub enum Member {
    Known {
        account_id: String,
        online_id: String,
        platform: Platform,
    },
    Anonymous,
}

impl Member {
    pub fn get_name(&self) -> String {
        if let Self::Known {
            account_id: _,
            online_id,
            platform: _,
        } = self
        {
            online_id.clone()
        } else {
            "anon".to_string()
        }
    }
    pub fn is_known(&self) -> bool {
        match self {
            Member::Known {
                account_id: _,
                online_id: _,
                platform: _,
            } => true,
            Member::Anonymous => false,
        }
    }
}

impl From<MemberRaw> for Member {
    fn from(value: MemberRaw) -> Self {
        if value.account_id == "0" {
            Self::Anonymous
        } else {
            let platform: Platform;
            if value.platform == "MOBILE_APP" {
                platform = Platform::PSAPP
            } else {
                platform = Platform::Unknown
            }
            Self::Known {
                account_id: value.account_id,
                online_id: value.online_id,
                platform: platform,
            }
        }
    }
}

#[derive(Debug)]
pub struct Party {
    pub session_id: String,
    pub max_member: u64,
    pub members: HashMap<String, Member>,
    pub owner: Member,
}

impl From<PartyRaw> for Party {
    fn from(value: PartyRaw) -> Self {
        Self {
            session_id: value.session_id,
            max_member: value.max_members,
            members: value
                .members
                .into_iter()
                .map(|raw| (raw.account_id.clone(), Member::from(raw)))
                .collect(),
            owner: Member::from(value.owner),
        }
    }
}

impl From<PartyResponseRaw> for Vec<Party> {
    fn from(value: PartyResponseRaw) -> Self {
        value
            .parties
            .into_iter()
            .map(|raw| Party::from(raw))
            .collect()
    }
}
