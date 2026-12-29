use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct SessionPost {
    pub members: Vec<Member>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub account_id: String,
    pub custom_data4: String,
    pub platform: String,
    pub push_contexts: Vec<PushContext>,
    pub voice_chat_activated: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushContext {
    pub context_id: String,
}

pub fn build_session_post(custom_data4: String) -> SessionPost {
    SessionPost {
        members: vec![Member {
            account_id: "me".to_string(),
            custom_data4: custom_data4,
            platform: "me".to_string(),
            push_contexts: vec![PushContext {
                context_id: Uuid::new_v4().to_string(),
            }],
            voice_chat_activated: true,
        }],
    }
}
